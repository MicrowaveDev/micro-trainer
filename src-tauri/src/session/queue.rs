use super::*;
use serde::Serialize;
use std::{
    cell::RefCell,
    sync::{atomic::AtomicUsize, OnceLock},
};

const LIMIT: usize = 16000 * 6;
const PACKETS: usize = 2048;
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Loss {
    dropped_frames: u64,
    dropped_samples: u64,
    first_ms: Option<u64>,
    last_end_ms: u64,

    queue_full: u64,
    disconnected: u64,
}
impl Loss {
    pub fn reject(&mut self, f: &Frame, full: bool) {
        self.dropped_frames += 1;
        self.dropped_samples += f.samples.len() as u64;
        self.first_ms.get_or_insert(f.at_ms);
        self.last_end_ms = f.at_ms + (f.samples.len() as u64).div_ceil(16);
        if full {
            self.queue_full += 1;
        } else {
            self.disconnected += 1;
        }
    }
    pub fn lost(&self) -> bool {
        self.dropped_frames != 0
    }
}

#[derive(Default, Serialize)]
struct Track {
    #[serde(flatten)]
    loss: Loss,
    #[serde(rename = "highWaterSamples")]
    high_water_samples: usize,
}
#[derive(Default)]
pub(super) struct Metrics {
    queued: [AtomicUsize; 2],
    pub cause: OnceLock<&'static str>,
    pub timeout: AtomicBool,
    pub model_error: AtomicBool,
    disconnected: AtomicBool,
}
pub(super) struct Input {
    send: [mpsc::SyncSender<Frame>; 2],
    wake: mpsc::SyncSender<()>,
    stats: RefCell<[Track; 2]>,
    pub metrics: Arc<Metrics>,
}
pub(super) struct Worker {
    recv: [Receiver<Frame>; 2],
    wake: Receiver<()>,
    pub metrics: Arc<Metrics>,
    credit: i64,
    calls: usize,
}
pub(super) fn pair() -> (Input, Worker) {
    let (a, c) = mpsc::sync_channel(PACKETS);
    let (b, m) = mpsc::sync_channel(PACKETS);
    let (wake, w) = mpsc::sync_channel(1);
    let metrics = Arc::<Metrics>::default();
    (
        Input {
            send: [a, b],
            wake,
            stats: Default::default(),
            metrics: metrics.clone(),
        },
        Worker {
            recv: [c, m],
            wake: w,
            metrics,
            credit: 0,
            calls: 0,
        },
    )
}
impl Input {
    pub fn offer(&self, mut f: Frame) -> bool {
        let i = usize::from(f.channel == Channel::Mic);
        let mut stats = self.stats.borrow_mut();
        let s = &mut stats[i];
        let n = f.samples.len();
        let q = &self.metrics.queued[i];
        let full = if self.metrics.disconnected.load(SeqCst) {
            false
        } else if let Ok(prev) = reserve(q, n) {
            // A clipped packet may still own the original large allocation.
            f.samples.shrink_to_fit();
            match self.send[i].try_send(f) {
                Ok(()) => {
                    s.high_water_samples = s.high_water_samples.max(prev + n);
                    let _ = self.wake.try_send(());
                    return true;
                }
                Err(e) => {
                    q.fetch_sub(n, SeqCst);
                    let full = matches!(e, mpsc::TrySendError::Full(_));
                    f = match e {
                        mpsc::TrySendError::Full(f) | mpsc::TrySendError::Disconnected(f) => f,
                    };
                    full
                }
            }
        } else {
            true
        };
        s.loss.reject(&f, full);
        let _ = self
            .metrics
            .cause
            .set(if full { "queueFull" } else { "disconnected" });
        false
    }
    pub fn summary(&self) -> Value {
        json!(*self.stats.borrow())
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.metrics.disconnected.store(true, SeqCst);
    }
}
impl Worker {
    pub fn take(&mut self) -> Option<Frame> {
        // Spend two Call samples per Mic sample, sixteen above 250 ms of Call.
        // Discard unused priority when a track is idle. Cap tiny packet bursts.
        let behind = self.metrics.queued[0].load(SeqCst) > 4000;
        let first = usize::from(self.credit > 0 || self.calls >= 32);
        for i in [first, 1 - first] {
            if let Ok(f) = self.recv[i].try_recv() {
                let n = f.samples.len();
                self.metrics.queued[i].fetch_sub(n, SeqCst);
                if i != first {
                    self.credit = 0;
                }
                if i == 0 {
                    self.calls = self.calls.saturating_add(1);
                    self.credit += n as i64;
                } else {
                    self.calls = 0;
                    self.credit -= if behind { 16 } else { 2 } * n as i64;
                }
                return Some(f);
            }
        }
        self.calls = 0;
        self.credit = 0;
        None
    }
    pub fn next(&mut self) -> Option<Frame> {
        loop {
            if self.metrics.timeout.load(SeqCst) {
                return None;
            }
            if let Some(f) = self.take() {
                return Some(f);
            }
            // Sender drops both data channels before the wake channel.
            // Recheck for a final arrival racing with disconnection.
            if self.wake.recv().is_err() {
                return self.take();
            }
        }
    }
}
impl Metrics {
    pub fn fail_model(&self) {
        let _ = self.cause.set("modelError");
        self.model_error.store(true, SeqCst);
    }
    fn report(&self, mut tracks: Value, finished: bool) -> Value {
        for i in 0..2 {
            tracks[i]["queuedSamples"] = json!(self.queued[i].load(SeqCst));
        }
        let cause = self.cause.get();
        json!({"status":if cause.is_some(){"Partial"}else if finished{"Complete"}else{"Running"},
          "cause":cause,"modelError":self.model_error.load(SeqCst),"shutdownTimeout":self.timeout.load(SeqCst),
          "call":tracks[0],"mic":tracks[1]})
    }
}
impl Input {
    pub fn report(&self, finished: bool) -> Value {
        self.metrics.report(self.summary(), finished)
    }
}
impl Decoder {
    pub fn finish(self, wait: Duration) -> Value {
        let tracks = self.input.summary();
        let metrics = self.input.metrics.clone();
        drop(self.input);
        if let Err(e) = self.done.recv_timeout(wait) {
            let reason = match e {
                mpsc::RecvTimeoutError::Disconnected => "disconnected",
                mpsc::RecvTimeoutError::Timeout => {
                    metrics.timeout.store(true, SeqCst);
                    "shutdownTimeout"
                }
            };
            let _ = metrics.cause.set(reason);
        }
        metrics.report(tracks, true)
    }
}
// The sole producer can only race with decrements.
fn reserve(q: &AtomicUsize, n: usize) -> Result<usize, ()> {
    if n > LIMIT - q.load(SeqCst) {
        return Err(());
    }
    Ok(q.fetch_add(n, SeqCst))
}
