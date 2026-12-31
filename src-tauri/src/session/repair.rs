// Only the session thread may publish. A slow native worker receives no
// writer, session state, request credentials or suggestion callbacks.
use super::*;
use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
};

const OUTPUT: &str = "transcript-restored.json";
const FAILURE: &str = "transcript-repair-error.json";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Default)]
pub(super) struct Lifecycle {
    pub cancel: AtomicBool,
    pub occupied: Arc<AtomicBool>,
}
pub(super) struct Lease(Arc<Lifecycle>);
impl Lifecycle {
    pub fn acquire(self: &Arc<Self>) -> Option<Lease> {
        (!self.occupied.swap(true, SeqCst)).then(|| Lease(self.clone()))
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.occupied.store(false, SeqCst);
    }
}

pub(super) fn eligible(meta: &Value) -> bool {
    let r = &meta["recognition"];
    meta["status"] == "Saved"
        && meta["transcription"] == true
        && r["status"] == "Partial"
        && r["modelError"] == false
        && r["shutdownTimeout"] == false
        && r["markdownError"] != true
        && r["journalWriteError"] != true
        && r["journalDamage"].is_null()
        && matches!(r["cause"].as_str(), Some("queueFull" | "disconnected"))
        && meta["parts"] == json!([["call.wav"], ["mic.wav"]])
}

fn replay(
    dir: &Path,
    counts: [u64; 2],
    life: &Lifecycle,
    mut decode: impl FnMut(Option<(&str, u64, &[i16])>) -> Result<Vec<Turn>>,
) -> Result<Vec<Value>> {
    let mut tracks = mt_archive::replay_tracks(dir, counts).map_err(|_| "invalidAudio")?;
    let mut rows = HashMap::<String, Turn>::new();
    let mut remaining = 8 * 1024 * 1024usize;
    let mut collect = |turns: Vec<Turn>| -> Result<()> {
        for t in turns {
            remaining = remaining
                .checked_sub(t.text.len() + t.turn_id.len() + 128)
                .ok_or("tooLarge")?;
            if rows
                .get(&t.turn_id)
                .is_none_or(|old| old.revision < t.revision)
            {
                rows.insert(t.turn_id.clone(), t);
            }
        }
        Ok(())
    };
    let mut buf = [0; 1280];
    for at in (0..counts[0].max(counts[1])).step_by(640) {
        for (i, ch) in ["Call", "Mic"].into_iter().enumerate() {
            if life.cancel.load(SeqCst) {
                return Err("cancelled");
            }
            let n = counts[i].saturating_sub(at).min(640) as usize;
            if n == 0 {
                continue;
            }
            let bytes = &mut buf[..2 * n];
            tracks[i].read_exact(bytes).map_err(|_| "invalidAudio")?;
            let pcm: Vec<_> = bytes
                .chunks_exact(2)
                .map(|p| i16::from_le_bytes([p[0], p[1]]))
                .collect();
            collect(decode(Some((ch, at / 16, &pcm)))?)?;
        }
    }
    for mut track in tracks {
        if track.read(&mut buf).map_err(|_| "invalidAudio")? != 0 {
            return Err("invalidAudio");
        }
    }
    collect(decode(None)?)?;
    if rows.is_empty() {
        return Err("noSpeech");
    }
    let mut ordered: Vec<_> = rows.into_values().collect();
    ordered.sort_by(|a, b| {
        (a.start_ms, &a.channel, &a.turn_id).cmp(&(b.start_ms, &b.channel, &b.turn_id))
    });
    Ok(ordered
        .into_iter()
        .map(|t| {
            json!({"channel":t.channel,"turnId":t.turn_id,
        "startMs":t.start_ms,"endMs":t.end_ms,"revision":t.revision,"text":t.text})
        })
        .collect())
}

fn supervise<T: Send + 'static>(
    life: &Arc<Lifecycle>,
    limit: Duration,
    work: impl FnOnce(&Lifecycle) -> Result<T> + Send + 'static,
) -> Result<T> {
    if life.cancel.load(SeqCst) {
        return Err("cancelled");
    }
    let lease = life.acquire().ok_or("busy")?;
    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    thread::Builder::new()
        .spawn(move || {
            let result = work(&lease.0);
            drop(lease);
            let _ = tx.send(result);
        })
        .map_err(|_| "workerFailed")?;
    loop {
        let result = rx.recv_timeout(Duration::from_millis(50));
        if life.cancel.load(SeqCst) {
            return Err("cancelled");
        }
        if start.elapsed() >= limit {
            life.cancel.store(true, SeqCst);
            return Err("timeout");
        }
        match result {
            Ok(value) => return value,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("workerFailed"),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

// Pin the session directory before exposing the repair action. A user can
// move a recording or replace its path while the decoder is running.
#[derive(Clone)]
pub(super) struct Destination {
    dir: PathBuf,
    id: String,
    original: std::fs::Metadata,
}
impl Destination {
    pub fn new(dir: &Path, id: &str) -> Result<Self> {
        let target = Self {
            dir: dir.to_owned(),
            id: id.to_owned(),
            original: dir.symlink_metadata().map_err(|_| "destinationChanged")?,
        };
        target.validate()?;
        Ok(target)
    }
    fn validate(&self) -> Result<()> {
        let error = "destinationChanged";
        let md = self.dir.symlink_metadata().map_err(|_| error)?;
        if !md.is_dir() {
            return Err(error);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if md.dev() != self.original.dev()
                || md.ino() != self.original.ino()
                || md.mode() & 0o077 != 0
            {
                return Err(error);
            }
        }
        #[cfg(not(unix))]
        if md.created().map_err(|_| error)? != self.original.created().map_err(|_| error)? {
            return Err(error);
        }
        let path = self.dir.join("session.json");
        if !path
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= 16 * 1024 * 1024)
        {
            return Err(error);
        }
        let meta: Value =
            serde_json::from_slice(&std::fs::read(path).map_err(|_| error)?).map_err(|_| error)?;
        if meta["sessionId"] != self.id || !eligible(&meta) {
            return Err(error);
        }
        Ok(())
    }
    fn publish(&self, file: &str, data: &Value, life: &Lifecycle) -> Result<()> {
        self.validate()?;
        let failed = "writeFailed";
        let mut tmp = tempfile::NamedTempFile::new_in(&self.dir).map_err(|_| failed)?;
        serde_json::to_writer_pretty(&mut tmp, data).map_err(|_| failed)?;
        tmp.flush().map_err(|_| failed)?;
        tmp.as_file().sync_all().map_err(|_| failed)?;
        self.validate()?;
        if file == OUTPUT && life.cancel.load(SeqCst) {
            return Err("cancelled");
        }
        tmp.persist_noclobber(self.dir.join(file))
            .map_err(|_| failed)?;
        Ok(())
    }
}
pub(super) fn run(opts: &Options, dest: &Destination, counts: [u64; 2]) -> &'static str {
    if [OUTPUT, FAILURE]
        .iter()
        .any(|f| dest.dir.join(f).try_exists().unwrap_or(true))
    {
        return "existingOutput";
    }
    let source = dest.clone();
    let (model, vad, lang, managed) = (
        opts.model.clone(),
        opts.silero.clone(),
        opts.language.clone(),
        opts.managed_speech,
    );
    let result = supervise(&opts.lifecycle, Duration::from_secs(3600), move |life| {
        if managed {
            crate::models::verify_selection(&model, &vad).map_err(|_| "modelError")?;
        }
        let mut speech = Speech::load_language(&model, &vad, &lang).map_err(|_| "modelError")?;
        source.validate()?;
        replay(&source.dir, counts, life, |block| {
            match block {
                Some((ch, ms, samples)) => speech.push(ch, ms, samples),
                None => speech.finish(),
            }
            .map_err(|_| "modelError")
        })
    });
    record(opts, dest, counts, result)
}

fn record(
    opts: &Options,
    dest: &Destination,
    counts: [u64; 2],
    result: Result<Vec<Value>>,
) -> &'static str {
    let outcome=result.and_then(|rows|{
        if opts.lifecycle.cancel.load(SeqCst){return Err("cancelled")}
        let output=json!({"version":1,"sessionId":dest.id,"source":"offline-whisper","language":opts.language,
            "tracks":["call.wav","mic.wav"],"samples":counts,"status":"Restored","turns":rows});
        dest.publish(OUTPUT,&output,&opts.lifecycle)
    });
    match outcome {
        Ok(()) => "Restored",
        Err(reason) => {
            let _ = dest.publish(
                FAILURE,
                &json!({"sessionId":dest.id,"status":"Partial","reason":reason}),
                &opts.lifecycle,
            );
            reason
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn fixture() -> (tempfile::TempDir, PathBuf, Value) {
        let tmp = tempfile::tempdir().unwrap();
        let mut a = Archive::start(tmp.path(), "test", "", "replay").unwrap();
        a.meta["transcription"] = json!(true);
        a.meta["recognition"] = json!({"cause":"queueFull","status":"Partial","modelError":false,"shutdownTimeout":false});
        a.audio(0, &[1; 641]).unwrap();
        a.audio(1, &[2; 641]).unwrap();
        a.turn(&json!({"turnId":"original","text":"live"})).unwrap();
        let dir = a.dir.clone();
        let meta = a.finish_report(None).unwrap();
        (tmp, dir, meta)
    }
    fn turn(channel: &str, start: u64, rev: u32) -> Turn {
        Turn {
            channel: channel.into(),
            start_ms: start,
            segment_ms: start,
            end_ms: start + 2,
            text: "synthetic".into(),
            turn_id: channel.into(),
            revision: rev,
            query: true,
        }
    }
    #[test]
    fn replay_preserves_originals_and_publishes_only_complete_sorted_turns() {
        let (_tmp, dir, meta) = fixture();
        assert!(eligible(&meta));
        let originals = || {
            [
                "session.json",
                "transcript.jsonl",
                "interview.md",
                "call.wav",
                "mic.wav",
            ]
            .map(|p| fs::read(dir.join(p)).unwrap())
        };
        let before = originals();
        let opts = Options::default();
        let mut seen = vec![];
        let result = replay(&dir, [641; 2], &opts.lifecycle, |f| {
            if let Some((ch, ms, samples)) = f {
                seen.push((ch.to_owned(), ms, samples.len()));
                assert!(samples
                    .iter()
                    .all(|v| *v == if ch == "Call" { 1 } else { 2 }));
                Ok(vec![turn("Mic", 10, 1)])
            } else {
                Ok(vec![turn("Mic", 10, 2), turn("Call", 0, 1)])
            }
        });
        assert_eq!(seen.len(), 4);
        assert_eq!(seen[2], ("Call".into(), 40, 1));
        assert_eq!(seen[3], ("Mic".into(), 40, 1));
        assert_eq!(
            record(
                &opts,
                &Destination::new(&dir, "test").unwrap(),
                [641; 2],
                result
            ),
            "Restored"
        );
        let out = fs::read(dir.join(OUTPUT)).unwrap();
        let v: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(v["turns"].as_array().unwrap().len(), 2);
        assert_eq!(v["turns"][0]["channel"], "Call");
        assert_eq!(v["turns"][1]["revision"], 2);
        assert_eq!(
            run(&opts, &Destination::new(&dir, "test").unwrap(), [641; 2]),
            "existingOutput"
        );
        assert!(Destination::new(&dir, "test")
            .unwrap()
            .publish(OUTPUT, &Value::Null, &opts.lifecycle)
            .is_err());
        assert_eq!(out, fs::read(dir.join(OUTPUT)).unwrap());
        assert_eq!(before, originals());
    }
    #[test]
    fn damaged_or_unfinished_input_cannot_publish() {
        let (_tmp, dir, mut meta) = fixture();
        meta["status"] = json!("Partial");
        assert!(!eligible(&meta));
        meta["status"] = json!("Saved");
        meta["recognition"]["modelError"] = json!(true);
        assert!(!eligible(&meta));
        let opts = Options::default();
        let result = replay(&dir, [641; 2], &opts.lifecycle, |f| {
            if f.is_none() {
                Err("modelError")
            } else {
                Ok(vec![turn("Call", 0, 1)])
            }
        });
        assert_eq!(
            record(
                &opts,
                &Destination::new(&dir, "test").unwrap(),
                [641; 2],
                result
            ),
            "modelError"
        );
        assert!(!dir.join(OUTPUT).exists());
        assert!(fs::read_to_string(dir.join(FAILURE))
            .unwrap()
            .contains("modelError"));
        assert_eq!(
            replay(&dir, [641; 2], &opts.lifecycle, |_| Ok(vec![])),
            Err("noSpeech")
        );
        assert!(mt_archive::replay_tracks(&dir, [640; 2]).is_err());
        fs::write(dir.join("mic.wav"), vec![0; 44 + 1282]).unwrap();
        assert_eq!(
            replay(&dir, [641; 2], &opts.lifecycle, |_| panic!()),
            Err("invalidAudio")
        );
        #[cfg(unix)]
        {
            fs::remove_file(dir.join("mic.wav")).unwrap();
            std::os::unix::fs::symlink(dir.join("call.wav"), dir.join("mic.wav")).unwrap();
            assert!(mt_archive::replay_tracks(&dir, [641; 2]).is_err());
        }
    }
    #[test]
    fn moved_destination_and_cancel_cannot_receive_text() {
        let (tmp, dir, mut meta) = fixture();
        let dest = Destination::new(&dir, "test").unwrap();
        let life = Lifecycle::default();
        life.cancel.store(true, SeqCst);
        assert_eq!(dest.publish(OUTPUT, &Value::Null, &life), Err("cancelled"));
        life.cancel.store(false, SeqCst);
        meta["sessionId"] = json!("other");
        fs::write(dir.join("session.json"), meta.to_string()).unwrap();
        assert_eq!(
            dest.publish(FAILURE, &Value::Null, &life),
            Err("destinationChanged")
        );
        meta["sessionId"] = json!("test");
        fs::write(dir.join("session.json"), meta.to_string()).unwrap();
        let moved = tmp.path().join("moved");
        fs::rename(&dir, &moved).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&moved, &dir).unwrap();
            assert!(dest.publish(OUTPUT, &Value::Null, &life).is_err());
            fs::remove_file(&dir).unwrap();
        }
        fs::create_dir(&dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        fs::copy(moved.join("session.json"), dir.join("session.json")).unwrap();
        for f in [OUTPUT, FAILURE] {
            assert_eq!(
                dest.publish(f, &Value::Null, &life),
                Err("destinationChanged")
            );
            assert!(!dir.join(f).exists());
        }
    }
    #[test]
    fn timeout_or_cancel_fences_native_worker() {
        let life = Arc::<Lifecycle>::default();
        let (release, wait) = mpsc::channel();
        assert_eq!(
            supervise(&life, Duration::ZERO, move |_| {
                let _ = wait.recv_timeout(Duration::from_secs(3));
                Ok(42)
            }),
            Err("timeout")
        );
        assert!(life.acquire().is_none());
        release.send(()).unwrap();
        let life = Arc::<Lifecycle>::default();
        assert_eq!(
            supervise(&life, Duration::from_secs(1), |l| {
                l.cancel.store(true, SeqCst);
                Ok(42)
            }),
            Err("cancelled")
        );
        assert_eq!(
            supervise(&life, Duration::from_secs(1), |_| -> Result<()> {
                panic!()
            }),
            Err("cancelled")
        );
    }
}
