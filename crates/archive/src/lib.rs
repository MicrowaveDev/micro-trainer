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
const PART: u64 = 4_000_000_000;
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
            let offset = self.tracks[ch].stream_position()? - 44;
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
        self.log.sync_data()?;
        self.meta["samples"] = json!(self.positions);
        self.meta["status"] = json!(status);
        atomic(
            &self.dir.join(META),
            &serde_json::to_vec_pretty(&self.meta)?,
        )
    }
    pub fn finish(mut self, reason: Option<String>) -> io::Result<String> {
        self.checkpoint("Finalizing")?;
        finalize(&self.dir, &mut self.meta, reason)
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
fn finalize(dir: &Path, meta: &mut Value, mut reason: Option<String>) -> io::Result<String> {
    regular(&dir.join(LOG))?;
    let log = fs::read(dir.join(LOG))?;
    let mut turns = HashMap::<String, Value>::new();
    for line in log.split_inclusive(|c| *c == b'\n') {
        if !line.ends_with(b"\n") {
            break;
        }
        let t: Value = serde_json::from_slice(line)?;
        let id = t["turnId"]
            .as_str()
            .ok_or(io::ErrorKind::InvalidData)?
            .to_owned();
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
    let mut files = vec![];
    for ch in 0..2 {
        let mut parts = vec![];
        for i in 0.. {
            let p = part(dir, ch, i);
            if i > 0 && !p.try_exists()? {
                break;
            }
            regular(&p)?;
            let mut f = File::options().read(true).write(true).open(&p)?;
            let mut b = [0; 44];
            f.read_exact(&mut b)?;
            if b[..4] != header(0)[..4]
                || b[8..40] != header(0)[8..40]
                || f.metadata()?.len() > 44 + PART + 1
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
            parts.push(json!(p.file_name().unwrap().to_string_lossy()));
            files.push((ch, f, p));
        }
        meta["parts"][ch] = json!(parts);
    }
    let mut counts = [0u64; 2];
    for (ch, mut f, p) in files {
        let n = seal(&mut f)?;
        let r = hound::WavReader::open(p).map_err(io::Error::other)?;
        if r.duration() as u64 != n || r.spec().sample_rate != 16000 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        counts[ch] += n;
    }
    if counts == [0, 0] {
        return Err(io::Error::other("No audio captured"));
    }
    if counts.contains(&0)
        || counts[0].abs_diff(counts[1]) > 1600
        || meta["gaps"].as_array().is_some_and(|g| !g.is_empty())
    {
        reason.get_or_insert("Missing audio or track length mismatch".into());
    }
    atomic(&dir.join("interview.md"), md.as_bytes())?;
    let status = if reason.is_some() { "Partial" } else { "Saved" };
    meta["samples"] = json!(counts);
    meta["status"] = json!(status);
    meta["reason"] = json!(reason);
    atomic(&dir.join(META), &serde_json::to_vec_pretty(meta)?)?;
    Ok(status.into())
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
        let lock = File::options()
            .read(true)
            .write(true)
            .open(dir.join(".owner"))?;
        if lock.try_lock_exclusive().is_err() {
            continue;
        }
        let Ok(mut meta) = serde_json::from_slice::<Value>(&fs::read(dir.join(META))?) else {
            continue;
        };
        if meta["version"] != 1
            || !matches!(
                meta["status"].as_str(),
                Some("Recording" | "Finalizing" | "Preparing")
            )
            || meta["parts"].as_array().map(Vec::len) != Some(2)
        {
            continue;
        }
        let status = finalize(&dir, &mut meta, Some("Interrupted session".into()))
            .unwrap_or_else(|e| format!("Recovery failed: {e}"));
        result.push((dir, status));
    }
    Ok(result)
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
}
