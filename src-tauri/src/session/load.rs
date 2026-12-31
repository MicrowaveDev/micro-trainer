// Deterministic service opportunities, one per packet per track per tick
// at real time, four total when catching up, one total under overload.
use std::sync::mpsc::{sync_channel, TrySendError};

trait Policy {
    fn offer(&mut self, i: usize, at: u64, ms: u64) -> bool;
    fn next(&mut self) -> Option<(usize, u64)>;
}
struct Legacy {
    inputs: [std::sync::mpsc::SyncSender<u64>; 2],
    outputs: [std::sync::mpsc::Receiver<u64>; 2],
}
impl Legacy {
    fn new() -> Self {
        Self::with_capacity(240, 160)
    }
    fn with_capacity(call_packets: usize, mic_packets: usize) -> Self {
        let (call, c) = sync_channel(call_packets);
        let (mic, m) = sync_channel(mic_packets);
        Self {
            inputs: [call, mic],
            outputs: [c, m],
        }
    }
}
impl Policy for Legacy {
    fn offer(&mut self, i: usize, at: u64, _: u64) -> bool {
        self.inputs[i].try_send(at).is_ok()
    }
    fn next(&mut self) -> Option<(usize, u64)> {
        self.outputs
            .iter()
            .enumerate()
            .find_map(|(i, r)| r.try_recv().ok().map(|t| (i, t)))
    }
}
fn run(mut p: impl Policy, ms: u64, stall: u64, rate: usize) -> ([u64; 2], [u64; 2]) {
    let mut loss = [0; 2];
    let mut delay = [0; 2];
    let mut last = [None; 2];
    let mut tick = 0;
    loop {
        if tick < 20000 {
            for i in 0..2 {
                if !p.offer(i, tick, ms) {
                    loss[i] += ms;
                }
            }
        }
        if tick >= stall {
            for _ in 0..rate {
                if let Some((i, t)) = p.next() {
                    assert!(last[i].is_none_or(|v| t > v));
                    last[i] = Some(t);
                    delay[i] = delay[i].max(tick - t);
                } else if tick >= 20000 {
                    return (loss, delay);
                }
            }
        }
        tick += ms;
        assert!(tick < 70000);
    }
}
#[test]
fn baseline() {
    for ms in [5, 10, 20, 40] {
        for (stall, rate) in [(3000, 4), (0, 1)] {
            let (loss, delay) = run(Legacy::new(), ms, stall, rate);
            println!("legacy {ms}ms stall={stall} loss={loss:?} max wait incl drain={delay:?}");
            if rate == 1 {
                assert_eq!(delay, [0, 20000]);
                assert_eq!(loss, [0, 20000 - 160 * ms]);
            } else {
                // Mic keeps overflowing while strict priority empties Call.
                let measured = match ms {
                    5 => [1805, 2600],
                    10 => [610, 2200],
                    20 => [0, 820],
                    40 => [0, 0],
                    _ => unreachable!(),
                };
                assert_eq!(loss, measured);
            }
        }
    }
    let Legacy { inputs, outputs } = Legacy::new();
    drop(outputs);
    assert!(matches!(
        inputs[0].try_send(0),
        Err(TrySendError::Disconnected(_))
    ));
}

use super::{queue, Channel, Frame};
struct Current(queue::Input, queue::Worker);
impl Policy for Current {
    fn offer(&mut self, i: usize, at: u64, ms: u64) -> bool {
        self.0.offer(Frame {
            channel: [Channel::Call, Channel::Mic][i],
            at_ms: at,
            samples: vec![0; ms as usize * 16],
            gap: false,
        })
    }
    fn next(&mut self) -> Option<(usize, u64)> {
        self.1
            .take()
            .map(|f| (usize::from(f.channel == Channel::Mic), f.at_ms))
    }
}
#[test]
fn compare() {
    for ms in [5, 10, 20, 40] {
        for (stall, rate) in [(3000, 4), (0, 1)] {
            let (a, b) = queue::pair();
            let (loss, delay) = run(Current(a, b), ms, stall, rate);
            println!("current {ms}ms stall={stall} loss={loss:?} max wait incl drain={delay:?}");
            if rate == 4 {
                assert_eq!(loss, [0; 2]);
                assert!(delay[1] < 4000);
            } else {
                assert_eq!(loss[0], 0);
                assert!(loss[1] < 13000 && delay[1] == 20000 && delay[0] < 1600);
            }
        }
    }
}
#[test]
fn bounds_disconnect_and_stop() {
    let (a, b) = queue::pair();
    let mut p = Current(a, b);
    assert!(!p.offer(0, 0, 6001));
    for _ in 0..2048 {
        assert!(p.0.offer(Frame {
            channel: Channel::Mic,
            at_ms: 0,
            samples: vec![1],
            gap: false
        }));
    }
    assert!(!p.offer(1, 128, 1));
    assert_eq!(p.0.summary()[1]["highWaterSamples"], 2048);
    drop(p.1);
    assert!(!p.0.offer(Frame {
        channel: Channel::Call,
        at_ms: 100,
        samples: vec![0; 160],
        gap: false
    }));
    assert_eq!(p.0.summary()[0]["disconnected"], 1);
    assert_eq!(p.0.metrics.cause.get(), Some(&"queueFull"));
    let (a, mut b) = queue::pair();
    let t = std::thread::spawn(move || {
        assert_eq!(b.next().unwrap().at_ms, 7);
        assert!(b.next().is_none())
    });
    assert!(a.offer(Frame {
        channel: Channel::Call,
        at_ms: 7,
        samples: vec![1],
        gap: false
    }));
    drop(a);
    t.join().unwrap();
}

fn mixed(mut policy: impl Policy, mic: u64) -> ([u64; 2], [u64; 2], [u64; 2], [u64; 2]) {
    let mut served = [0; 2];
    let mut free = 0;
    let mut loss = [0; 2];
    let mut live = [0; 2];
    let mut drain = [0; 2];
    // Service cost proportional to samples, one second of PCM per second.
    for now in 0..=40000 {
        if now < 20000 {
            for (i, n) in [10, mic].into_iter().enumerate() {
                if now % n == 0 && !policy.offer(i, now, n) {
                    loss[i] += n;
                }
            }
        }
        if now >= free {
            if let Some((i, t)) = policy.next() {
                let wait = if now < 20000 {
                    served[i] += [10, mic][i].min(20000 - now);
                    &mut live
                } else {
                    &mut drain
                };
                wait[i] = wait[i].max(now - t);
                free = now + [10, mic][i];
            }
        }
    }
    (loss, live, drain, served)
}
#[test]
fn contention() {
    for mic in [5, 10, 20] {
        let (a, b) = queue::pair();
        let legacy = mixed(Legacy::new(), mic);
        let strict = mixed(Legacy::with_capacity(600, 6000 / mic as usize), mic);
        assert_eq!(strict.0, [0, 14000]);
        assert_eq!(strict.3, [20000, 0]);
        let current = mixed(Current(a, b), mic);
        assert_eq!(current.3.iter().sum::<u64>(), 20000);
        println!(
            "Call 10 Mic {mic}: loss/live max/drain max/served live {legacy:?} -> {current:?}"
        );
        assert!(
            current.0[1] < legacy.0[1]
                && current.1[0] < 1500
                && current.3[1] >= 1300
                && legacy.3[1] == 0
        );
    }
}

#[test]
fn shutdown_and_disconnect_are_distinct() {
    use super::{mpsc, Decoder, Duration};
    for cause in ["modelError", "shutdownTimeout", "disconnected"] {
        let (input, worker) = queue::pair();
        let (tx, done) = mpsc::channel();
        let mut signal = Some(tx);
        if cause == "modelError" {
            worker.metrics.fail_model();
        }
        if cause != "shutdownTimeout" {
            drop(signal.take());
        }
        let report = Decoder { input, done }.finish(Duration::ZERO);
        assert_eq!(report["cause"], cause);
        assert_eq!(report["status"], "Partial");
        assert_eq!(report["shutdownTimeout"], cause == "shutdownTimeout");
    }
}

#[test]
fn long_stall_is_bounded_and_reports_loss() {
    for ms in [5, 10, 20, 40] {
        let (a, b) = queue::pair();
        let mut p = Current(a, b);
        for at in (0..6500).step_by(ms as usize) {
            for i in 0..2 {
                assert_eq!(p.offer(i, at, ms), at < 6000);
            }
        }
        let report = p.0.report(false);
        for name in ["call", "mic"] {
            let t = &report[name];
            assert_eq!(t["highWaterSamples"], 96000);
            assert_eq!(t["firstMs"], 6000);
            let dropped = 500_u64.div_ceil(ms);
            assert_eq!(t["droppedFrames"], dropped);
            assert_eq!(t["lastEndMs"], 6000 + dropped * ms);
            assert_eq!(t["droppedSamples"], dropped * ms * 16);
        }
    }
}

#[test]
fn full_recognizer_cannot_truncate_the_saved_recording() {
    use super::*;
    let d = tempfile::tempdir().unwrap();
    let mut a = Archive::start(d.path(), "test", "", "replay").unwrap();
    a.meta["transcription"] = json!(true);
    let (tx, rx) = mpsc::channel();
    let mut job = Job {
        #[cfg(early_live)]
        early: None,
        opts: Default::default(),
        lib: fixture(),
        state: Default::default(),
        stop: Default::default(),
        tx,
        rx,
        start: Instant::now(),
        cursor: [0; 2],
        interview: Default::default(),
        reason: None,
        network_down: Default::default(),
    };
    let (input, mut worker) = queue::pair();
    let (end, done) = mpsc::channel();
    let decoder = Some(Decoder { input, done });
    for at in (0..6500).step_by(100) {
        for ch in [Channel::Call, Channel::Mic] {
            job.frame(&mut a, tone(ch, at, 100), &decoder, &mut [0.; 2])
                .unwrap();
        }
    }
    let drain = thread::spawn(move || {
        let mut count = 0;
        while worker.next().is_some() {
            count += 1;
        }
        end.send(()).unwrap();
        count
    });
    a.recognition(decoder.unwrap().finish(Duration::from_secs(2)));
    let meta = a.finish_report(job.reason).unwrap();
    assert_eq!(drain.join().unwrap(), 120);
    assert_eq!(meta["status"], "Saved");
    assert_eq!(meta["samples"], json!([104000, 104000]));
    for track in ["call", "mic"] {
        assert_eq!(meta["recognition"][track]["droppedSamples"], 8000);
    }
    assert!(repair::eligible(&meta));
}
