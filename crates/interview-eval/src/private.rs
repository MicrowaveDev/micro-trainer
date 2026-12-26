use super::{check, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Component, Path},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn outside_git(path: &Path) -> Result<()> {
    for parent in path.ancestors() {
        match parent.join(".git").symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            _ => return Err("unsafe location"),
        }
        check(!(parent.join("HEAD").exists() && parent.join("objects").exists()))?;
    }
    Ok(())
}

pub fn directory(path: &Path) -> Result<()> {
    let m = path
        .symlink_metadata()
        .map_err(|_| "directory unavailable")?;
    check(m.is_dir() && m.mode() & 0o077 == 0 && m.uid() == unsafe { libc::geteuid() })
}

pub fn open(name: &str) -> Result<File> {
    let p = Path::new(name);
    check(p.file_name() == Some(p.as_os_str()))?;
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(p)
        .map_err(|_| "input unavailable")?;
    let m = f.metadata().map_err(|_| "metadata unavailable")?;
    check(
        m.is_file()
            && m.mode() & 0o077 == 0
            && m.nlink() == 1
            && m.uid() == unsafe { libc::geteuid() },
    )?;
    Ok(f)
}

pub fn model(name: &str) -> Result<File> {
    let p = Path::new(name);
    check(p.is_absolute())?;
    for part in p.components() {
        check(matches!(part, Component::RootDir | Component::Normal(_)))?;
    }
    for path in p.ancestors() {
        check(
            !path
                .symlink_metadata()
                .map_err(|_| "missing model")?
                .is_symlink(),
        )?;
    }
    outside_git(p.parent().ok_or("model path")?)?;
    check(p.is_file())?;
    File::open(p).map_err(|_| "model unavailable")
}

pub fn hash(mut f: File) -> Result<String> {
    let mut sha = Sha256::new();
    io::copy(&mut f, &mut sha).map_err(|_| "hash failed")?;
    Ok(format!("{:x}", sha.finalize()))
}

pub fn publish(files: [(&str, String); 4]) -> Result<()> {
    let base = Path::new("runs");
    let mut builder = DirBuilder::new();
    builder.mode(0o700);
    match builder.create(base) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        _ => return Err("output unavailable"),
    }
    directory(base)?;
    outside_git(&base.canonicalize().map_err(|_| "output unavailable")?)?;
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "clock")?
        .as_nanos()
        .to_string();
    let tmp = base.join(format!("{id}.partial"));
    builder.create(&tmp).map_err(|_| "output creation failed")?;
    for (name, data) in files {
        let mut f = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(tmp.join(name))
            .map_err(|_| "output creation failed")?;
        f.write_all(data.as_bytes())
            .and_then(|_| f.sync_all())
            .map_err(|_| "output write failed")?;
    }
    fs::rename(tmp, base.join(id)).map_err(|_| "output commit failed")
}
