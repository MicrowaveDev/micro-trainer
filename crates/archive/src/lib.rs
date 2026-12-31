use chrono::Local;
use fs2::FileExt;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;
const NAMES: [&str; 2] = ["call", "mic"];
#[cfg(not(test))]
const PART: u64 = 4_000_000_000;
#[cfg(test)]
const PART: u64 = 32_000;
const META: &str = "session.json";
const LOG: &str = "transcript.jsonl";
fn atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
fn header(n: u32) -> [u8; 44] {
    let mut b = *b"RIFF....WAVEfmt ....................data....";
    let mut w = &mut b[4..8];
    w.write_all(&(36 + n).to_le_bytes()).unwrap();
    b[16..40].copy_from_slice(b"\x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data");
    b[40..].copy_from_slice(&n.to_le_bytes());
    b
}
fn part(dir: &Path, ch: usize, i: usize) -> PathBuf {
    dir.join(if i == 0 {
        format!("{}.wav", NAMES[ch])
    } else {
        format!("{}-{i}.wav", NAMES[ch])
    })
}
fn create(path: PathBuf) -> io::Result<File> {
    let mut f = File::create_new(path)?;
    f.write_all(&header(0))?;
    Ok(f)
}
fn seal(f: &mut File) -> io::Result<u64> {
    let size = f
        .metadata()?
        .len()
        .checked_sub(44)
        .filter(|n| *n <= PART + 1)
        .ok_or(io::ErrorKind::InvalidData)?
        & !1;
    f.rewind()?;
    f.write_all(&header(size as u32))?;
    f.set_len(44 + size)?;
    f.sync_all()?;
    Ok(size / 2)
}
pub struct Archive {
    pub dir: PathBuf,
    pub meta: Value,
    _lock: File,
    tracks: [File; 2],
    positions: [u64; 2],
    log: File,
}
impl Archive {
    pub fn start(root: &Path, id: &str, tag: &str, mode: &str) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        if fs2::available_space(root)? < 16 * 1024 * 1024 {
            return Err(io::Error::other("Less than 16 MiB free"));
        }
        let now = Local::now();
        let dir = root.join(format!(
            "{}_{}",
            now.format("%Y-%m-%d_%H-%M-%S"),
            Uuid::new_v4().simple()
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&dir)?;
        let lock = File::create_new(dir.join(".owner"))?;
        lock.try_lock_exclusive()?;
        let meta = json!({"version":1,"sessionId":id,"started":now.to_rfc3339(),"tag":tag,"mode":mode,"status":"Preparing","gaps":[],"cards":[],"parts":[["call.wav"],["mic.wav"]],"samples":[0,0]});
        atomic(&dir.join(META), &serde_json::to_vec_pretty(&meta)?)?;
        let tracks = [create(part(&dir, 0, 0))?, create(part(&dir, 1, 0))?];
        let log = File::create_new(dir.join(LOG))?;
        Ok(Self {
            dir,
            meta,
            _lock: lock,
            tracks,
            positions: [0; 2],
            log,
        })
    }
    pub fn audio(&mut self, ch: usize, samples: &[i16]) -> io::Result<()> {
        let bytes: Vec<_> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut rest = bytes.as_slice();
        while !rest.is_empty() {
            // seal() rewrites the header, even if opening the next part fails.
            // Always append from the last complete sample before retrying.
            let offset = self.tracks[ch]
                .seek(io::SeekFrom::End(0))?
                .checked_sub(44)
                .filter(|n| n % 2 == 0 && *n <= PART)
                .ok_or(io::ErrorKind::InvalidData)?;
            if offset == PART {
                seal(&mut self.tracks[ch])?;
                let parts = self.meta["parts"][ch].as_array_mut().unwrap();
                let path = part(&self.dir, ch, parts.len());
                self.tracks[ch] = create(path.clone())?;
                parts.push(json!(path.file_name().unwrap().to_string_lossy()));
                self.checkpoint("Recording")?;
                continue;
            }
            let n = rest.len().min((PART - offset) as usize);
            self.tracks[ch].write_all(&rest[..n])?;
            self.positions[ch] += n as u64 / 2;
            rest = &rest[n..];
        }
        Ok(())
    }
    pub fn turn(&mut self, v: &Value) -> io::Result<()> {
        writeln!(self.log, "{v}")
    }
    // A failed journal cannot safely accept another line after a short write.
    // Keep capturing audio and retain the first fault through later checkpoints.
    pub fn record_turn(&mut self, v: &Value) {
        if self.meta["recognition"]["journalWriteError"] != true && self.turn(v).is_err() {
            self.journal_error();
        }
    }
    fn journal_error(&mut self) {
        let r = &mut self.meta["recognition"];
        r["status"] = json!("Partial");
        r["journalWriteError"] = json!(true);
        if r["cause"].is_null() {
            r["cause"] = json!("journalDamage");
        }
    }
    pub fn recognition(&mut self, mut report: Value) {
        let previous = &self.meta["recognition"];
        if previous["journalWriteError"] == true {
            report["status"] = json!("Partial");
            report["journalWriteError"] = json!(true);
            report["cause"] = previous["cause"].clone();
        }
        self.meta["recognition"] = report;
    }
    pub fn shown(&mut self, key: &str, text: &str) {
        let item = json!({"id":key,"sha256":format!("{:x}",Sha256::digest(text.as_bytes()))});
        let list = self.meta["cards"].as_array_mut().unwrap();
        if !list.contains(&item) {
            list.push(item)
        }
    }
    pub fn checkpoint(&mut self, status: &str) -> io::Result<()> {
        for f in &self.tracks {
            f.sync_data()?
        }
        if self.log.sync_data().is_err() {
            self.journal_error();
        }
        self.meta["samples"] = json!(self.positions);
        self.meta["status"] = json!(status);
        atomic(
            &self.dir.join(META),
            &serde_json::to_vec_pretty(&self.meta)?,
        )
    }
    pub fn finish(self, reason: Option<String>) -> io::Result<String> {
        self.finish_report(reason)
            .map(|meta| meta["status"].as_str().unwrap().to_owned())
    }
    pub fn finish_report(mut self, reason: Option<String>) -> io::Result<Value> {
        self.checkpoint("Finalizing")?;
        finalize(&self.dir, &mut self.meta, reason)?;
        Ok(self.meta)
    }
}
fn regular(p: &Path) -> io::Result<()> {
    let md = p.symlink_metadata()?;
    if !md.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if md.nlink() != 1 {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
    Ok(())
}
fn recover_part(p: &Path) -> io::Result<u64> {
    regular(p)?;
    let mut f = File::options().read(true).write(true).open(p)?;
    let mut b = [0; 44];
    f.read_exact(&mut b)?;
    if b[..4] != header(0)[..4] || b[8..40] != header(0)[8..40] {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let n = seal(&mut f)?;
    let r = hound::WavReader::open(p).map_err(io::Error::other)?;
    if r.duration() as u64 != n || r.spec().sample_rate != 16000 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(n)
}
fn finalize(dir: &Path, meta: &mut Value, mut reason: Option<String>) -> io::Result<String> {
    let mut damage = Vec::<String>::new();
    let log = regular(&dir.join(LOG))
        .and_then(|_| fs::read(dir.join(LOG)))
        .unwrap_or_else(|e| {
            damage.push(format!("Transcript unavailable: {e}"));
            Vec::new()
        });
    let mut turns = HashMap::<String, Value>::new();
    for (i, line) in log.split_inclusive(|c| *c == b'\n').enumerate() {
        if !line.ends_with(b"\n") {
            damage.push("Incomplete final transcript line".into());
            break;
        }
        let Ok(t) = serde_json::from_slice::<Value>(line) else {
            damage.push(format!("Invalid transcript line {}", i + 1));
            continue;
        };
        let Some(id) = t["turnId"].as_str().map(str::to_owned) else {
            damage.push(format!("Missing turn ID on line {}", i + 1));
            continue;
        };
        if turns
            .get(&id)
            .is_none_or(|old| old["revision"].as_u64() < t["revision"].as_u64())
        {
            turns.insert(id, t);
        }
    }
    let mut rows: Vec<_> = turns.values().collect();
    rows.sort_by_key(|t| t["startMs"].as_u64());
    let mut md = String::from("# Interview\n\n");
    for t in rows {
        let speaker = if t["channel"] == "Call" {
            "Interviewer"
        } else {
            "You"
        };
        md += &format!(
            "**{speaker}** {}\n\n",
            t["text"].as_str().unwrap_or_default()
        );
    }
    if !damage.is_empty() && meta["recognition"].is_object() {
        let r = &mut meta["recognition"];
        r["status"] = json!("Partial");
        if r["cause"].is_null() {
            r["cause"] = json!("journalDamage");
        }
        r["journalDamage"] = json!({"linesOrFiles":damage.len(),"first":damage[0]});
        damage.clear();
    }
    let mut counts = [0u64; 2];
    for (ch, count) in counts.iter_mut().enumerate() {
        let expected = meta["parts"][ch].as_array().map_or(1, |v| v.len().max(1));
        let mut parts = vec![];
        for i in 0.. {
            let p = part(dir, ch, i);
            if i >= expected && !p.exists() {
                break;
            }
            let name = p.file_name().unwrap().to_string_lossy();
            match recover_part(&p) {
                Ok(n) => {
                    *count += n;
                    parts.push(json!(name));
                }
                Err(e) => damage.push(format!("{name}: {e}")),
            }
        }
        meta["parts"][ch] = json!(parts);
    }
    if !damage.is_empty() {
        reason.get_or_insert("Incomplete session files".into());
        meta["recoveryErrors"] = json!(damage);
    }
    if counts == [0, 0] {
        return Err(io::Error::other("No audio captured"));
    }
    if reason.is_none() && meta["samples"] != json!(counts) {
        reason = Some("Audio sample count mismatch".into());
    }
    if counts.contains(&0)
        || counts[0].abs_diff(counts[1]) > 1600
        || meta["gaps"].as_array().is_some_and(|g| !g.is_empty())
    {
        reason.get_or_insert("Missing audio or track length mismatch".into());
    }
    if let Err(e) = atomic(&dir.join("interview.md"), md.as_bytes()) {
        if !meta["recognition"].is_object() {
            return Err(e);
        }
        let r = &mut meta["recognition"];
        r["status"] = json!("Partial");
        r["markdownError"] = json!(true);
        if r["cause"].is_null() {
            r["cause"] = json!("journalDamage");
        }
    }
    let status = if reason.is_some() { "Partial" } else { "Saved" };
    meta["samples"] = json!(counts);
    meta["status"] = json!(status);
    meta["reason"] = json!(reason);
    if meta["recognition"]["status"] == "Running" {
        meta["recognition"]["status"] = json!("Partial");
        meta["recognition"]["cause"] = json!("interrupted");
    }
    atomic(&dir.join(META), &serde_json::to_vec_pretty(meta)?)?;
    Ok(status.into())
}
/// Open only a finished, single-part pair. Never seal or edit inputs on replay.
pub fn replay_tracks(dir: &Path, counts: [u64; 2]) -> io::Result<[File; 2]> {
    let invalid = || io::Error::from(io::ErrorKind::InvalidData);
    if !dir.symlink_metadata()?.is_dir() {
        return Err(invalid());
    }
    let track = |i: usize| -> io::Result<File> {
        let path = part(dir, i, 0);
        regular(&path)?;
        let mut f = File::open(path)?;
        let n = counts[i];
        if n == 0
            || n > PART / 2
            || f.metadata()?.len() != 44 + 2 * n
            || part(dir, i, 1).try_exists()?
        {
            return Err(invalid());
        }
        let mut b = [0; 44];
        f.read_exact(&mut b)?;
        if b != header((2 * n) as u32) {
            return Err(invalid());
        }
        Ok(f)
    };
    Ok([track(0)?, track(1)?])
}
pub fn recover(root: &Path) -> io::Result<Vec<(PathBuf, String)>> {
    let mut result = vec![];
    if !root.try_exists()? {
        return Ok(result);
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let dir = entry.path();
        if !entry.file_type()?.is_dir()
            || regular(&dir.join(".owner")).is_err()
            || regular(&dir.join(META)).is_err()
        {
            continue;
        }
        match recover_one(&dir) {
            Ok(None) => continue,
            Ok(Some(status)) => result.push((dir, status)),
            Err(e) => result.push((dir, format!("Recovery failed: {e}"))),
        }
    }
    Ok(result)
}
fn recover_one(dir: &Path) -> io::Result<Option<String>> {
    let lock = File::options()
        .read(true)
        .write(true)
        .open(dir.join(".owner"))?;
    if lock.try_lock_exclusive().is_err() {
        return Ok(None);
    }
    let mut meta: Value = serde_json::from_slice(&fs::read(dir.join(META))?)?;
    if meta["version"] != 1
        || !matches!(
            meta["status"].as_str(),
            Some("Recording" | "Finalizing" | "Preparing")
        )
        || meta["parts"].as_array().map(Vec::len) != Some(2)
    {
        return Ok(None);
    }
    finalize(dir, &mut meta, Some("Interrupted session".into())).map(Some)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn write(root: &Path) -> Archive {
        let mut a = Archive::start(root, "test", "secret-company", "fixture").unwrap();
        for ch in 0..2 {
            a.audio(ch, &[12; 16000]).unwrap();
        }
        for i in [2, 1] {
            a.turn(&json!({"turnId":"a","channel":"Call","startMs":5,"revision":i,"text":format!("version-{i}")})).unwrap()
        }
        a
    }
    #[test]
    fn crash() {
        if let Some(path) = std::env::var_os("MT_CRASH_TEST_DIR") {
            let mut a = write(Path::new(&path));
            a.checkpoint("Recording").unwrap();
            a.log.write_all(b"{").unwrap();
            a.tracks[0].write_all(&[1]).unwrap();
            std::process::exit(53)
        }
        let d = tempfile::tempdir().unwrap();
        let s = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::crash"])
            .env("MT_CRASH_TEST_DIR", d.path())
            .status()
            .unwrap();
        assert_eq!(s.code(), Some(53));
        let r = recover(d.path()).unwrap();
        assert_eq!(r[0].1, "Partial");
        let dir = &r[0].0;
        assert_eq!(
            hound::WavReader::open(dir.join("call.wav"))
                .unwrap()
                .duration(),
            16000
        );
        assert_eq!(
            fs::read_to_string(dir.join("interview.md")).unwrap(),
            "# Interview\n\n**Interviewer** version-2\n\n"
        );
        assert!(recover(d.path()).unwrap().is_empty())
    }
    #[test]
    fn failed_journal_does_not_stop_pcm_or_become_complete() {
        let d = tempfile::tempdir().unwrap();
        let mut a = Archive::start(d.path(), "test", "", "replay").unwrap();
        a.log = File::open(a.dir.join(LOG)).unwrap();
        a.record_turn(&json!({"turnId":"lost"}));
        a.checkpoint("Recording").unwrap();
        a.recognition(json!({"status":"Complete","cause":null}));
        for i in 0..2 {
            a.audio(i, &[1; 320]).unwrap();
        }
        let meta = a.finish_report(None).unwrap();
        assert_eq!(meta["status"], "Saved");
        assert_eq!(meta["samples"], json!([320, 320]));
        assert_eq!(meta["recognition"]["status"], "Partial");
        assert_eq!(meta["recognition"]["cause"], "journalDamage");
    }
    #[test]
    fn integrity_is_independent_of_live_recognition() {
        let d = tempfile::tempdir().unwrap();
        for damage in [false, true] {
            let mut a = write(d.path());
            a.meta["recognition"] = json!({"status":"Partial","cause":"queueFull"});
            a.log.write_all(b"truncated").unwrap();
            if damage {
                a.tracks[0].set_len(44 + 31000).unwrap();
            }
            let meta = a.finish_report(None).unwrap();
            assert_eq!(meta["status"], if damage { "Partial" } else { "Saved" });
            assert_eq!(meta["recognition"]["cause"], "queueFull");
            assert_eq!(meta["recognition"]["journalDamage"]["linesOrFiles"], 1);
        }
    }
    #[test]
    fn locks_and_failures() {
        let d = tempfile::tempdir().unwrap();
        let a = write(d.path());
        let b = write(d.path());
        assert_ne!(a.dir, b.dir);
        assert!(!a.dir.to_string_lossy().contains("secret-company"));
        assert!(recover(d.path()).unwrap().is_empty());
        assert_eq!(a.finish(None).unwrap(), "Saved");
        fs::create_dir(b.dir.join("interview.md")).unwrap();
        let path = b.dir.clone();
        assert!(b.finish(None).is_err());
        assert!(fs::read_to_string(path.join(META))
            .unwrap()
            .contains("Finalizing"));
        fs::remove_dir(path.join("interview.md")).unwrap();
        assert_eq!(recover(d.path()).unwrap().len(), 1)
    }

    #[test]
    fn retry_rotation_preserves_samples() {
        let d = tempfile::tempdir().unwrap();
        let mut a = write(d.path());
        let first = part(&a.dir, 0, 0);
        let next = part(&a.dir, 0, 1);
        fs::create_dir(&next).unwrap();
        let original = fs::read(&first).unwrap();
        assert!(a.audio(0, &[88]).is_err());
        fs::remove_dir(next).unwrap();
        a.audio(0, &[88]).unwrap();
        assert_eq!(&fs::read(first).unwrap()[44..], &original[44..]);
        assert_eq!(
            &fs::read(part(&a.dir, 0, 1)).unwrap()[44..],
            &88i16.to_le_bytes()
        );
    }
    #[test]
    fn recover_good_audio_and_turns_despite_damaged_siblings() {
        let d = tempfile::tempdir().unwrap();
        let broken = write(d.path()).dir;
        fs::write(broken.join(META), b"{").unwrap();
        let dir = write(d.path()).dir;
        fs::write(dir.join("mic.wav"), b"RI").unwrap();
        File::options()
            .append(true)
            .open(dir.join(LOG))
            .unwrap()
            .write_all(b"bad\n")
            .unwrap();
        let results = recover(d.path()).unwrap();
        assert!(results
            .iter()
            .any(|(p, s)| p == &broken && s.starts_with("Recovery failed")));
        assert!(
            results.contains(&(dir.clone(), "Partial".into())),
            "{results:?}"
        );
        assert_eq!(
            hound::WavReader::open(dir.join("call.wav"))
                .unwrap()
                .duration(),
            16000
        );
        assert_eq!(fs::read(dir.join("mic.wav")).unwrap(), b"RI");
        assert!(fs::read_to_string(dir.join("interview.md"))
            .unwrap()
            .contains("version-2"));
        let meta: Value = serde_json::from_slice(&fs::read(dir.join(META)).unwrap()).unwrap();
        assert_eq!(meta["recoveryErrors"].as_array().unwrap().len(), 2);
    }
}
