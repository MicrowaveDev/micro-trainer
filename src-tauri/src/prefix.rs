//! One in-flight decode, no backlog.
use crate::session::Command;
use mt_transcription::Speech;
use serde_json::json;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

type Work = Box<dyn FnOnce(&mut Speech) + Send>;

fn schedule<T, M>(
    enabled: &AtomicBool,
    send: &mpsc::SyncSender<T>,
    snapshot: impl FnOnce() -> Option<(T, M)>,
) -> Option<M> {
    if !enabled.load(Ordering::Acquire) {
        return None;
    }
    let (job, metadata) = snapshot()?;
    match send.try_send(job) {
        Ok(()) => Some(metadata),
        Err(mpsc::TrySendError::Full(_)) => None,
        Err(mpsc::TrySendError::Disconnected(_)) => {
            enabled.store(false, Ordering::Release);
            None
        }
    }
}

pub fn worker(
    mut speech: Speech,
    tx: mpsc::Sender<Command>,
    live: &mut crate::early::Live,
) -> impl FnMut(&Speech) {
    let (send, receive) = mpsc::sync_channel::<Work>(0);
    let enabled = live.prefixes.clone();
    let running = enabled.clone();
    let errors = tx.clone();
    let handle = thread::spawn(move || {
        while running.load(Ordering::Acquire) {
            let job = match receive.recv_timeout(std::time::Duration::from_millis(40)) {
                Ok(job) => job,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            };
            job(&mut speech);
            if speech.decoder_failed() {
                running.store(false, Ordering::Release);
                let _ = errors.send(Command::PrefixFailed);
                break;
            }
        }
    });
    live.track(handle);
    let (mut after, mut segment, mut revision) = (0, None, 0);
    move |model| {
        let submitted = schedule(&enabled, &send, || {
            let (start, end, decode) = model.prefix(after)?;
            let rev = if segment == Some(start) {
                revision + 1
            } else {
                1
            };
            let tx = tx.clone();
            let job: Work = Box::new(move |speech| {
                let result = decode(speech);
                if speech.decoder_failed() {
                    return;
                }
                let row = json!({"turnId":format!("prefix-{start}"),"revision":rev,"channel":"Call",
                    "startMs":start,"segmentMs":start,"endMs":end,"error":result.as_ref().err(),"text":result.unwrap_or_default()});
                let _ = tx.send(Command::Prefix(row));
            });
            Some((job, (end, Some(start), rev)))
        });
        if let Some(next) = submitted {
            (after, segment, revision) = next;
        }
    }
}

#[test]
fn full_skips_one_snapshot_disconnect_disables_future_snapshots() {
    let (send, recv) = mpsc::sync_channel(1);
    let enabled = AtomicBool::new(true);
    let offer = |n| schedule(&enabled, &send, || Some((n, n)));
    assert_eq!(offer(1), Some(1));
    assert_eq!(offer(2), None);
    assert_eq!(recv.recv().unwrap(), 1);
    assert_eq!(offer(3), Some(3));
    drop(recv);
    assert_eq!(offer(4), None);
    assert_eq!(
        schedule::<_, u32>(&enabled, &send, || panic!("cloned PCM after disconnect")),
        None
    );
}
