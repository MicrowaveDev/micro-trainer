//! One in-flight decode, no backlog.
use crate::{
    call_feed::{CallFeed, Source},
    session::Command,
};
use mt_transcription::Speech;
use serde_json::json;
use std::{
    sync::{atomic::Ordering, mpsc},
    thread,
};

type Work = Box<dyn FnOnce(&mut Speech) + Send>;

// A full mailbox discards only this snapshot. The primary recognizer
// already consumed the PCM, and later snapshots include the entire segment.
fn schedule<T, M>(send: &mpsc::SyncSender<T>, job: T, metadata: M) -> Result<Option<M>, ()> {
    match send.try_send(job) {
        Ok(()) => Ok(Some(metadata)),
        Err(mpsc::TrySendError::Full(_)) => Ok(None),
        Err(mpsc::TrySendError::Disconnected(_)) => Err(()),
    }
}

pub struct Whisper {
    send: mpsc::SyncSender<Work>,
    tx: mpsc::Sender<Command>,
    after: u64,
    segment: Option<u64>,
    revision: u64,
}

pub fn worker(
    mut speech: Speech,
    tx: mpsc::Sender<Command>,
    live: &mut crate::early::Live,
) -> CallFeed<Whisper> {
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
    CallFeed::new(
        Whisper {
            send,
            tx,
            after: 0,
            segment: None,
            revision: 0,
        },
        enabled,
    )
}

impl Source for Whisper {
    type Model = Speech;
    fn push(&mut self, model: &Speech, _pcm: &[i16]) -> Result<(), ()> {
        let Some((start, end, decode)) = model.prefix(self.after) else {
            return Ok(());
        };
        let rev = if self.segment == Some(start) {
            self.revision + 1
        } else {
            1
        };
        let tx = self.tx.clone();
        let job: Work = Box::new(move |speech| {
            let result = decode(speech);
            if speech.decoder_failed() {
                return;
            }
            let row = json!({"turnId":format!("prefix-{start}"),"revision":rev,"channel":"Call",
                    "startMs":start,"segmentMs":start,"endMs":end,"error":result.as_ref().err(),"text":result.unwrap_or_default()});
            let _ = tx.send(Command::Prefix(row));
        });
        if let Some(next) = schedule(&self.send, job, (end, Some(start), rev))? {
            (self.after, self.segment, self.revision) = next;
        }
        Ok(())
    }
}

#[test]
fn full_skips_one_snapshot_disconnect_fails() {
    let (send, recv) = mpsc::sync_channel(1);
    let offer = |n| schedule(&send, n, n);
    assert_eq!(offer(1), Ok(Some(1)));
    assert_eq!(offer(2), Ok(None));
    assert_eq!(recv.try_recv().unwrap(), 1);
    assert_eq!(offer(3), Ok(Some(3)));
    drop(recv);
    assert!(offer(4).is_err());
}
