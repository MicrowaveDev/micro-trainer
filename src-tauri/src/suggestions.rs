//! Optional, explicit install. No package manager, archive paths or native loading here.
use crate::home::{self, Pack};
use crate::{models::Installer, Store};
use sha2::{Digest, Sha256, Sha512};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{atomic::Ordering::SeqCst, MutexGuard},
    time::Duration,
};
use tauri::State;
use tempfile::{NamedTempFile, TempDir};

type Result<T> = std::result::Result<T, String>;
const INVALID: &str = "Suggestion files failed verification. Download again.";
const SAVE: &str = "Could not save suggestion files. Check disk space and permissions.";
const PACKAGE: &str = "https://registry.npmjs.org/onnxruntime-node/-/onnxruntime-node-1.21.0.tgz";
const PACKAGE_SIZE: u64 = 80_019_455;
// experiments/semantic-search/package-lock.json, onnxruntime-node 1.21.0 integrity.
const PACKAGE_HASH: &str = "35e6825fa596d8bf1c4424aacb76c89e5a39a238d0aaed9f0f70fef56e6a6f98abc31844c96297787daf67c5bdafa57168c3d46a7fb8ffb343c1932da2e67113";
const MODEL: &str = "https://huggingface.co/Xenova/multilingual-e5-small/resolve/761b726dd34fb83930e26aab4e9ac3899aa1fa78/";
pub struct FileSpec {
    name: &'static str,
    bytes: u64,
    pub hash: &'static str,
}
pub const FILES: [FileSpec; 3] = [
    FileSpec {
        name: "ort.dylib",
        bytes: 31_847_304,
        hash: "1bce2d05d778282c912e7fab6d5dfc5fa851f5797e8d0914a62d4adeb1d4d82b",
    },
    FileSpec {
        name: "e5/tokenizer.json",
        bytes: 17_082_730,
        hash: "0b44a9d7b51c3c62626640cda0e2c2f70fdacdc25bbbd68038369d14ebdf4c39",
    },
    FileSpec {
        name: "e5/onnx/model_quantized.onnx",
        bytes: 118_308_185,
        hash: "f80102d3f2a1229f387d3c81909990d8945513e347b0eab049f7de3c6f98c193",
    },
];

fn directory(path: &Path) -> bool {
    home::directory(path, false) == Ok(true)
}
pub fn check_dirs(dir: &Path) -> Result<()> {
    if !directory(dir) || !directory(&dir.join("e5")) || !directory(&dir.join("e5/onnx")) {
        return Err(INVALID.into());
    }
    Ok(())
}
fn marker(path: &Path) -> Result<String> {
    if home::regular(path)? != Some(11) {
        return Err(INVALID.into());
    }
    let id = fs::read_to_string(path).map_err(|_| INVALID)?;
    if !id.starts_with("pack-") || !id[5..].bytes().all(|c| c.is_ascii_alphanumeric()) {
        return Err(INVALID.into());
    }
    Ok(id)
}
fn active(root: &Path) -> Result<Option<PathBuf>> {
    if !home::directory(root, false)? {
        return Ok(None);
    }
    let pointer = root.join("active");
    if matches!(pointer.symlink_metadata(),Err(e) if e.kind()==std::io::ErrorKind::NotFound) {
        return Ok(None);
    }
    let id = marker(&pointer)?;
    let dir = root.join(&id);
    check_dirs(&dir)?;
    if marker(&dir.join(".managed"))? != id {
        return Err(INVALID.into());
    }
    for spec in &FILES {
        home::regular(&dir.join(spec.name))?;
    }
    Ok(Some(dir))
}
fn verify(dir: &Path, files: &[FileSpec], cancel: &Installer) -> Result<()> {
    check_dirs(dir)?;
    for spec in files {
        let path = dir.join(spec.name);
        if home::regular(&path)? != Some(spec.bytes) {
            return Err(INVALID.into());
        }
        let mut hash = Sha256::new();
        copy_exact(
            fs::File::open(path).map_err(|_| INVALID)?,
            &mut hash,
            spec.bytes,
            cancel,
        )?;
        if format!("{:x}", hash.finalize()) != spec.hash {
            return Err(INVALID.into());
        }
    }
    Ok(())
}
fn copy_exact(
    mut from: impl Read,
    mut to: impl Write,
    mut n: u64,
    cancel: &Installer,
) -> Result<()> {
    let mut buffer = vec![0; 128 * 1024];
    while n > 0 {
        cancel.check()?;
        let size = buffer.len().min(n as usize);
        from.read_exact(&mut buffer[..size]).map_err(|_| INVALID)?;
        to.write_all(&buffer[..size]).map_err(|_| SAVE)?;
        n -= size as u64;
    }
    Ok(())
}
fn extract(raw: &[u8], dir: &Path, cancel: &Installer) -> Result<()> {
    if raw.len() as u64 != PACKAGE_SIZE {
        return Err(INVALID.into());
    }
    let mut sha = Sha512::new();
    for chunk in raw.chunks(128 * 1024) {
        cancel.check()?;
        sha.update(chunk);
    }
    if format!("{:x}", sha.finalize()) != PACKAGE_HASH {
        return Err(INVALID.into());
    }
    // This immutable tarball has the regular file at a known byte offset.
    // Stop decompression after its payload, ignoring all other entries.
    let mut gz = flate2::read::GzDecoder::new(raw);
    copy_exact(&mut gz, std::io::sink(), 148_546_048 - 512, cancel)?;
    let mut header = [0; 512];
    gz.read_exact(&mut header).map_err(|_| INVALID)?;
    let name = b"package/bin/napi-v3/darwin/arm64/libonnxruntime.1.21.0.dylib";
    if header[..100].split(|b| *b == 0).next() != Some(name.as_slice())
        || header[156] != b'0'
        || header[345] != 0
        || &header[124..136] != b"0171371610 \0"
    {
        return Err(INVALID.into());
    }
    let mut file = fs::File::create_new(dir.join(FILES[0].name)).map_err(|_| SAVE)?;
    copy_exact(gz, &mut file, FILES[0].bytes, cancel)?;
    file.sync_all().map_err(|_| SAVE.into())
}
fn stage(root: &Path) -> Result<TempDir> {
    if !directory(root) {
        return Err(INVALID.into());
    }
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .prefix("pack-")
        .rand_bytes(6)
        .tempdir_in(root)
        .map_err(|_| SAVE)?;
    fs::create_dir_all(dir.path().join("e5/onnx")).map_err(|_| SAVE)?;
    Ok(dir)
}
// Never recursively remove a published folder or accept a path from the UI.
const INCOMPLETE: &str = "Removal incomplete. Check permissions and retry.";
fn retire(
    dir: &Path,
    pointer: Option<&Path>,
    unlink: impl Fn(&Path) -> std::io::Result<()>,
) -> Result<()> {
    check_dirs(dir)?;
    if Some(marker(&dir.join(".managed"))?.as_str()) != dir.file_name().and_then(|n| n.to_str()) {
        return Err(INVALID.into());
    }
    for spec in &FILES {
        let path = dir.join(spec.name);
        if home::regular(&path)?.is_some() {
            unlink(&path).map_err(|_| INCOMPLETE)?;
        }
    }
    // Leave both ownership markers in place until every payload is gone.
    if let Some(path) = pointer {
        unlink(path).map_err(|_| INCOMPLETE)?;
    }
    // Only empty directories and installer metadata may remain.
    let _ = fs::remove_file(dir.join(".managed"));
    for sub in ["e5/onnx", "e5", ""] {
        let _ = fs::remove_dir(dir.join(sub));
    }
    Ok(())
}
// false requests a second, explicit choice to forget an unverifiable pointer.
fn remove(root: &Path, detach: bool) -> Result<bool> {
    if !directory(root) {
        return Err(INCOMPLETE.into());
    }
    let pointer = root.join("active");
    match active(root) {
        Ok(Some(dir)) if !detach => retire(&dir, Some(&pointer), |p| fs::remove_file(p))?,
        Ok(Some(_)) => return Err("Selection changed. Review the files again.".into()),
        Ok(None) => (),
        Err(_) if detach => fs::remove_file(pointer).map_err(|_| INCOMPLETE)?,
        Err(_) => return Ok(false),
    }
    Ok(true)
}

#[derive(Default, Clone)]
pub struct Setup(
    std::sync::Arc<Installer>,
    std::sync::Arc<std::sync::Mutex<()>>,
);
impl Setup {
    pub fn idle(&self) -> Result<MutexGuard<'_, bool>> {
        let busy = self.0.busy.lock().unwrap();
        if *busy {
            return Err("Finish or cancel suggestion setup first.".into());
        }
        Ok(busy)
    }
    fn begin(&self, store: &Store) -> Result<()> {
        let _lock = self
            .1
            .try_lock()
            .map_err(|_| "Checking search files. Retry.")?;
        let mut guard = self.idle()?;
        if store.lock().unwrap().busy() {
            return Err("Stop the session first.".into());
        }
        self.0.cancel.store(false, SeqCst);
        *guard = true;
        Ok(())
    }
    fn publish(
        &self,
        root: &Path,
        dir: TempDir,
        files: &[FileSpec],
        migration: bool,
    ) -> Result<PathBuf> {
        verify(dir.path(), files, &self.0)?;
        let id = dir.path().file_name().unwrap().as_encoded_bytes();
        fs::File::create_new(dir.path().join(".managed"))
            .and_then(|mut f| f.write_all(id))
            .map_err(|_| SAVE)?;
        let mut pointer = NamedTempFile::new_in(root).map_err(|_| SAVE)?;
        pointer.write_all(id).map_err(|_| SAVE)?;
        pointer.as_file().sync_all().map_err(|_| SAVE)?;
        let _guard = self.0.busy.lock().unwrap();
        self.0.check()?;
        // An unreadable pointer or missing pack must not prevent repair.
        // Replace only the pointer. Never retire an unvalidated path.
        if !directory(root) {
            return Err(INVALID.into());
        }
        let old = active(root).ok().flatten().filter(|old| old != dir.path());
        home::publish(pointer, root, migration)?;
        let path = dir.keep();
        if let Some(old) = old {
            let _ = retire(&old, None, |p| fs::remove_file(p));
        }
        Ok(path)
    }
    async fn download(&self, root: &Path, progress: tauri::ipc::Channel<u64>) -> Result<PathBuf> {
        let dir = stage(root)?;
        let network = "Download failed. Check your connection and retry.";
        let client = reqwest::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(20))
            .timeout(Duration::from_secs(900))
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()
            .map_err(|_| network)?;
        let mut total = 0;
        let mut last = 0;
        for (i, spec) in FILES.iter().enumerate() {
            let (url, size) = if i == 0 {
                (PACKAGE.to_owned(), PACKAGE_SIZE)
            } else {
                (format!("{MODEL}{}", &spec.name[3..]), spec.bytes)
            };
            let mut response = self.0.interruptible(client.get(url).send()).await?;
            if response.status() != 200 {
                return Err(network.into());
            }
            if response.content_length().is_some_and(|n| n != size) {
                return Err(INVALID.into());
            }
            let mut raw = Vec::new();
            let mut file = if i == 0 {
                raw.reserve_exact(size as usize);
                None
            } else {
                Some(fs::File::create_new(dir.path().join(spec.name)).map_err(|_| SAVE)?)
            };
            let mut remaining = size;
            while let Some(chunk) = self.0.interruptible(response.chunk()).await? {
                remaining = remaining.checked_sub(chunk.len() as u64).ok_or(INVALID)?;
                if let Some(f) = &mut file {
                    f.write_all(&chunk).map_err(|_| SAVE)?
                } else {
                    raw.extend_from_slice(&chunk)
                }
                total += chunk.len() as u64;
                if total - last >= 512_000 || remaining == 0 {
                    let _ = progress.send(total);
                    last = total;
                }
            }
            if remaining != 0 {
                return Err(INVALID.into());
            }
            if let Some(f) = file {
                f.sync_all().map_err(|_| SAVE)?
            } else {
                let cancel = self.0.clone();
                let path = dir.path().to_owned();
                tauri::async_runtime::spawn_blocking(move || extract(&raw, &path, &cancel))
                    .await
                    .map_err(|_| INVALID)??;
            }
        }
        let setup = self.clone();
        let root = root.to_owned();
        tauri::async_runtime::spawn_blocking(move || setup.publish(&root, dir, &FILES, false))
            .await
            .map_err(|_| INVALID)?
    }
}
fn folder(app: &tauri::AppHandle) -> Result<Pack> {
    Pack::new(app, "e5", "suggestions")
}
pub fn selected(path: &Path) -> Result<()> {
    let root = path.parent().ok_or(INVALID)?;
    if active(root)?.as_deref() != Some(path) {
        return Err(INVALID.into());
    }
    Ok(())
}
fn restore(pack: &Pack, files: &[FileSpec], setup: &Setup) -> Result<Option<PathBuf>> {
    if let Some(dir) = active(&pack.root)? {
        verify(&dir, files, &setup.0)?;
        pack.complete()?;
        return Ok(Some(dir));
    }
    if !pack.pending()? {
        return Ok(None);
    }
    let Some(old) = active(&pack.legacy)? else {
        return Ok(None);
    };
    let dir = stage(&pack.root)?;
    for spec in files {
        home::copy(
            &old.join(spec.name),
            &dir.path().join(spec.name),
            spec.bytes,
            &setup.0,
        )?;
    }
    let path = setup.publish(&pack.root, dir, files, true)?;
    pack.complete()?;
    Ok(Some(path))
}
#[tauri::command]
pub async fn suggestion_files(
    app: tauri::AppHandle,
    setup: State<'_, Setup>,
) -> Result<Option<PathBuf>> {
    // Restoration is read-only for a running session and may overlap Local Start.
    let setup = setup.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _lock = setup
            .1
            .try_lock()
            .map_err(|_| "Checking search files. Retry.")?;
        drop(setup.idle()?);
        setup.0.cancel.store(false, SeqCst);
        restore(&folder(&app)?, &FILES, &setup)
    })
    .await
    .map_err(|_| INVALID)?
}
#[tauri::command]
pub async fn install_suggestions(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    setup: State<'_, Setup>,
    progress: tauri::ipc::Channel<u64>,
) -> Result<PathBuf> {
    let pack = folder(&app)?;
    setup.begin(&store)?;
    let result = setup.download(&pack.root, progress).await;
    let result = result.and_then(|path| {
        pack.complete()?;
        Ok(path)
    });
    *setup.0.busy.lock().unwrap() = false;
    result
}
#[tauri::command]
pub fn cancel_suggestions(setup: State<Setup>) {
    if *setup.0.busy.lock().unwrap() {
        setup.0.cancel.store(true, SeqCst)
    }
}
#[tauri::command]
pub fn remove_suggestions(
    detach: bool,
    app: tauri::AppHandle,
    store: State<Store>,
    setup: State<Setup>,
) -> Result<bool> {
    let _lock = setup
        .1
        .try_lock()
        .map_err(|_| "Checking search files. Retry.")?;
    let _guard = setup.idle()?;
    if store.lock().unwrap().busy() {
        return Err("Stop the session first.".into());
    }
    let pack = folder(&app)?;
    pack.complete()?;
    remove(&pack.root, detach)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn sample(root: &Path) -> (TempDir, [FileSpec; 3]) {
        let dir = stage(root).unwrap();
        let files = FILES.map(|s| {
            fs::write(dir.path().join(s.name), "abc").unwrap();
            FileSpec {
                name: s.name,
                bytes: 3,
                hash: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            }
        });
        (dir, files)
    }
    #[test]
    fn exclusive_setup_and_rollback() {
        let store = Store::default();
        let setup = Setup::default();
        setup.begin(&store).unwrap();
        assert!(setup.begin(&store).is_err());
        assert!(setup.idle().is_err());
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (first, files) = sample(root);
        let old = setup.publish(root, first, &files, false).unwrap();
        fs::write(old.join("sentinel"), "keep").unwrap();
        let (bad, _) = sample(root);
        fs::write(bad.path().join("ort.dylib"), "bad").unwrap();
        assert!(setup.publish(root, bad, &files, false).is_err());
        let (cancelled, _) = sample(root);
        setup.0.cancel.store(true, SeqCst);
        assert!(setup.publish(root, cancelled, &files, false).is_err());
        assert_eq!(active(root).unwrap().unwrap(), old);
        let reopened = Setup::default();
        verify(&old, &files, &reopened.0).unwrap();
        let (next, _) = sample(root);
        let new = reopened.publish(root, next, &files, false).unwrap();
        assert_eq!(active(root).unwrap().unwrap(), new);
        assert!(old.join("sentinel").is_file());
        assert!(!old.join("ort.dylib").exists());
        assert!(remove(root, false).unwrap());
        assert!(!new.exists());
        assert!(active(root).unwrap().is_none());
    }
    #[test]
    fn repair_missing_or_corrupt_pointer_without_retiring_unknown_files() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let setup = Setup::default();
        for marker in ["pack-absent", "../sentinel", "bogus"] {
            fs::write(root.join("active"), marker).unwrap();
            assert!(active(root).is_err());
            let (dir, files) = sample(root);
            let pack = setup.publish(root, dir, &files, false).unwrap();
            assert_eq!(active(root).unwrap().unwrap(), pack);
            fs::write(pack.join(".managed"), "not managed").unwrap();
            let (dir, files) = sample(root);
            setup.publish(root, dir, &files, false).unwrap();
            assert!(pack.join("ort.dylib").is_file());
            assert!(remove(root, false).unwrap());
        }
    }

    #[test]
    fn interrupted_removal_retries_and_detach_only_unlinks_pointer() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (dir, files) = sample(root);
        let pack = Setup::default().publish(root, dir, &files, false).unwrap();
        let pointer = root.join("active");
        assert_eq!(
            retire(&pack, Some(&pointer), |path| {
                if path.ends_with("tokenizer.json") {
                    return Err(std::io::ErrorKind::PermissionDenied.into());
                }
                fs::remove_file(path)
            })
            .unwrap_err(),
            INCOMPLETE
        );
        assert!(!pack.join("ort.dylib").exists());
        assert_eq!(active(root).unwrap().unwrap(), pack);
        assert!(remove(root, false).unwrap());
        assert!(!pack.exists());
        let sentinel = root.join("sentinel");
        fs::write(&sentinel, "keep").unwrap();
        symlink(&sentinel, &pointer).unwrap();
        assert!(!remove(root, false).unwrap());
        assert!(remove(root, true).unwrap());
        assert_eq!(fs::read_to_string(sentinel).unwrap(), "keep");
        fs::write(&pointer, "../unknown").unwrap();
        assert!(!remove(root, false).unwrap());
        assert!(remove(root, true).unwrap());
        assert!(active(root).unwrap().is_none());
    }
    #[test]
    fn no_links_or_untrusted_archive() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let setup = Setup::default();
        let (dir, files) = sample(root);
        assert!(extract(b"not an archive", dir.path(), &setup.0).is_err());
        let pack = setup.publish(root, dir, &files, false).unwrap();
        for name in [
            "e5",
            "e5/onnx",
            "e5/onnx/model_quantized.onnx",
            ".managed",
            "ort.dylib",
        ] {
            let path = pack.join(name);
            let outside = root.join("sentinel");
            fs::rename(&path, &outside).unwrap();
            symlink(&outside, &path).unwrap();
            assert!(active(root).is_err());
            assert!(!remove(root, false).unwrap());
            assert!(outside.exists());
            fs::remove_file(path.clone()).unwrap();
            fs::rename(&outside, path).unwrap();
            verify(&pack, &files, &setup.0).unwrap();
        }
    }

    #[test]
    #[ignore = "requires cached registry archive and local pinned model, no network"]
    fn cached_install() {
        let root = tempfile::tempdir().unwrap();
        let setup = Setup::default();
        let dir = stage(root.path()).unwrap();
        let mut raw = fs::read(std::env::var_os("MT_ORT_ARCHIVE").unwrap()).unwrap();
        raw[0] ^= 1;
        assert!(extract(&raw, dir.path(), &setup.0).is_err());
        assert!(!dir.path().join("ort.dylib").exists());
        raw[0] ^= 1;
        extract(&raw, dir.path(), &setup.0).unwrap();
        let model = PathBuf::from(std::env::var_os("MT_E5_PACK").unwrap());
        for spec in &FILES[1..] {
            fs::copy(model.join(spec.name), dir.path().join(spec.name)).unwrap();
        }
        let installed = setup.publish(root.path(), dir, &FILES, false).unwrap();
        assert_eq!(active(root.path()).unwrap().unwrap(), installed);
        verify(&installed, &FILES, &Installer::default()).unwrap();
        assert!(remove(root.path(), false).unwrap());
        assert!(!installed.exists());
    }

    #[test]
    fn migrate_verified_search_once_without_touching_originals() {
        let temp = tempfile::tempdir().unwrap();
        let pack = Pack::at(
            &temp.path().join("models"),
            &temp.path().join("local"),
            "e5",
            "suggestions",
        )
        .unwrap();
        home::directory(&pack.legacy, true).unwrap();
        let setup = Setup::default();
        let (dir, files) = sample(&pack.legacy);
        let old = setup.publish(&pack.legacy, dir, &files, false).unwrap();
        fs::write(old.join("extra"), "keep").unwrap();
        fs::write(old.join("ort.dylib"), "bad").unwrap();
        assert!(restore(&pack, &files, &setup).is_err());
        assert!(pack.pending().unwrap());
        assert_eq!(pack.root.read_dir().unwrap().count(), 0);
        fs::write(old.join("ort.dylib"), "abc").unwrap();
        let pointer = pack.root.join("active");
        fs::write(&pointer, "unknown").unwrap();
        assert!(restore(&pack, &files, &setup).is_err());
        assert_eq!(fs::read(&pointer).unwrap(), b"unknown");
        fs::remove_file(&pointer).unwrap();
        setup.0.cancel.store(true, SeqCst);
        assert!(restore(&pack, &files, &setup).is_err());
        let next = Setup::default();
        let new = restore(&pack, &files, &next).unwrap().unwrap();
        selected(&new).unwrap();
        assert!(!new.join("extra").exists());
        assert_eq!(restore(&pack, &files, &next).unwrap(), Some(new.clone()));
        fs::remove_file(new.join(".managed")).unwrap();
        assert!(selected(&new).is_err());
        assert!(!remove(&pack.root, false).unwrap());
        assert!(remove(&pack.root, true).unwrap());
        assert!(new.join("ort.dylib").exists());
        assert_eq!(restore(&pack, &files, &next).unwrap(), None);
        assert!(old.join("extra").exists());
        verify(&old, &files, &next.0).unwrap();
    }
}
