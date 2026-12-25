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
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        // "auto" detects and transcribes. The separate detect_language flag
        // would stop after language classification, yielding no transcript.
        params.set_language(Some(decoder.language));
        params.set_translate(false);
        params.set_n_threads(4);
        params.set_no_context(true);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_special(false);
        params.set_print_timestamps(false);
        params.set_suppress_nst(true);
        params.set_temperature_inc(0.);
        decoder
            .state
            .full(params, &audio)
            .map_err(|_| "Whisper transcription failed")?;
        let text = decoder
            .state
            .as_iter()
            .map(|s| s.to_string())
            .collect::<String>();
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

struct Decoder {
    language: &'static str,
    state: WhisperState,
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
        let mut params = WhisperContextParameters::default();
        params.use_gpu(false);
        let ctx = WhisperContext::new_with_params(model, params)
            .map_err(|_| "Cannot load Whisper model")?;
        if language != "en" && !ctx.is_multilingual() {
            return Err("Auto and Russian require multilingual Whisper weights. Choose a model without .en or select English.".into());
        }
        let state = ctx
            .create_state()
            .map_err(|_| "Cannot initialize Whisper")?;
        let mut vp = WhisperVadContextParams::default();
        vp.set_n_threads(1);
        let vad = WhisperVadContext::new(silero, vp).map_err(|_| "Cannot load Silero model")?;
        Ok(Self {
            streams: Default::default(),
            vad,
            decoder: Decoder { language, state },
        })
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
}
