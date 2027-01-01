use super::*;
use rustix::fs::{openat, Dir, Mode, OFlags};
use std::os::unix::fs::MetadataExt;

pub(super) fn scan(folder: &Folder) -> Result<Pack> {
    let dir = folder.open().map_err(|_| UNAVAILABLE)?;
    let mut names = Vec::new();
    for (i, entry) in Dir::read_from(&dir.0).map_err(|_| UNAVAILABLE)?.enumerate() {
        if i >= 4098 {
            return Err(TOO_LARGE);
        }
        let entry = entry.map_err(|_| UNAVAILABLE)?;
        let name = entry.file_name().to_bytes();
        if name.starts_with(b".") || !name.to_ascii_lowercase().ends_with(b".json") {
            continue;
        }
        if names.len() >= 32 {
            return Err(TOO_LARGE);
        }
        names.push(entry.file_name().to_owned());
    }
    names.sort();
    let mut remaining = LIMIT;
    let mut evidence = Vec::new();
    let mut ids = HashSet::new();
    for name in names {
        let file = std::fs::File::from(
            openat(
                &dir.0,
                &*name,
                OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
                Mode::empty(),
            )
            .map_err(|_| UNAVAILABLE)?,
        );
        let meta = file.metadata().map_err(|_| UNAVAILABLE)?;
        #[cfg(target_os = "macos")]
        if std::os::macos::fs::MetadataExt::st_flags(&meta) & 0x8000 != 0 {
            // UF_HIDDEN files are invisible in Finder even without a dot prefix.
            continue;
        }
        if !meta.is_file() || meta.nlink() != 1 {
            return Err(UNAVAILABLE);
        }
        if meta.len() > remaining {
            return Err(TOO_LARGE);
        }
        let child = parse(file, &mut remaining).map_err(|_| UNAVAILABLE)?;
        if evidence.len() + child.evidence.len() > 500 {
            return Err(TOO_LARGE);
        }
        for fact in child.evidence {
            if !ids.insert(fact.id.clone()) {
                return Err("Duplicate fact IDs. Give each fact a unique ID and reconnect.");
            }
            evidence.push(fact);
        }
    }
    if evidence.is_empty() {
        return Err(UNAVAILABLE);
    }
    folder.open().map_err(|_| UNAVAILABLE)?;
    Ok(Pack {
        version: 1.,
        name: folder.label().into(),
        evidence,
    })
}
