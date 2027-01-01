//! A picker grant is an exact directory identity. All child lookups use a
//! pinned directory descriptor and a single validated component.
use crate::{
    preparation::{dated, parse, FORMAT},
    Card,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

pub const UNAVAILABLE: &str = "Interview unavailable. Check the folder and reload.";
const LIMIT: &str = "Interview folder too large. Choose a smaller folder.";
const STORAGE: &str = "Could not update the saved folder. Check app storage.";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    #[serde(default)]
    pub indexing: Option<String>,
    #[serde(default)]
    json_index: bool,
    root: PathBuf,
    identity: (u64, u64),
    pub selected: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
}

#[cfg(unix)]
pub(crate) mod scoped {
    use super::*;
    use rustix::fs::{openat, Dir, Mode, OFlags};
    use std::os::unix::fs::MetadataExt;
    pub struct Directory(pub fs::File);
    impl Directory {
        pub fn open(path: &Path) -> Result<Self> {
            if !path.is_absolute() {
                return Err(UNAVAILABLE);
            }
            let mut fd = fs::File::open("/").map_err(|_| UNAVAILABLE)?;
            for component in path.components().skip(1) {
                let std::path::Component::Normal(name) = component else {
                    return Err(UNAVAILABLE);
                };
                fd = openat(
                    fd,
                    name,
                    OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .map_err(|_| UNAVAILABLE)?
                .into();
            }
            Ok(Self(fd))
        }
        pub fn identity(&self) -> Result<(u64, u64)> {
            let m = self.0.metadata().map_err(|_| UNAVAILABLE)?;
            Ok((m.dev(), m.ino()))
        }
        pub fn list(&self, json_index: bool) -> Result<Vec<String>> {
            let mut keys = std::collections::BTreeSet::new();
            let mut files = std::collections::BTreeSet::new();
            for (i, item) in Dir::read_from(&self.0)
                .map_err(|_| UNAVAILABLE)?
                .enumerate()
            {
                if i >= 4098 {
                    return Err(LIMIT);
                }
                let item = item.map_err(|_| UNAVAILABLE)?;
                let Ok(name) = item.file_name().to_str() else {
                    continue;
                };
                // Reserve even malformed or linked JSON. Never fall through
                // to Markdown when a replacement fails validation.
                if let Some(stem) = name.strip_suffix(".json").filter(|s| dated(s)) {
                    if json_index {
                        keys.insert(stem.to_owned());
                    }
                    continue;
                }
                if ![".md", ".memora.json"]
                    .iter()
                    .any(|ext| name.strip_suffix(ext).is_some_and(dated))
                {
                    continue;
                }
                let Ok(s) =
                    rustix::fs::statat(&self.0, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW)
                else {
                    continue;
                };
                if rustix::fs::FileType::from_raw_mode(s.st_mode)
                    == rustix::fs::FileType::RegularFile
                    && s.st_nlink == 1
                {
                    files.insert(name.to_owned());
                }
            }
            keys.extend(
                files
                    .iter()
                    .rev()
                    .filter_map(|s| s.strip_suffix(".md"))
                    .filter(|s| files.contains(&format!("{s}.memora.json")))
                    .map(str::to_owned),
            );
            if keys.len() > 256 {
                return Err(LIMIT);
            }
            Ok(keys.into_iter().rev().collect())
        }
        pub fn read(&self, name: &str) -> Result<Option<String>> {
            self.read_budget(name, &mut (1024 * 1024))
        }
        fn read_budget(&self, name: &str, budget: &mut u64) -> Result<Option<String>> {
            let fd = match openat(
                &self.0,
                name,
                OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
                Mode::empty(),
            ) {
                Err(rustix::io::Errno::NOENT) => return Ok(None),
                other => other.map_err(|_| UNAVAILABLE)?,
            };
            let file = fs::File::from(fd);
            let meta = file.metadata().map_err(|_| UNAVAILABLE)?;
            if !meta.is_file() || meta.nlink() != 1 {
                return Err(UNAVAILABLE);
            }
            let size = meta.len();
            if size > 1024 * 1024 {
                return Err(FORMAT);
            }
            if size > *budget {
                return Err(LIMIT);
            }
            *budget -= size;
            bounded(file, size).map(Some)
        }
        pub fn json(&self, stem: &str, budget: &mut u64) -> Result<Option<String>> {
            self.read_budget(&format!("{stem}.json"), budget)
        }
        pub fn entry(
            &self,
            stem: &str,
            grant: &str,
            budget: &mut u64,
            json_index: bool,
        ) -> Result<(Entry, Source)> {
            use sha2::{Digest, Sha256};
            if json_index {
                if let Some(raw) = self.json(stem, budget)? {
                    let (tags, cards) = crate::preparation::parse_json(stem, &raw)?;
                    let token = format!(
                        "{:x}",
                        Sha256::digest(
                            serde_json::to_vec(&(grant, stem, raw)).map_err(|_| FORMAT)?
                        )
                    );
                    return Ok((
                        Entry {
                            key: stem.into(),
                            tags,
                            token,
                        },
                        Source::Json(cards),
                    ));
                }
            }
            let meta = self
                .read_budget(&format!("{stem}.memora.json"), budget)?
                .ok_or(UNAVAILABLE)?;
            let extra = self.read_budget(&format!("{stem}.trainer.json"), budget)?;
            let tags = crate::preparation::catalog_tags(stem, &meta, extra.as_deref())?;
            let token = format!(
                "{:x}",
                Sha256::digest(
                    serde_json::to_vec(&(grant, stem, &meta, &extra)).map_err(|_| FORMAT)?
                )
            );
            Ok((
                Entry {
                    key: stem.into(),
                    tags,
                    token,
                },
                Source::Markdown(meta, extra),
            ))
        }
    }
}

#[cfg(unix)]
pub(crate) enum Source {
    Json(Vec<Card>),
    Markdown(String, Option<String>),
}

fn bounded(file: fs::File, limit: u64) -> Result<String> {
    let mut text = String::new();
    file.take(limit + 1)
        .read_to_string(&mut text)
        .map_err(|_| FORMAT)?;
    if text.len() as u64 > limit {
        return Err(FORMAT);
    }
    Ok(text)
}

#[derive(Serialize)]
pub struct Entry {
    pub key: String,
    pub tags: Vec<String>,
    pub token: String,
}
#[derive(Default, Serialize)]
pub struct Catalog {
    pub entries: Vec<Entry>,
    pub skipped: usize,
    pub limited: bool,
}
impl Grant {
    #[cfg(unix)]
    pub fn catalog(&self) -> Result<Catalog> {
        let grant = self.indexing.as_deref().ok_or(UNAVAILABLE)?;
        let dir = self.open()?;
        let keys = dir.list(self.json_index)?;
        let mut budget = 16 * 1024 * 1024;
        let mut remaining = 1024 * 1024;
        let mut rows = 4096;
        let mut catalog = Catalog::default();
        for key in keys {
            match dir.entry(&key, grant, &mut budget, self.json_index) {
                Ok((entry, _)) => {
                    let size = serde_json::to_vec(&entry).map_err(|_| FORMAT)?.len() + 1;
                    if size > remaining || entry.tags.len() > rows {
                        catalog.limited = true;
                        break;
                    }
                    remaining -= size;
                    rows -= entry.tags.len();
                    catalog.entries.push(entry);
                }
                Err(LIMIT) => {
                    catalog.limited = true;
                    break;
                }
                Err(_) => catalog.skipped += 1,
            }
        }
        Ok(catalog)
    }
    #[cfg(not(unix))]
    pub fn catalog(&self) -> Result<Catalog> {
        Err(UNAVAILABLE)
    }

    #[cfg(unix)]
    pub fn select(&self, token: &str, tag: &str) -> Result<Vec<Card>> {
        let grant = self.indexing.as_deref().ok_or(UNAVAILABLE)?;
        let stem = self
            .selected
            .as_deref()
            .filter(|s| dated(s))
            .ok_or(UNAVAILABLE)?;
        let dir = self.open()?;
        let (entry, source) = dir.entry(stem, grant, &mut (2 * 1024 * 1024), self.json_index)?;
        if token != entry.token || (!tag.is_empty() && !entry.tags.iter().any(|t| t == tag)) {
            return Err("Interview changed. Reload in Settings or choose another preparation.");
        }
        match source {
            Source::Json(cards) => Ok(cards),
            Source::Markdown(meta, extra) => {
                let md = dir.read(&format!("{stem}.md"))?.ok_or(UNAVAILABLE)?;
                parse(stem, &md, &meta, extra.as_deref())
            }
        }
    }
    #[cfg(not(unix))]
    pub fn select(&self, _: &str, _: &str) -> Result<Vec<Card>> {
        Err(UNAVAILABLE)
    }

    #[cfg(unix)]
    pub fn new(path: PathBuf) -> Result<Self> {
        if path
            .symlink_metadata()
            .map_err(|_| UNAVAILABLE)?
            .is_symlink()
        {
            return Err(UNAVAILABLE);
        }
        // Native dialogs may use /tmp or /var aliases on macOS.
        let root = path.canonicalize().map_err(|_| UNAVAILABLE)?;
        Self::pinned(root)
    }
    #[cfg(unix)]
    pub(crate) fn pinned(root: PathBuf) -> Result<Self> {
        let identity = scoped::Directory::open(&root)?.identity()?;
        Ok(Self {
            indexing: Some(uuid::Uuid::new_v4().to_string()),
            root,
            json_index: true,
            identity,
            selected: None,
            topic: None,
        })
    }
    #[cfg(unix)]
    pub(crate) fn open(&self) -> Result<scoped::Directory> {
        let dir = scoped::Directory::open(&self.root)?;
        if dir.identity()? != self.identity {
            return Err(UNAVAILABLE);
        }
        Ok(dir)
    }
    #[cfg(unix)]
    pub fn list(&self) -> Result<Vec<String>> {
        self.open()?.list(self.json_index)
    }
    #[cfg(unix)]
    pub fn cards(&self) -> Result<Vec<Card>> {
        let stem = self
            .selected
            .as_deref()
            .filter(|s| dated(s))
            .ok_or(UNAVAILABLE)?;
        let dir = self.open()?;
        if self.json_index {
            if let Some(raw) = dir.json(stem, &mut (1024 * 1024))? {
                return crate::preparation::parse_json(stem, &raw).map(|p| p.1);
            }
        }
        let read = |suffix: &str| dir.read(&format!("{stem}.{suffix}"));
        let meta = read("memora.json")?.ok_or(UNAVAILABLE)?;
        let extra = read("trainer.json")?;
        let md = read("md")?.ok_or(UNAVAILABLE)?;
        parse(stem, &md, &meta, extra.as_deref())
    }
    #[cfg(not(unix))]
    pub fn new(_: PathBuf) -> Result<Self> {
        Err(UNAVAILABLE)
    }
    #[cfg(not(unix))]
    pub fn list(&self) -> Result<Vec<String>> {
        Err(UNAVAILABLE)
    }
    #[cfg(not(unix))]
    pub fn cards(&self) -> Result<Vec<Card>> {
        Err(UNAVAILABLE)
    }

    #[cfg(unix)]
    pub fn standard(home: &Path) -> Result<Self> {
        let base = crate::home::base(home).map_err(|_| UNAVAILABLE)?;
        // Unlike a custom chooser, never resolve links before pinning this path.
        Self::pinned(base.join("interviews"))
    }
    #[cfg(not(unix))]
    pub fn standard(_: &Path) -> Result<Self> {
        Err(UNAVAILABLE)
    }

    pub fn overlaps(&self, path: &Path) -> bool {
        // The archive may not exist yet. Resolve aliases above its missing
        // suffix and reject ambiguous paths instead of relying on string prefixes.
        if !path.is_absolute()
            || path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return true;
        }
        for ancestor in path.ancestors() {
            match ancestor.symlink_metadata() {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return true,
                Ok(_) => {
                    let Ok(base) = ancestor.canonicalize() else {
                        return true;
                    };
                    let resolved = base.join(path.strip_prefix(ancestor).unwrap());
                    return resolved.starts_with(&self.root) || self.root.starts_with(&resolved);
                }
            }
        }
        true
    }
    pub fn label(&self) -> &str {
        self.root
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Folder")
    }
    pub fn restore(store: &Path) -> Result<Option<Self>> {
        let Some(grant): Option<Self> = Self::read_state(store)? else {
            return Ok(None);
        };
        if !grant.root.is_absolute() || grant.selected.as_ref().is_some_and(|s| !dated(s)) {
            return Err(STORAGE);
        }
        Ok(Some(grant))
    }
    pub fn save(&self, store: &Path) -> Result<()> {
        Self::write_state(store, self)
    }
    pub(crate) fn read_state<T: serde::de::DeserializeOwned>(store: &Path) -> Result<Option<T>> {
        match store.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Ok(m) if m.is_file() => {}
            _ => return Err(STORAGE),
        }
        #[cfg(not(unix))]
        let file = fs::File::open(store).map_err(|_| STORAGE)?;
        #[cfg(unix)]
        let file = {
            use rustix::fs::{open, Mode, OFlags};
            use std::os::unix::fs::MetadataExt;
            let file = fs::File::from(
                open(
                    store,
                    OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
                    Mode::empty(),
                )
                .map_err(|_| STORAGE)?,
            );
            let meta = file.metadata().map_err(|_| STORAGE)?;
            if !meta.is_file() || meta.nlink() != 1 {
                return Err(STORAGE);
            }
            file
        };
        let grant: T = serde_json::from_str(&bounded(file, 16384)?).map_err(|_| STORAGE)?;
        Ok(Some(grant))
    }
    pub(crate) fn write_state(store: &Path, value: &impl Serialize) -> Result<()> {
        let dir = store.parent().ok_or(STORAGE)?;
        fs::create_dir_all(dir).map_err(|_| STORAGE)?;
        let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|_| STORAGE)?;
        let bytes = serde_json::to_vec(value).map_err(|_| STORAGE)?;
        if bytes.len() > 16384 {
            return Err(STORAGE);
        }
        file.write_all(&bytes).map_err(|_| STORAGE)?;
        file.persist(store).map_err(|_| STORAGE)?;
        Ok(())
    }
    pub fn forget(store: &Path) -> Result<()> {
        match fs::remove_file(store) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other.map_err(|_| STORAGE),
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    const STEM: &str = "2026-01-02-practice";
    #[test]
    fn json_precedence_refresh_and_scope() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path();
        let file = data.join(format!("{STEM}.json"));
        let raw = include_str!("../../contracts/interviews/2024-02-29-demo.json")
            .replace("2024-02-29-demo", STEM);
        fs::write(&file, &raw).unwrap();
        let mut grant = Grant::new(data.into()).unwrap();
        grant.selected = Some(STEM.into());
        grant.json_index = false;
        assert!(grant.list().unwrap().is_empty());
        assert!(grant.cards().is_err());
        grant.json_index = true;
        fs::write(data.join(format!("{STEM}.md")), "### 1. Why?\nOld").unwrap();
        fs::write(
            data.join(format!("{STEM}.memora.json")),
            r#"{"role":"test","topics":{"Why?":[]}}"#,
        )
        .unwrap();
        assert_eq!(grant.list().unwrap(), [STEM]);
        let token = grant.catalog().unwrap().entries.pop().unwrap().token;
        assert_eq!(
            grant.select(&token, "queues").unwrap()[0].answer,
            "Absorb bursts."
        );
        fs::write(&file, raw.replace("Absorb bursts.", "Changed")).unwrap();
        assert!(grant.select(&token, "queues").is_err());
        assert_eq!(grant.cards().unwrap()[0].answer, "Changed");
        for bad in ["{".to_owned(), " ".repeat(1024 * 1024 + 1)] {
            fs::write(&file, bad).unwrap();
            assert!(grant.cards().is_err());
            assert_eq!(grant.catalog().unwrap().skipped, 1);
        }
        let other = data.join("other");
        fs::rename(&file, &other).unwrap();
        fs::write(&other, raw).unwrap();
        symlink(&other, &file).unwrap();
        assert!(grant.cards().is_err());
        fs::remove_file(&file).unwrap();
        fs::hard_link(&other, &file).unwrap();
        assert!(grant.cards().is_err());
    }
    #[test]
    fn recording_aliases_and_unsafe_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("prep");
        fs::create_dir(&data).unwrap();
        let grant = Grant::new(data.clone()).unwrap();
        let alias = dir.path().join("alias");
        symlink(&data, &alias).unwrap();
        assert!(grant.overlaps(&alias.join("missing/new")));
        assert!(grant.overlaps(&dir.path().join("other/../prep")));
        assert!(!grant.overlaps(&dir.path().join("other/new")));
        let file = dir.path().join("prefs");
        grant.save(&file).unwrap();
        let link = dir.path().join("link");
        symlink(&file, &link).unwrap();
        assert!(Grant::restore(&link).is_err());
        assert!(Grant::restore(&data).is_err());
        let fifo = dir.path().join("fifo");
        rustix::fs::mkfifoat(rustix::fs::CWD, &fifo, rustix::fs::Mode::RUSR).unwrap();
        assert!(Grant::restore(&fifo).is_err());
    }
    #[test]
    fn catalog_limits_work_and_response_independently() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path();
        let grant = Grant::new(data.into()).unwrap();
        for (pairs, width, count) in [(10, 4, 510), (10, 480, 500), (18, 1, 1)] {
            let tags: Vec<_> = (0..count).map(|i| format!("{i:0width$}")).collect();
            let mut meta =
                serde_json::json!({"role":"test","topics":{"Question":tags}}).to_string();
            if pairs == 18 {
                meta.push_str(&" ".repeat(1000000));
            }
            for i in 0..pairs {
                let key = format!("2026-01-02-catalog{i:02}");
                fs::write(data.join(format!("{key}.memora.json")), &meta).unwrap();
                fs::write(data.join(format!("{key}.md")), "").unwrap();
            }
            let catalog = grant.catalog().unwrap();
            assert!(catalog.limited);
            assert_eq!(catalog.skipped, 0);
            assert_eq!(
                catalog.entries.len(),
                match width {
                    4 => 8,
                    480 => 4,
                    _ => 16,
                }
            );
            assert!(serde_json::to_vec(&catalog).unwrap().len() <= 1024 * 1024);
        }
    }

    #[test]
    fn confinement_and_opt_in() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let store = dir.path().join("prefs");
        fs::create_dir(&data).unwrap();
        let md = data.join(format!("{STEM}.md"));
        let meta = data.join(format!("{STEM}.memora.json"));
        fs::write(&md, "### 1. Why?\nPrivate answer").unwrap();
        fs::write(data.join("2026-01-03-notes.md"), "").unwrap();
        fs::write(data.join("unrelated.md"), "").unwrap();
        let mut grant = Grant::new(data.clone()).unwrap();
        assert!(grant.list().unwrap().is_empty());
        fs::write(&meta, r#"{"role":"test","topics":{"Why?":[]}}"#).unwrap();
        assert_eq!(grant.list().unwrap(), [STEM]);
        grant.selected = Some("../secret".into());
        assert!(grant.cards().is_err());
        grant.selected = Some(STEM.into());
        assert!(!store.exists());
        grant.save(&store).unwrap();
        assert!(!fs::read_to_string(&store).unwrap().contains("Private"));
        assert_eq!(
            Grant::restore(&store)
                .unwrap()
                .unwrap()
                .cards()
                .unwrap()
                .len(),
            1
        );
        Grant::forget(&store).unwrap();
        assert!(Grant::restore(&store).unwrap().is_none());
        assert!(grant.cards().is_ok());
        fs::write(&md, vec![b'a'; 1024 * 1024 + 1]).unwrap();
        assert!(grant.cards().is_err());
        fs::remove_file(&md).unwrap();
        symlink(&meta, &md).unwrap();
        assert!(grant.list().unwrap().is_empty());
        assert!(grant.cards().is_err());
        fs::remove_file(&md).unwrap();
        fs::hard_link(&meta, &md).unwrap();
        assert!(grant.cards().is_err());
        fs::rename(&data, dir.path().join("moved")).unwrap();
        fs::create_dir(&data).unwrap();
        assert!(grant.list().is_err());
    }

    #[test]
    #[ignore = "explicit offline comparison only"]
    fn compare_snapshot() {
        let source =
            PathBuf::from(std::env::var_os("MT_INTERVIEW_MD").expect("Set MT_INTERVIEW_MD"));
        let expected = std::env::var_os("MT_INTERVIEW_JSON").expect("Set MT_INTERVIEW_JSON");
        let isolated = tempfile::tempdir().unwrap();
        let mut grant = Grant::new(source.parent().unwrap().into()).expect("Cannot open folder");
        grant.selected = Some(
            source
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .strip_suffix(".md")
                .expect("Expected Markdown")
                .to_owned(),
        );
        let store = isolated.path().join("prefs");
        grant.save(&store).unwrap();
        let actual = Grant::restore(&store)
            .unwrap()
            .unwrap()
            .cards()
            .expect("Invalid preparation");
        let snapshot: Vec<Card> =
            serde_json::from_reader(fs::File::open(expected).expect("Cannot open snapshot"))
                .ok()
                .expect("Invalid snapshot");
        assert!(actual == snapshot, "Snapshot mismatch");
    }
}
