//! Optional Call recognition receives contiguous 16 kHz audio, independently
//! of how often the source publishes a replacement hypothesis.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

pub trait Source {
    type Model;
    /// Never block final recognition. A streaming source must return Err on
    /// overflow. A snapshot source may skip a redundant decode of buffered PCM.
    fn push(&mut self, model: &Self::Model, pcm: &[i16]) -> Result<(), ()>;
    fn finish(&mut self) -> Result<(), ()> {
        Ok(())
    }
}

pub struct CallFeed<S> {
    source: S,
    enabled: Arc<AtomicBool>,
    samples: u64,
}

impl<S: Source> CallFeed<S> {
    pub fn new(source: S, enabled: Arc<AtomicBool>) -> Self {
        Self {
            source,
            enabled,
            samples: 0,
        }
    }
    // A single failure retires the stream. Never resume after a skipped block.
    pub fn push(&mut self, model: &S::Model, at_ms: u64, pcm: &[i16]) -> Result<(), ()> {
        if !self.enabled.load(Ordering::Acquire) {
            return Ok(());
        }
        if self.samples / 16 != at_ms || self.source.push(model, pcm).is_err() {
            self.enabled.store(false, Ordering::Release);
            return Err(());
        }
        self.samples += pcm.len() as u64;
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), ()> {
        if self.enabled.load(Ordering::Acquire) {
            self.source.finish()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    struct Streaming(mpsc::SyncSender<Vec<i16>>);
    impl Source for Streaming {
        type Model = ();
        fn push(&mut self, _: &(), pcm: &[i16]) -> Result<(), ()> {
            self.0.try_send(pcm.to_vec()).map_err(|_| ())
        }
        fn finish(&mut self) -> Result<(), ()> {
            self.0.try_send(vec![]).map_err(|_| ())
        }
    }

    #[test]
    fn continuous_source_gets_every_sample_and_one_flush() {
        let (send, receive) = mpsc::sync_channel(4);
        let mut feed = CallFeed::new(Streaming(send), Arc::new(AtomicBool::new(true)));
        let audio: Vec<i16> = (0..1297).collect();
        for (i, chunk) in audio.chunks(640).enumerate() {
            feed.push(&(), i as u64 * 40, chunk).unwrap();
        }
        feed.finish().unwrap();
        let mut blocks: Vec<_> = receive.into_iter().collect();
        assert_eq!(blocks.pop(), Some(vec![]));
        assert_eq!(blocks.concat(), audio);
    }

    #[test]
    fn overload_gap_disconnect_and_flush_fail_explicitly() {
        for failure in ["full", "gap", "closed", "flush"] {
            let (send, receive) = mpsc::sync_channel(1);
            let mut feed = CallFeed::new(Streaming(send), Arc::new(AtomicBool::new(true)));
            feed.push(&(), 0, &[1; 640]).unwrap();
            if failure == "flush" {
                assert!(feed.finish().is_err());
                continue;
            }
            if failure == "closed" {
                drop(receive);
                assert!(feed.push(&(), 40, &[2; 640]).is_err());
                continue;
            }
            if failure == "gap" {
                assert_eq!(receive.try_recv().unwrap(), [1; 640]);
                assert!(feed.push(&(), 80, &[2; 640]).is_err());
            } else {
                assert!(feed.push(&(), 40, &[2; 640]).is_err());
                assert_eq!(receive.try_recv().unwrap(), [1; 640]);
            }
            feed.push(&(), 80, &[3; 640]).unwrap();
            feed.finish().unwrap();
            assert!(receive.try_recv().is_err());
        }
    }
}
