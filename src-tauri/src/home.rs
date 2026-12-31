// Fixed destinations only. Never infer ownership from a user-selected path.
use crate::models::Installer;
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};
use tauri::Manager;
use tempfile::NamedTempFile;

type Result<T> = std::result::Result<T, String>;
const UNSAFE: &str = "Check folder permissions and remove links or conflicting files.";
const SAVE: &str = "Cannot save models. Check home folder access and free space.";

fn linked(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

// Check each existing ancestor before accessing or creating its child.
pub fn directory(path: &Path, create: bool) -> Result<bool> {
    if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(UNSAFE.into());
    }
    for dir in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        #[cfg(windows)]
        if !dir.is_absolute() {
            continue;
        }
        // macOS exposes its system temporary directory through this fixed alias.
        #[cfg(target_os = "macos")]
        if dir == Path::new("/var")
            && dir.read_link().ok().as_deref() == Some(Path::new("private/var"))
        {
            continue;
        }
        match dir.symlink_metadata() {
            Ok(m) if m.is_dir() && !linked(&m) => continue,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    return Ok(false);
                }
                let mut builder = fs::DirBuilder::new();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::DirBuilderExt;
                    builder.mode(0o700);
                }
                match builder.create(dir) {
                    Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => {
                        return Err(SAVE.into())
                    }
                    _ => (),
                }
                if !dir
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_dir() && !linked(&m))
                {
                    return Err(UNSAFE.into());
                }
            }
            _ => return Err(UNSAFE.into()),
        }
    }
    Ok(true)
}
pub fn regular(path: &Path) -> Result<Option<u64>> {
    match path.symlink_metadata() {
        Ok(m) if m.is_file() && !linked(&m) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if m.nlink() != 1 {
                    return Err(UNSAFE.into());
                }
            }
            Ok(Some(m.len()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        _ => Err(UNSAFE.into()),
    }
}
pub fn base(home: &Path) -> Result<PathBuf> {
    if !directory(home, false)? || home.parent().is_none() || home.to_str().is_none() {
        return Err("Home unavailable. Choose a recording folder.".into());
    }
    Ok(home.join("MicroTrainer"))
}
pub fn models(app: &tauri::AppHandle) -> Result<PathBuf> {
    let root = base(&app.path().home_dir().map_err(|_| SAVE)?)?.join("models");
    directory(&root, true)?;
    Ok(root)
}
pub struct Pack {
    pub root: PathBuf,
    pub legacy: PathBuf,
    flag: PathBuf,
}
impl Pack {
    pub fn new(app: &tauri::AppHandle, name: &str, old: &str) -> Result<Self> {
        let models = models(app)?;
        let local = app.path().app_local_data_dir().map_err(|_| SAVE)?;
        Self::at(&models, &local, name, old)
    }
    pub fn at(models: &Path, local: &Path, name: &str, old: &str) -> Result<Self> {
        let root = models.join(name);
        directory(&root, true)?;
        Ok(Self {
            root,
            legacy: local.join(old),
            flag: local.join(format!("{name}-home-v1")),
        })
    }
    pub fn pending(&self) -> Result<bool> {
        if !directory(self.flag.parent().unwrap(), false)? {
            return Ok(true);
        }
        match regular(&self.flag)? {
            None => Ok(true),
            Some(4) if fs::read(&self.flag).ok().as_deref() == Some(b"done") => Ok(false),
            _ => Err(UNSAFE.into()),
        }
    }
    pub fn complete(&self) -> Result<()> {
        if self.pending()? {
            let local = self.flag.parent().unwrap();
            directory(local, true)?;
            let mut file = NamedTempFile::new_in(local).map_err(|_| SAVE)?;
            file.write_all(b"done").map_err(|_| SAVE)?;
            file.as_file().sync_all().map_err(|_| SAVE)?;
            file.persist_noclobber(&self.flag).map_err(|_| SAVE)?;
        }
        Ok(())
    }
}
pub fn copy(from: &Path, to: &Path, size: u64, state: &Installer) -> Result<()> {
    if regular(from)? != Some(size) {
        return Err("Legacy model damaged. Download again.".into());
    }
    let mut input = fs::File::open(from).map_err(|_| UNSAFE)?.take(size);
    let mut out = fs::File::create_new(to).map_err(|_| SAVE)?;
    let mut buffer = vec![0; 128 * 1024];
    while input.limit() > 0 {
        state.check()?;
        let n = input.read(&mut buffer).map_err(|_| UNSAFE)?;
        if n == 0 {
            return Err(UNSAFE.into());
        }
        out.write_all(&buffer[..n]).map_err(|_| SAVE)?;
    }
    out.sync_all().map_err(|_| SAVE.into())
}
pub fn publish(file: NamedTempFile, root: &Path, migration: bool) -> Result<()> {
    directory(root, false)?.then_some(()).ok_or(UNSAFE)?;
    let pointer = root.join("active");
    if migration {
        file.persist_noclobber(pointer)
    } else {
        regular(&pointer)?;
        file.persist(pointer)
    }
    .map(|_| ())
    .map_err(|_| SAVE.into())
}
pub fn records(root: &Path, start: bool) -> Result<()> {
    let error = "Choose a writable recording folder in Question input.";
    if !root.is_absolute() || root.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(error.into());
    }
    if root.ends_with("MicroTrainer/records") || root.ends_with("MicroTrainer-recordings") {
        let home = if root.ends_with("MicroTrainer/records") {
            root.ancestors().nth(2)
        } else {
            root.parent()
        };
        base(home.ok_or(error)?)?;
        directory(root, start).map_err(|_| error)?;
    } else if start {
        fs::create_dir_all(root).map_err(|_| error)?;
    }
    if start {
        NamedTempFile::new_in(root).map_err(|_| error)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unavailable_conflict_and_independent_preferences() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        assert!(base(Path::new("")).is_err());
        assert!(base(&home.join("missing")).is_err());
        assert!(base(&home.join("../test")).is_err());
        let root = base(home).unwrap();
        assert_eq!(root.join("records"), home.join("MicroTrainer/records"));
        fs::write(&root, "keep").unwrap();
        assert!(directory(&root.join("records"), true).is_err());
        assert_eq!(fs::read(&root).unwrap(), b"keep");
        let models = home.join("models");
        let local = home.join("local");
        let speech = Pack::at(&models, &local, "speech", "speech").unwrap();
        let search = Pack::at(&models, &local, "e5", "suggestions").unwrap();
        speech.complete().unwrap();
        assert!(!speech.pending().unwrap() && search.pending().unwrap());
        #[cfg(unix)]
        {
            fs::hard_link(&root, models.join("linked")).unwrap();
            assert!(regular(&models.join("linked")).is_err());
            std::os::unix::fs::symlink(&local, models.join("alias")).unwrap();
            assert!(directory(&models.join("alias/sub"), true).is_err());
            assert!(!local.join("sub").exists());
        }
    }

    #[test]
    fn recording_checks_do_not_create_or_follow_an_unsafe_default() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().join("MicroTrainer");
        let root = base.join("records");
        assert!(records(Path::new(""), true).is_err());
        records(&root, false).unwrap();
        assert!(!base.exists());
        records(&root, true).unwrap();
        assert_eq!(root.read_dir().unwrap().count(), 0);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for dir in [&root, &base] {
                assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o700)
            }
            let other = temp.path().join("other");
            fs::rename(&base, &other).unwrap();
            std::os::unix::fs::symlink(&other, &base).unwrap();
            assert!(records(&root, false).is_err());
            assert!(records(&root, true).is_err());
        }
        let custom = temp.path().join("custom");
        records(&custom, true).unwrap();
        assert!(custom.is_dir());
        let conflict = custom.join("file");
        fs::write(&conflict, "keep").unwrap();
        assert!(records(&conflict, true).is_err());
    }
}
