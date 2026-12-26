use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

use super::{language_code, History, Turn};
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
    WhisperVadContext, WhisperVadContextParams,
};

const FRAME: usize = 512; // Silero works in 32 ms frames at 16 kHz.
const STEP: usize = 4 * FRAME;
// whisper.cpp resets recurrent state for each VAD call. Reuse 512 ms
// of context and classify only the four fresh frames each time.
const LOOKBACK: usize = 16 * FRAME;
const QUIET: usize = 22 * FRAME; // 704 ms
const LIMIT: usize = 25 * 16000;

#[derive(Default)]
struct Stream {
    samples: Vec<f32>,
    // Timeline position in 16 kHz samples, not rounded frame counts.
    origin: u64,
    seen: usize,
    first: Option<usize>,
    last: usize,
    voiced: usize,
    history: History,
    partial: bool,
}

impl Stream {
    fn discard(&mut self, n: usize) {
        self.samples.drain(..n);
        self.seen -= n;
        self.origin += n as u64;
    }

    fn observe(&mut self, probability: f32) -> bool {
        if probability >= 0.5 {
            self.first.get_or_insert(self.seen);
            self.last = self.seen + FRAME;
            self.voiced += 1;
        }
        self.seen += FRAME;
        self.first
            .is_some_and(|first| self.seen - self.last >= QUIET || self.seen - first >= LIMIT)
    }

    fn decode(
        &mut self,
        channel: &str,
        decoder: &mut Decoder,
        out: &mut Vec<Turn>,
    ) -> Result<(), String> {
        self.decode_with(channel, out, |audio, partial| {
            decoder.transcribe(audio, partial)
        })
    }

    fn decode_with(
        &mut self,
        channel: &str,
        out: &mut Vec<Turn>,
        transcribe: impl FnOnce(&[f32], bool) -> Result<String, String>,
    ) -> Result<(), String> {
        let Some(first) = self.first.take() else {
            return Ok(());
        };
        let duration = std::mem::take(&mut self.voiced);
        if duration < 4 {
            return Ok(());
        }
        let start_ms = (self.origin + first as u64) / 16;
        let end_ms = (self.origin + self.last as u64) / 16;
        let from = first.saturating_sub(6 * FRAME);
        let mut audio = self.samples[from..self.seen].to_vec();
        audio.resize(audio.len().max(17600), 0.);
        let text = transcribe(&audio, self.partial)?;
        let text = text.trim();
        if text.is_empty() {
            return Err("Whisper returned no transcript for detected speech".into());
        }
        out.push(
            self.history
                .finalize(channel, start_ms, end_ms, text.into()),
        );
        Ok(())
    }

    fn ingest(
        &mut self,
        channel: &str,
        pcm: &[i16],
        vad: &mut WhisperVadContext,
        decoder: &mut Decoder,
        out: &mut Vec<Turn>,
    ) -> Result<(), String> {
        for chunk in pcm.chunks(STEP) {
            self.samples
                .extend(chunk.iter().map(|&s| s as f32 / 32768.));
            if self.samples.len() - self.seen < STEP {
                continue;
            }
            let start = self.seen.saturating_sub(LOOKBACK);
            vad.detect_speech(&self.samples[start..self.seen + STEP])
                .map_err(|_| "Silero VAD failed")?;
            let probabilities = vad.probabilities();
            let fresh = probabilities
                .get((self.seen - start) / FRAME..)
                .filter(|p| p.len() == 4)
                .ok_or("Unsupported Silero frame size")?;
            for &p in fresh {
                if self.observe(p) {
                    self.decode(channel, decoder, out)?;
                }
            }
            if self.first.is_none() {
                self.discard(self.seen.saturating_sub(LOOKBACK));
            }
        }
        Ok(())
    }
}

pub struct Speech {
    streams: [Stream; 2],
    vad: WhisperVadContext,
    decoder: Decoder,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SpeechBackend {
    Auto,
    Cpu,
    CpuNoDevice,
    CpuAfterSetup,
    CpuAfterDecode,
}

struct Session {
    cpu: AtomicBool,
    reload: Mutex<()>,
    verify: Box<dyn Fn() -> Result<(), String> + Send + Sync>,
    report: Box<dyn Fn(SpeechBackend) + Send + Sync>,
}

impl Session {
    fn fallback(&self, reason: SpeechBackend) {
        if !self.cpu.swap(true, Ordering::SeqCst) {
            (self.report)(reason);
        }
    }
}

struct Engine<T> {
    state: Option<T>,
    auto: bool,
    session: Arc<Session>,
}

impl<T> Engine<T> {
    // The sibling may be inside full(). It observes the switch at its next
    // boundary. Never send the PCM back through VAD or history.
    fn run(
        &mut self,
        audio: &[f32],
        load_cpu: impl FnOnce() -> Result<T, String>,
        mut full: impl FnMut(&mut T, &[f32]) -> Result<String, String>,
    ) -> Result<String, String> {
        if self.auto {
            if !self.session.cpu.load(Ordering::SeqCst) {
                if let Ok(text) = full(self.state.as_mut().unwrap(), audio) {
                    return Ok(text);
                }
                self.session.fallback(SpeechBackend::CpuAfterDecode);
            }
            self.auto = false;
            self.state.take();
            // The two workers may fail simultaneously. Revalidate and open
            // one context at a time, then release the guard before full().
            let _guard = self
                .session
                .reload
                .lock()
                .map_err(|_| "Whisper reload failed")?;
            (self.session.verify)()?;
            self.state = Some(load_cpu()?);
        }
        let state = self.state.as_mut().ok_or("Whisper CPU unavailable")?;
        let result = full(state, audio);
        if result.is_err() {
            self.state.take();
        }
        result
    }
}

struct Decoder {
    language: &'static str,
    model: String,
    engine: Engine<WhisperState>,
}

impl Decoder {
    fn transcribe(&mut self, audio: &[f32], partial: bool) -> Result<String, String> {
        let language = self.language;
        self.engine.run(
            audio,
            || {
                check_header(&self.model, false)?;
                load_state(&self.model, language, false, &|| false).map_err(|e| e.message().into())
            },
            |state, audio| {
                let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
                // "auto" detects and transcribes. The separate detect_language flag
                // would stop after language classification, yielding no transcript.
                if partial {
                    // Whisper encoder frames span 20 ms. Keep two seconds of padding.
                    params.set_audio_ctx((audio.len().div_ceil(320) as i32 + 100).clamp(250, 1500));
                }
                params.set_language(Some(language));
                params.set_translate(false);
                params.set_n_threads(4);
                params.set_no_context(true);
                params.set_print_progress(false);
                params.set_print_realtime(false);
                params.set_print_special(false);
                params.set_print_timestamps(false);
                params.set_suppress_nst(true);
                params.set_temperature_inc(0.);

                state
                    .full(params, audio)
                    .map_err(|_| "Whisper transcription failed")?;
                Ok(state.as_iter().map(|s| s.to_string()).collect())
            },
        )
    }
}

#[derive(Debug)]
enum SetupError {
    Init(&'static str),
    Input(&'static str),
    Cancelled,
}
impl SetupError {
    fn message(self) -> &'static str {
        match self {
            Self::Init(e) | Self::Input(e) => e,
            Self::Cancelled => "Cancelled",
        }
    }
}

fn load_state(
    model: &str,
    language: &str,
    auto: bool,
    stopped: &impl Fn() -> bool,
) -> Result<WhisperState, SetupError> {
    let mut params = WhisperContextParameters::default();
    params.use_gpu(auto);
    let ctx = WhisperContext::new_with_params(model, params)
        .map_err(|_| SetupError::Init("Cannot load Whisper model"))?;
    if stopped() {
        return Err(SetupError::Cancelled);
    }
    if language != "en" && !ctx.is_multilingual() {
        return Err(SetupError::Input("Auto and Russian require multilingual Whisper weights. Choose a model without .en or select English."));
    }
    ctx.create_state()
        .map_err(|_| SetupError::Init("Cannot initialize Whisper"))
}

fn prepare_pair<T>(
    session: &Session,
    stopped: &impl Fn() -> bool,
    mut load: impl FnMut(bool) -> Result<T, SetupError>,
) -> Result<[T; 2], SetupError> {
    let mut pair = |auto| {
        if stopped() {
            return Err(SetupError::Cancelled);
        }
        let main = load(auto)?;
        if stopped() {
            return Err(SetupError::Cancelled);
        }
        let prefix = load(auto)?;
        if stopped() {
            return Err(SetupError::Cancelled);
        }
        Ok([main, prefix])
    };
    if !session.cpu.load(Ordering::SeqCst) {
        match pair(true) {
            Err(SetupError::Init(_)) if !stopped() => {
                (session.verify)().map_err(|_| {
                    SetupError::Input("Speech files changed. Check the selected models.")
                })?;
                if stopped() {
                    return Err(SetupError::Cancelled);
                }
                session.fallback(SpeechBackend::CpuAfterSetup)
            }
            result => return result,
        }
    }
    pair(false)
}

// Fail before handing common input mistakes (HTML downloads or swapped
// model files) to the native parser. Users must still trust the weights.
fn check_header(path: &str, expect_silero: bool) -> Result<(), String> {
    use std::{fs::File, io::Read};
    let mut header = [0; 18];
    File::open(path)
        .and_then(|mut file| file.read_exact(&mut header))
        .map_err(|_| "Cannot read model header")?;
    if &header[..4] != b"lmgg" || (&header[8..] == b"silero-16k") != expect_silero {
        return Err("Expected Whisper and Silero 16 kHz GGML models in that order".into());
    }
    Ok(())
}

impl Speech {
    /// Load trusted local GGML models once per session; no downloads.
    pub fn load(model: &str, silero: &str) -> Result<Self, String> {
        Self::load_language(model, silero, "en")
    }

    /// Select English, Russian, or per-utterance language detection.
    pub fn load_language(model: &str, silero: &str, language: &str) -> Result<Self, String> {
        let language = Self::validate(model, silero, language)?;
        let state = load_state(model, language, false, &|| false).map_err(SetupError::message)?;
        let session = Arc::new(Session {
            cpu: AtomicBool::new(true),
            reload: Mutex::new(()),
            verify: Box::new(|| Ok(())),
            report: Box::new(|_| {}),
        });
        Ok(Self::new(
            model,
            language,
            Self::vad(silero)?,
            state,
            session,
        ))
    }

    fn validate(model: &str, silero: &str, language: &str) -> Result<&'static str, String> {
        let language = language_code(language)?;
        if [model, silero]
            .iter()
            .any(|p| p.contains('\0') || !std::path::Path::new(p).is_file())
        {
            return Err("Choose local Whisper and Silero model files".into());
        }
        check_header(model, false)?;
        check_header(silero, true)?;
        whisper_rs::install_logging_hooks();
        Ok(language)
    }

    fn vad(silero: &str) -> Result<WhisperVadContext, String> {
        let mut vp = WhisperVadContextParams::default();
        vp.set_n_threads(1);
        vp.set_use_gpu(false);
        WhisperVadContext::new(silero, vp).map_err(|_| "Cannot load Silero model".into())
    }

    fn new(
        model: &str,
        language: &'static str,
        vad: WhisperVadContext,
        state: WhisperState,
        session: Arc<Session>,
    ) -> Self {
        let auto = !session.cpu.load(Ordering::SeqCst);
        Self {
            streams: Default::default(),
            vad,
            decoder: Decoder {
                language,
                model: model.into(),
                engine: Engine {
                    state: Some(state),
                    auto,
                    session,
                },
            },
        }
    }

    /// The caller probes the native backend only on platforms built with Metal.
    pub fn early_pair(
        model: &str,
        silero: &str,
        language: &str,
        probe: impl FnOnce() -> SpeechBackend,
        stopped: impl Fn() -> bool,
        verify: impl Fn() -> Result<(), String> + Send + Sync + 'static,
        report: impl Fn(SpeechBackend) + Send + Sync + 'static,
    ) -> Result<Option<[Self; 2]>, String> {
        let language = Self::validate(model, silero, language)?;
        if stopped() {
            return Ok(None);
        }
        let main_vad = Self::vad(silero)?;
        if stopped() {
            return Ok(None);
        }
        let prefix_vad = Self::vad(silero)?;
        if stopped() {
            return Ok(None);
        }
        let backend = probe();
        report(backend);
        let session = Arc::new(Session {
            cpu: AtomicBool::new(backend != SpeechBackend::Auto),
            reload: Mutex::new(()),
            verify: Box::new(verify),
            report: Box::new(report),
        });
        let pair = prepare_pair(&session, &stopped, |auto| {
            load_state(model, language, auto, &stopped)
        });
        if stopped() {
            return Ok(None);
        }
        let [main, prefix] = pair.map_err(SetupError::message)?;
        Ok(Some([
            Self::new(model, language, main_vad, main, session.clone()),
            Self::new(model, language, prefix_vad, prefix, session),
        ]))
    }

    pub fn decoder_failed(&self) -> bool {
        self.decoder.engine.state.is_none()
    }

    // Snapshot only the open VAD segment. Decode on another Speech instance,
    // with isolated history, without advancing this stream.
    pub fn prefix(
        &self,
        after: u64,
    ) -> Option<(
        u64,
        u64,
        impl FnOnce(&mut Speech) -> Result<String, String> + Send + 'static,
    )> {
        let s = &self.streams[0];
        let first = s.first?;
        let start = (s.origin + first as u64) / 16;
        let end = (s.origin + s.samples.len() as u64) / 16;
        if s.voiced < 4 || end < start.max(after) + 880 {
            return None;
        }
        let mut copy = Stream {
            samples: s.samples.clone(),
            origin: s.origin,
            seen: s.samples.len(),
            first: Some(first),
            last: s.last,
            voiced: s.voiced,
            history: History::default(),
            partial: true,
        };
        Some((start, end, move |speech: &mut Speech| {
            let mut turns = Vec::new();
            copy.decode("Call", &mut speech.decoder, &mut turns)?;
            Ok(turns.remove(0).text)
        }))
    }

    /// Submit consecutive blocks from an individual track, ordered within that track.
    pub fn push(&mut self, channel: &str, start_ms: u64, pcm: &[i16]) -> Result<Vec<Turn>, String> {
        let stream = match channel {
            "Call" => &mut self.streams[0],
            "Mic" => &mut self.streams[1],
            _ => return Err("Expected Call or Mic".into()),
        };
        let at = start_ms
            .checked_mul(16)
            .filter(|v| *v <= u64::MAX / 2)
            .ok_or("Invalid timestamp")?;
        let expected = stream.origin + stream.samples.len() as u64;
        let mut turns = Vec::new();
        if stream.samples.is_empty() {
            stream.origin = at;
        } else if at > expected + 1024 {
            // A dropped block must not silently join two unrelated phrases.
            stream.ingest(
                channel,
                &[0; QUIET + STEP],
                &mut self.vad,
                &mut self.decoder,
                &mut turns,
            )?;
            *stream = Stream {
                origin: at,
                ..Default::default()
            };
        } else if at + 1024 < expected {
            return Err("Out of order speech block".into());
        }
        stream.ingest(channel, pcm, &mut self.vad, &mut self.decoder, &mut turns)?;
        Ok(turns)
    }

    /// Flush the last incomplete VAD step and pending utterance. Call once at Stop.
    pub fn finish(&mut self) -> Result<Vec<Turn>, String> {
        let mut turns = Vec::new();
        for (stream, channel) in self.streams.iter_mut().zip(["Call", "Mic"]) {
            if !stream.samples.is_empty() {
                stream.ingest(
                    channel,
                    &[0; QUIET + 2 * STEP],
                    &mut self.vad,
                    &mut self.decoder,
                    &mut turns,
                )?;
                stream.decode(channel, &mut self.decoder, &mut turns)?;
                *stream = Stream::default();
            }
        }
        turns.sort_by_key(|t| t.start_ms);
        Ok(turns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_pause_joins_long_pause_closes() {
        let mut s = Stream::default();
        for p in [1.; 10]
            .into_iter()
            .chain([0.; 18])
            .chain([1.; 4])
            .chain([0.; 21])
        {
            assert!(!s.observe(p));
        }
        assert!(s.observe(0.));
        assert_eq!(s.last, 32 * FRAME);
    }
    #[test]
    fn sustained_speech_forces_boundary() {
        let mut s = Stream::default();
        while !s.observe(1.) {
            assert!(s.seen < LIMIT);
        }
        assert!(s.seen < LIMIT + FRAME);
    }
    #[test]
    fn missing_models_are_rejected() {
        assert!(Speech::load("", "").is_err());
        assert!(Speech::load("Cargo.toml", "Cargo.toml").is_err());
    }

    fn session(cpu: bool) -> (Arc<Session>, std::sync::mpsc::Receiver<SpeechBackend>) {
        let (send, recv) = std::sync::mpsc::channel();
        (
            Arc::new(Session {
                cpu: AtomicBool::new(cpu),
                reload: Mutex::new(()),
                verify: Box::new(|| Ok(())),
                report: Box::new(move |b| send.send(b).unwrap()),
            }),
            recv,
        )
    }

    #[test]
    fn setup_releases_partial_pair_before_cpu_and_rechecks_on_restart() {
        use std::rc::Rc;
        let (first, events) = session(false);
        let token = Rc::new(());
        let mut calls = vec![];
        let pair = prepare_pair(&first, &|| false, |auto| {
            calls.push(auto);
            match calls.len() {
                2 => return Err(SetupError::Init("prefix")),
                3 => assert_eq!(Rc::strong_count(&token), 1),
                _ => {}
            }
            Ok(token.clone())
        })
        .unwrap();
        assert_eq!(calls, [true, true, false, false]);
        assert_eq!(events.try_recv(), Ok(SpeechBackend::CpuAfterSetup));
        drop(pair);
        let (next, _events) = session(false);
        assert_eq!(prepare_pair(&next, &|| false, Ok).unwrap(), [true, true]);
        let (no_device, _events) = session(true);
        assert_eq!(
            prepare_pair(&no_device, &|| false, Ok).unwrap(),
            [false, false]
        );
    }

    #[test]
    fn setup_stops_between_steps_and_never_retries_input_or_cpu_errors() {
        for stop_at in 0..=4 {
            let (shared, _events) = session(false);
            let n = std::cell::Cell::new(0);
            let result = prepare_pair(&shared, &|| n.get() == stop_at, |auto| {
                n.set(n.get() + 1);
                if auto && n.get() == 2 {
                    Err(SetupError::Init("prefix"))
                } else {
                    Ok(())
                }
            });
            assert!(result.is_err());
            assert_eq!(n.get(), stop_at);
        }
        let (shared, events) = session(false);
        let bad = prepare_pair::<()>(&shared, &|| false, |_| Err(SetupError::Input("language")));
        assert!(matches!(bad, Err(SetupError::Input(_))));
        assert!(events.try_recv().is_err());
        let mut calls = vec![];
        let failed = prepare_pair::<()>(&shared, &|| false, |auto| {
            calls.push(auto);
            Err(SetupError::Init(if auto { "auto" } else { "cpu" }))
        });
        assert_eq!(failed.unwrap_err().message(), "cpu");
        assert_eq!(calls, [true, false]);
    }

    #[test]
    fn retry_first_or_later_full_once_on_identical_audio_before_finalizing() {
        for fail_at in [0, 1] {
            for partial in [true, false] {
                let (shared, events) = session(false);
                let make = || Engine {
                    state: Some(true),
                    auto: true,
                    session: shared.clone(),
                };
                let (mut decoder, mut sibling) = (make(), make());
                let mut stream = Stream {
                    partial,
                    ..Default::default()
                };
                let mut turns = vec![];
                let mut calls = vec![];
                for index in 0..3 {
                    stream.samples = vec![0.25; 4096];
                    stream.seen = 4096;
                    stream.first = Some(0);
                    stream.voiced = 8;
                    stream.last = 4096;
                    stream.origin = index * 16000;
                    let mut original = None;
                    stream
                        .decode_with("Call", &mut turns, |audio, is_prefix| {
                            assert_eq!(partial, is_prefix);
                            decoder.run(
                                audio,
                                || Ok(false),
                                |auto, pcm| {
                                    calls.push(*auto);
                                    assert_eq!(pcm.len(), 17600);
                                    assert_eq!(pcm[4095], 0.25);
                                    assert_eq!(pcm[4096], 0.);
                                    assert_eq!(*original.get_or_insert(pcm.as_ptr()), pcm.as_ptr());
                                    if *auto && index == fail_at {
                                        return Err("full".into());
                                    }
                                    Ok(if index == 0 {
                                        "What is a cache?"
                                    } else {
                                        "and eviction?"
                                    }
                                    .into())
                                },
                            )
                        })
                        .unwrap();
                }
                assert_eq!(turns.len(), 3);
                assert_eq!(turns[1].turn_id, turns[0].turn_id);
                assert_eq!(turns[1].segment_ms, 1000);
                assert_eq!(turns[1].revision, 2);
                assert_eq!(calls, [true, fail_at == 1, false, false]);
                sibling
                    .run(
                        &[1.],
                        || Ok(false),
                        |auto, _| {
                            assert!(!*auto);
                            Ok("ok".into())
                        },
                    )
                    .unwrap();
                assert_eq!(
                    events.try_iter().collect::<Vec<_>>(),
                    [SpeechBackend::CpuAfterDecode]
                );
            }
        }
    }

    #[test]
    fn empty_output_is_not_a_device_failure_and_cpu_failure_is_terminal() {
        for fail_load in [false, true] {
            let (shared, events) = session(false);
            let mut engine = Engine {
                state: Some(()),
                auto: true,
                session: shared,
            };
            assert_eq!(
                engine
                    .run(&[], || panic!(), |_, _| Ok(String::new()))
                    .unwrap(),
                ""
            );
            assert!(events.try_recv().is_err());
            let mut attempts = 0;
            let result = engine.run(
                &[1.],
                || {
                    if fail_load {
                        Err("load".into())
                    } else {
                        Ok(())
                    }
                },
                |_, _| {
                    attempts += 1;
                    Err("full".into())
                },
            );
            assert_eq!(result.unwrap_err(), if fail_load { "load" } else { "full" });
            assert_eq!(attempts, if fail_load { 1 } else { 2 });
            assert!(engine.run(&[], || panic!(), |_, _| panic!()).is_err());
            assert_eq!(events.try_iter().count(), 1);
        }
    }

    #[test]
    fn changed_models_block_setup_and_runtime_reload() {
        let (mut shared, _events) = session(false);
        Arc::get_mut(&mut shared).unwrap().verify = Box::new(|| Err("changed".into()));
        let result = prepare_pair::<()>(&shared, &|| false, |auto| {
            assert!(auto);
            Err(SetupError::Init("auto"))
        });
        assert!(matches!(result, Err(SetupError::Input(_))));
        let mut engine = Engine {
            state: Some(()),
            auto: true,
            session: shared,
        };
        assert_eq!(
            engine
                .run(
                    &[1.],
                    || panic!("unverified CPU load"),
                    |_, _| Err("full".into())
                )
                .unwrap_err(),
            "changed"
        );
        assert!(engine.state.is_none());
    }

    #[test]
    fn simultaneous_failures_serialize_load_only() {
        use std::{sync::Barrier, thread};
        let (shared, events) = session(false);
        let both = Barrier::new(2);
        let loading = AtomicBool::new(false);
        thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    let mut engine = Engine {
                        state: Some(true),
                        auto: true,
                        session: shared.clone(),
                    };
                    engine
                        .run(
                            &[0.],
                            || {
                                assert!(shared.reload.try_lock().is_err());
                                assert!(!loading.swap(true, Ordering::SeqCst));
                                thread::yield_now();
                                loading.store(false, Ordering::SeqCst);
                                Ok(false)
                            },
                            |auto, _| {
                                both.wait();
                                if *auto {
                                    Err("full".into())
                                } else {
                                    Ok("cpu".into())
                                }
                            },
                        )
                        .unwrap();
                });
            }
        });
        assert_eq!(
            events.try_iter().collect::<Vec<_>>(),
            [SpeechBackend::CpuAfterDecode]
        );
    }
}
