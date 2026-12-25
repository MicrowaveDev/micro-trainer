//! Dual input capture. Only Capture::start opens devices.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_queue::ArrayQueue;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc, Arc, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

mod platform;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Channel {
    Call,
    Mic,
}

/// Mono 16 kHz PCM. at_ms is the start of this block since the joint start.
#[derive(Clone, Debug)]
pub struct Frame {
    pub channel: Channel,
    pub at_ms: u64,
    pub samples: Vec<i16>,
    pub gap: bool,
}

pub fn tone(channel: Channel, at_ms: u64, duration_ms: u64) -> Frame {
    let frequency = match channel {
        Channel::Call => 440.,
        Channel::Mic => 660.,
    };
    let samples = (at_ms * 16..(at_ms + duration_ms) * 16)
        .map(|n| {
            (12000. * (std::f64::consts::TAU * frequency * n as f64 / 16000.).sin()).round() as i16
        })
        .collect();
    Frame {
        channel,
        at_ms,
        samples,
        gap: false,
    }
}

// Allocate bounded storage once per device. The device callback only timestamps,
// folds to mono and enqueues. No allocation, disk, model or UI work there.
const BLOCK: usize = 1024;
struct Packet {
    mono: [f32; BLOCK],
    len: usize,
    rate: u32,
    start_us: u64,
}
struct Input {
    epoch: Arc<OnceLock<Instant>>,
    packets: ArrayQueue<Packet>,
    loss: AtomicBool,
    queued_samples: AtomicUsize,
}
impl Input {
    fn new(epoch: Arc<OnceLock<Instant>>) -> Arc<Self> {
        Arc::new(Self {
            epoch,
            packets: ArrayQueue::new(64),
            loss: AtomicBool::new(false),
            queued_samples: AtomicUsize::new(0),
        })
    }

    fn pop(&self) -> Option<Packet> {
        let packet = self.packets.pop()?;
        self.queued_samples.fetch_sub(packet.len, Ordering::Relaxed);
        Some(packet)
    }

    fn enqueue<T: cpal::Sample>(&self, data: &[T], channels: usize, rate: u32)
    where
        f32: cpal::FromSample<T>,
    {
        let Some(epoch) = self.epoch.get() else {
            return;
        };
        let now = epoch.elapsed().as_micros() as u64;
        for (i, chunk) in data.chunks(BLOCK * channels).enumerate() {
            let remaining = data.len() / channels - i * BLOCK;
            let mut packet = Packet {
                mono: [0.; BLOCK],
                len: chunk.len() / channels,
                rate,
                start_us: now.saturating_sub(remaining as u64 * 1_000_000 / rate as u64),
            };
            for (dst, frame) in packet.mono.iter_mut().zip(chunk.chunks_exact(channels)) {
                *dst = frame.iter().map(|x| x.to_sample::<f32>()).sum::<f32>() / channels as f32;
            }
            let n = packet.len;
            if self.queued_samples.fetch_add(n, Ordering::Relaxed) + n > rate as usize / 2
                || self.packets.push(packet).is_err()
            {
                self.queued_samples.fetch_sub(n, Ordering::Relaxed);
                self.loss.store(true, Ordering::Release);
                break;
            }
        }
    }
}

fn describe(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn microphones() -> Result<Vec<String>, String> {
    Ok(cpal::default_host()
        .input_devices()
        .map_err(describe)?
        .filter_map(|d| d.name().ok())
        .collect())
}

fn microphone(name: Option<String>, input: Arc<Input>) -> Result<cpal::Stream, String> {
    #[cfg(target_os = "macos")]
    platform::authorize_mic()?;
    let host = cpal::default_host();
    let name = match name {
        Some(n) => n,
        None => host
            .default_input_device()
            .ok_or("No default microphone")?
            .name()
            .map_err(describe)?,
    };
    // Pin a concrete endpoint. Do not follow default-device changes on Core Audio.
    let mut devices = host
        .input_devices()
        .map_err(describe)?
        .filter(|d| d.name().ok().as_ref() == Some(&name));
    let device = devices.next().ok_or("Microphone disconnected")?;
    if devices.next().is_some() {
        return Err("Ambiguous microphone name".into());
    }
    let config = device.default_input_config().map_err(describe)?;
    open(&device, config, input)
}

fn open(
    device: &cpal::Device,
    config: cpal::SupportedStreamConfig,
    input: Arc<Input>,
) -> Result<cpal::Stream, String> {
    let rate = config.sample_rate().0;
    let channels = config.channels() as usize;
    if !(8000..=192000).contains(&rate) || channels == 0 {
        return Err("Unsupported audio format".into());
    }
    let errors = input.clone();
    let fail = move |_| errors.loss.store(true, Ordering::Release);
    macro_rules! build {
        ($ty:ty) => {
            device.build_input_stream(
                &config.config(),
                move |data: &[$ty], _| input.enqueue(data, channels, rate),
                fail,
                None,
            )
        };
    }
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => build!(f32),
        cpal::SampleFormat::I16 => build!(i16),
        cpal::SampleFormat::U16 => build!(u16),
        cpal::SampleFormat::I32 => build!(i32),
        _ => return Err("Unsupported sample type".into()),
    }
    .map_err(describe)?;
    stream.play().map_err(describe)?;
    Ok(stream)
}

/// Resample by integrating the area of each source sample over the current
/// target interval. Retain the fractional phase across callback boundaries.
struct Timeline {
    channel: Channel,
    cursor: u64,
    phase: u32,
    area: f32,
    pending: Vec<i16>,
}
impl Timeline {
    fn new(channel: Channel) -> Self {
        Self {
            channel,
            cursor: 0,
            phase: 0,
            area: 0.,
            pending: Vec::new(),
        }
    }
    fn emit(&mut self, gap: bool, samples: Vec<i16>, send: &mut impl FnMut(Frame)) {
        let at_ms = self.cursor / 16;
        self.cursor += samples.len() as u64;
        send(Frame {
            channel: self.channel,
            at_ms,
            samples,
            gap,
        });
    }
    fn fill(&mut self, until: u64, gap: bool, send: &mut impl FnMut(Frame)) {
        while until > self.cursor {
            let n = (until - self.cursor).min(1600) as usize;
            self.emit(gap, vec![0; n], send);
        }
    }
    fn process(&mut self, packet: Packet, send: &mut impl FnMut(Frame)) {
        let expected = packet.start_us * 16 / 1000;
        let delta = expected as i64 - (self.cursor + self.pending.len() as u64) as i64;
        // Ignore callback jitter. Re-align after interruptions; for smaller
        // clock drift insert/drop one sample per callback until within 20 ms.
        if (self.cursor == 0 && self.pending.is_empty()) || delta > 1600 {
            self.fill(expected / 16 * 16, delta > 1600, send);
        } else if delta > 320 {
            self.pending.push(0);
        }
        let mut skip = delta < -320;
        for x in &packet.mono[..packet.len] {
            let mut span = 16000;
            while span > 0 {
                let fraction = span.min(packet.rate - self.phase);
                self.area += *x * fraction as f32;
                self.phase += fraction;
                span -= fraction;
                if self.phase == packet.rate {
                    if !skip {
                        self.pending
                            .push((self.area / packet.rate as f32 * 32767.) as i16);
                    }
                    skip = false;
                    self.area = 0.;
                    self.phase = 0;
                }
            }
        }
        let n = self.pending.len() / 16 * 16;
        if n > 0 {
            let samples = self.pending.drain(..n).collect();
            self.emit(false, samples, send);
        }
    }
}

// Own the first stream locally until both starts succeed, so that a failed
// second start always drops the microphone before the error reaches the UI.
fn start_pair<A, B>(
    mic: impl FnOnce() -> Result<A, String>,
    call: impl FnOnce() -> Result<B, String>,
) -> Result<(A, B), String> {
    let first = mic()?;
    Ok((first, call()?))
}

/// Shared directly by UI, capture and writer. The first request fixes the
/// recording boundary, even when the writer is blocked in sync_data().
#[derive(Clone, Default)]
pub struct StopSignal {
    requested: Arc<OnceLock<Instant>>,
    epoch: Arc<OnceLock<Instant>>,
}
impl StopSignal {
    pub fn request(&self) {
        self.requested.get_or_init(Instant::now);
    }
    pub fn requested(&self) -> bool {
        self.requested.get().is_some()
    }
    pub fn limit_ms(&self) -> Option<u64> {
        Some(
            self.requested
                .get()?
                .saturating_duration_since(*self.epoch.get()?)
                .as_millis() as u64,
        )
    }
    fn clip(&self, frame: &mut Frame) {
        let Some(until) = self.limit_ms() else { return };
        frame
            .samples
            .truncate((until.saturating_sub(frame.at_ms) * 16) as usize);
    }
}
pub struct Capture {
    stop: StopSignal,
    worker: Option<thread::JoinHandle<()>>,
}
impl Capture {
    /// Call from a background worker. This can prompt for device permissions.
    /// The callback is serialized on the consumer thread. Return promptly and
    /// drain it through Drop to avoid losing the last packets.
    pub fn start(
        mic: Option<String>,
        send: impl FnMut(Frame) + Send + 'static,
    ) -> Result<Self, String> {
        Self::with_stop(mic, StopSignal::default(), send)
    }
    pub fn with_stop(
        mic: Option<String>,
        stop: StopSignal,
        mut output: impl FnMut(Frame) + Send + 'static,
    ) -> Result<Self, String> {
        let boundary = stop.clone();
        let mut send = move |mut frame: Frame| {
            boundary.clip(&mut frame);
            if !frame.samples.is_empty() {
                output(frame)
            }
        };
        let stopping = stop.clone();
        let (ready, result) = mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("mt-capture".into())
            .spawn(move || {
                let epoch = stopping.epoch.clone();
                let call = Input::new(epoch.clone());
                let voice = Input::new(epoch.clone());
                let streams = start_pair(
                    || microphone(mic, voice.clone()),
                    || {
                        if stopping.requested() {
                            Err("Start cancelled".into())
                        } else {
                            platform::start(call.clone())
                        }
                    },
                );
                let streams = match streams {
                    Ok(pair) => pair,
                    Err(e) => {
                        let _ = ready.send(Err(e));
                        return;
                    }
                };
                let mut tracks = [
                    (call, Timeline::new(Channel::Call)),
                    (voice, Timeline::new(Channel::Mic)),
                ];
                let start = Instant::now();
                let _ = epoch.set(start);
                if ready.send(Ok(())).is_err() {
                    return;
                }
                while !stopping.requested() {
                    for (input, track) in &mut tracks {
                        if let Some(packet) = input.pop() {
                            track.process(packet, &mut send);
                        } else {
                            let now = start.elapsed().as_millis() as u64 * 16;
                            if now > track.cursor + 8000 {
                                track.fill(now - 1600, true, &mut send);
                            }
                        }
                        if input.loss.swap(false, Ordering::AcqRel) {
                            track.emit(true, vec![0; 16], &mut send);
                        }
                    }
                    if tracks.iter().all(|(input, _)| input.packets.is_empty()) {
                        thread::sleep(Duration::from_millis(2));
                    }
                }
                let end = stopping.limit_ms().unwrap() * 16;
                drop(streams);
                let mut both_end = end;
                for (input, track) in &mut tracks {
                    while let Some(packet) = input.pop() {
                        track.process(packet, &mut send);
                    }
                    let lost = input.loss.load(Ordering::Acquire)
                        || track.cursor == 0
                        || end > track.cursor + 1600;
                    if !track.pending.is_empty() {
                        track.pending.resize(16, 0);
                        let tail = std::mem::take(&mut track.pending);
                        track.emit(false, tail, &mut send);
                    }
                    track.fill(
                        end.max(track.cursor + if lost { 16 } else { 0 }),
                        lost,
                        &mut send,
                    );
                    both_end = both_end.max(track.cursor);
                }
                for (_, track) in &mut tracks {
                    track.fill(both_end, false, &mut send);
                }
            })
            .map_err(describe)?;
        result.recv().map_err(describe)??;
        Ok(Self {
            stop,
            worker: Some(worker),
        })
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.request();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_is_independent_of_writer_and_clips_buffered_tail() {
        let stop = StopSignal::default();
        let epoch = Instant::now();
        stop.epoch.set(epoch).unwrap();
        let ui = stop.clone();
        ui.requested.set(epoch + Duration::from_millis(25)).unwrap();
        stop.request();
        assert_eq!(stop.limit_ms(), Some(25));
        let mut last = tone(Channel::Mic, 20, 20);
        stop.clip(&mut last);
        assert_eq!(last.samples.len(), 80);
        let mut after = tone(Channel::Call, 25, 10);
        stop.clip(&mut after);
        assert!(after.samples.is_empty());
    }
    #[test]
    fn second_start_failure_releases_first() {
        let (sender, receiver) = mpsc::channel::<()>();
        let result = start_pair(|| Ok(sender), || Err::<(), _>("tap denied".into()));
        assert_eq!(result.unwrap_err(), "tap denied");
        assert_eq!(receiver.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }

    #[test]
    fn bounded_queue_marks_overflow_and_recovers() {
        let input = Input::new(Arc::new(OnceLock::new()));
        input.enqueue(&[1.; 10], 1, 16000);
        assert!(input.pop().is_none(), "must not capture before joint start");
        input.epoch.set(Instant::now()).unwrap();
        for _ in 0..51 {
            input.enqueue(&[1f32; 320], 2, 16000);
        }
        assert!(input.loss.load(Ordering::Acquire));
        assert_eq!(input.queued_samples.load(Ordering::Relaxed), 8000);
        let packet = input.pop().unwrap();
        assert_eq!(packet.mono[0], 1.);
        input.enqueue(&[1f32; 320], 2, 16000);
        assert_eq!(input.packets.len(), 50);
    }

    fn simulated(channel: Channel, rate: u32, ppm: i64, seconds: u64) -> (u64, u64) {
        let mut track = Timeline::new(channel);
        let len = rate as usize / 100;
        let mut block = [0.; BLOCK];
        for (i, sample) in block.iter_mut().enumerate() {
            *sample = (std::f32::consts::TAU * 400. * i as f32 / rate as f32).sin();
        }
        let mut samples = 0;
        let mut crossings = 0;
        let mut last = 0;
        for i in 0..seconds * 100 {
            let at = i * 10000 * (1000000 + ppm) as u64 / 1000000;
            track.process(
                Packet {
                    mono: block,
                    len,
                    rate,
                    start_us: at,
                },
                &mut |frame| {
                    assert!(!frame.gap);
                    assert_eq!(frame.at_ms * 16, samples);
                    samples += frame.samples.len() as u64;
                    for sample in frame.samples {
                        if last <= 0 && sample > 0 {
                            crossings += 1
                        }
                        last = sample;
                    }
                },
            );
        }
        (samples, crossings)
    }

    #[test]
    fn both_rates_preserve_duration_and_pitch() {
        for rate in [44100, 48000] {
            assert_eq!(simulated(Channel::Mic, rate, 0, 2), (32000, 800));
        }
    }

    #[test]
    fn missing_interval_becomes_silence_on_that_track() {
        let mut timeline = Timeline::new(Channel::Call);
        let mut frames = vec![];
        for start_us in [0, 210000] {
            timeline.process(
                Packet {
                    mono: [1.; BLOCK],
                    len: 160,
                    rate: 16000,
                    start_us,
                },
                &mut |frame| frames.push(frame),
            );
        }
        assert_eq!(frames.last().unwrap().at_ms, 210);
        assert_eq!(
            frames
                .iter()
                .filter(|f| f.gap)
                .map(|f| f.samples.len())
                .sum::<usize>(),
            3200
        );
        assert!(frames
            .iter()
            .filter(|f| f.gap)
            .all(|f| f.samples.iter().all(|s| *s == 0)));
    }

    #[test]
    #[ignore = "accelerated one-hour drift probe"]
    fn hour() {
        for (channel, rate, ppm) in [(Channel::Call, 44100, 120), (Channel::Mic, 48000, -120)] {
            let (n, _) = simulated(channel, rate, ppm, 3600);
            let error = n as i64 - 57600000 * (1000000 + ppm) / 1000000;
            println!("{channel:?}: {} ms error", error as f64 / 16.);
            assert!(error.abs() < 800);
        }
    }
}
