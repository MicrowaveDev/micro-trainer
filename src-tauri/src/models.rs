// Each attempt owns a private directory. Only an atomic pointer makes a pair active.
use crate::home::{self, Pack};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Mutex,
    },
    time::Duration,
};
use tauri::{Manager, State};
use tempfile::{NamedTempFile, TempDir};

struct Asset {
    name: &'static str,
    url: &'static str,
    bytes: u64,
    digest: &'static str,
}
const MODELS: [Asset; 2] = [
    Asset {
        name: "ggml-base.bin",
        url: concat!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/",
            "5359861c739e955e79d9a303bcbc70fb988958b1/",
            "ggml-base.bin"
        ),
        bytes: 147951465,
        digest: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
    },
    Asset {
        name: "ggml-silero-v6.2.0.bin",
        url: concat!(
            "https://huggingface.co/ggml-org/whisper-vad/resolve/",
            "9ffd54a1e1ee413ddf265af9913beaf518d1639b/",
            "ggml-silero-v6.2.0.bin"
        ),
        bytes: 885098,
        digest: "2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987",
    },
];
const INVALID: &str = "Speech files missing or damaged. Download again.";
const CANCEL: &str = "Download cancelled";
const NETWORK: &str = "Download failed. Check your connection and retry.";
#[derive(Serialize, Debug, PartialEq)]
pub struct Pair {
    model: String,
    silero: String,
}
fn paths(dir: &Path) -> Result<Pair, String> {
    let path = |a: &Asset| {
        dir.join(a.name)
            .into_os_string()
            .into_string()
            .map_err(|_| "Invalid model path")
    };
    Ok(Pair {
        model: path(&MODELS[0])?,
        silero: path(&MODELS[1])?,
    })
}
fn verify(asset: &Asset, bytes: u64, hash: Sha256) -> Result<(), String> {
    if bytes != asset.bytes || format!("{:x}", hash.finalize()) != asset.digest {
        return Err(INVALID.into());
    }
    Ok(())
}
fn active_dir(root: &Path) -> Result<Option<PathBuf>, String> {
    if !home::directory(root, false)? {
        return Ok(None);
    }
    let marker = root.join("active");
    match home::regular(&marker)? {
        None => return Ok(None),
        Some(11) => (),
        _ => return Err(INVALID.into()),
    }
    let id = fs::read_to_string(marker).map_err(|_| INVALID)?;
    if !id.starts_with("pair-") || !id[5..].bytes().all(|c| c.is_ascii_alphanumeric()) {
        return Err(INVALID.into());
    }
    let dir = root.join(&id);
    let owner = dir.join(".managed");
    if !home::directory(&dir, false)?
        || home::regular(&owner)? != Some(11)
        || fs::read_to_string(owner).map_err(|_| INVALID)? != id
    {
        return Err(INVALID.into());
    }
    for asset in MODELS {
        home::regular(&dir.join(asset.name))?;
    }
    Ok(Some(dir))
}
// Delete only known filenames from a directory previously published by this installer.
// Manual picker paths are never used for cleanup.
fn retire(dir: &Path) -> Result<(), String> {
    let owner = dir.join(".managed");
    if !home::directory(dir, false)?
        || home::regular(&owner)? != Some(11)
        || fs::read_to_string(&owner).ok().as_deref() != dir.file_name().and_then(|n| n.to_str())
    {
        return Err(INVALID.into());
    }
    for asset in MODELS {
        let path = dir.join(asset.name);
        if home::regular(&path)?.is_some() {
            fs::remove_file(path).map_err(io)?;
        }
    }
    Ok(())
}
fn cleanup(dir: &Path) {
    let _ = fs::remove_file(dir.join(".managed"));
    let _ = fs::remove_dir(dir);
}
pub fn verify_selection(model: &str, silero: &str) -> Result<(), String> {
    let dir = Path::new(model).parent().ok_or(INVALID)?;
    let root = dir.parent().ok_or(INVALID)?;
    let current = installed(root, &MODELS)
        .map_err(|_| INVALID)?
        .ok_or(INVALID)?;
    if current.model != model || current.silero != silero {
        return Err(INVALID.into());
    }
    Ok(())
}
fn installed(root: &Path, assets: &[Asset; 2]) -> Result<Option<Pair>, String> {
    let Some(dir) = active_dir(root)? else {
        return Ok(None);
    };
    verify_files(&dir, assets)?;
    paths(&dir).map(Some)
}
fn verify_files(dir: &Path, assets: &[Asset; 2]) -> Result<(), String> {
    for a in assets {
        let path = dir.join(a.name);
        if home::regular(&path)? != Some(a.bytes) {
            return Err(INVALID.into());
        }
        let mut hash = Sha256::new();
        let n = std::io::copy(
            &mut fs::File::open(path).map_err(|_| INVALID)?.take(a.bytes + 1),
            &mut hash,
        )
        .map_err(|_| INVALID)?;
        verify(a, n, hash)?;
    }
    Ok(())
}
#[derive(Default)]
pub struct Installer {
    pub(crate) busy: Mutex<bool>,
    pub(crate) cancel: AtomicBool,
}
impl Installer {
    pub(crate) fn check(&self) -> Result<(), String> {
        if self.cancel.load(SeqCst) {
            Err(CANCEL.into())
        } else {
            Ok(())
        }
    }
    pub(crate) async fn interruptible<T>(
        &self,
        f: impl std::future::Future<Output = reqwest::Result<T>>,
    ) -> Result<T, String> {
        let mut f = std::pin::pin!(f);
        loop {
            self.check()?;
            if let Ok(result) = tokio::time::timeout(Duration::from_millis(150), &mut f).await {
                return result.map_err(|_| NETWORK.into());
            }
        }
    }
    fn activate(
        &self,
        root: &Path,
        dir: TempDir,
        migration: bool,
        load: impl FnOnce(&Pair) -> Result<(), String>,
    ) -> Result<Pair, String> {
        self.check()?;
        let pair = paths(dir.path())?;
        load(&pair)?;
        fs::File::create_new(dir.path().join(".managed"))
            .and_then(|mut f| f.write_all(dir.path().file_name().unwrap().as_encoded_bytes()))
            .map_err(io)?;
        let mut marker = NamedTempFile::new_in(root).map_err(io)?;
        marker
            .write_all(dir.path().file_name().unwrap().as_encoded_bytes())
            .map_err(io)?;
        marker.as_file().sync_all().map_err(io)?;
        let _lock = self.busy.lock().unwrap();
        self.check()?;
        let previous = active_dir(root)
            .ok()
            .flatten()
            .filter(|old| old != dir.path());
        home::publish(marker, root, migration)?;
        let _ = dir.keep();
        if let Some(old) = previous {
            if retire(&old).is_ok() {
                cleanup(&old);
            }
        }
        Ok(pair)
    }
    async fn download(&self, root: PathBuf, progress: impl Fn(u64)) -> Result<Pair, String> {
        if !cfg!(feature = "whisper-cpu") {
            return Err("Whisper unavailable".into());
        }
        home::directory(&root, true)?;
        let dir = stage(&root)?;
        let client = reqwest::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(20))
            .timeout(Duration::from_secs(900))
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()
            .map_err(|_| NETWORK)?;
        let mut received = 0;
        let mut previous = 0;
        for a in &MODELS {
            let mut response = self.interruptible(client.get(a.url).send()).await?;
            if response.status() != 200 {
                return Err(format!(
                    "Download failed (HTTP {}). Retry.",
                    response.status().as_u16()
                ));
            }
            if response.content_length().is_some_and(|n| n != a.bytes) {
                return Err(INVALID.into());
            }
            let mut file = fs::File::create_new(dir.path().join(a.name)).map_err(io)?;
            let mut hash = Sha256::new();
            let mut n = 0;
            while let Some(chunk) = self.interruptible(response.chunk()).await? {
                append(a, &mut n, &mut hash, &mut file, &chunk)?;
                received += chunk.len() as u64;
                if received - previous >= 512_000 {
                    progress(received);
                    previous = received
                }
            }
            verify(a, n, hash)?;
            file.sync_all().map_err(io)?;
        }
        progress(received);
        self.activate(&root, dir, false, |p| {
            mt_transcription::Speech::load_language(&p.model, &p.silero, "auto").map(drop)
        })
    }
}
fn append(
    a: &Asset,
    n: &mut u64,
    hash: &mut Sha256,
    file: &mut impl Write,
    chunk: &[u8],
) -> Result<(), String> {
    if chunk.len() as u64 > a.bytes - *n {
        return Err(INVALID.into());
    }
    file.write_all(chunk).map_err(io)?;
    hash.update(chunk);
    *n += chunk.len() as u64;
    Ok(())
}
fn io(e: std::io::Error) -> String {
    format!("Cannot save speech files. {e}")
}
fn stage(root: &Path) -> Result<TempDir, String> {
    let mut staging = tempfile::Builder::new();
    staging.prefix("pair-").rand_bytes(6);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staging.permissions(fs::Permissions::from_mode(0o700));
    }
    let dir = staging.tempdir_in(&root).map_err(io)?;
    Ok(dir)
}
fn folder(app: &tauri::AppHandle) -> Result<Pack, String> {
    Pack::new(app, "speech", "speech")
}
fn restore(pack: &Pack, assets: &[Asset; 2], state: &Installer) -> Result<Option<Pair>, String> {
    if let Some(pair) = installed(&pack.root, assets)? {
        pack.complete()?;
        return Ok(Some(pair));
    }
    if !pack.pending()? {
        return Ok(None);
    }
    let Some(old) = active_dir(&pack.legacy)? else {
        return Ok(None);
    };
    let dir = stage(&pack.root)?;
    for asset in assets {
        home::copy(
            &old.join(asset.name),
            &dir.path().join(asset.name),
            asset.bytes,
            state,
        )?;
    }
    verify_files(dir.path(), assets)?;
    let pair = state.activate(&pack.root, dir, true, |_| Ok(()))?;
    pack.complete()?;
    Ok(Some(pair))
}
#[tauri::command]
pub async fn speech_files(app: tauri::AppHandle) -> Result<Option<Pair>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Installer>();
        state.begin()?;
        let result = folder(&app).and_then(|pack| restore(&pack, &MODELS, &state));
        *state.busy.lock().unwrap() = false;
        result
    })
    .await
    .map_err(|_| INVALID)?
}
impl Installer {
    fn begin(&self) -> Result<(), String> {
        let mut busy = self.busy.lock().unwrap();
        if *busy {
            return Err("Already downloading".into());
        }
        *busy = true;
        self.cancel.store(false, SeqCst);
        Ok(())
    }
}
#[tauri::command]
pub async fn install_speech(
    app: tauri::AppHandle,
    state: State<'_, Installer>,
    progress: tauri::ipc::Channel<u64>,
) -> Result<Pair, String> {
    let pack = folder(&app)?;
    state.begin()?;
    let result = state
        .download(pack.root.clone(), |n| {
            let _ = progress.send(n);
        })
        .await;
    let result = result.and_then(|pair| {
        pack.complete()?;
        Ok(pair)
    });
    *state.busy.lock().unwrap() = false;
    result
}
#[tauri::command]
pub fn cancel_speech(state: State<Installer>) {
    if *state.busy.lock().unwrap() {
        state.cancel.store(true, SeqCst)
    }
}
#[tauri::command]
pub fn forget_speech(app: tauri::AppHandle, state: State<Installer>) -> Result<(), String> {
    let busy = state.busy.lock().unwrap();
    if *busy {
        return Err("Cancel download first".into());
    }
    let pack = folder(&app)?;
    pack.complete()?;
    forget(&pack.root)
}
fn forget(root: &Path) -> Result<(), String> {
    if let Some(dir) = active_dir(root)? {
        retire(&dir)?;
        fs::remove_file(root.join("active")).map_err(io)?;
        cleanup(&dir);
    }
    Ok(())
}
#[cfg(all(test, feature = "whisper-cpu"))]
#[test]
#[ignore = "explicit network check with a fresh temporary directory"]
fn real_speech_setup() {
    let root = PathBuf::from(std::env::var_os("MT_SPEECH_TEST_DIR").expect("MT_SPEECH_TEST_DIR"));
    assert!(root.is_absolute() && root.read_dir().unwrap().next().is_none());
    let pair = tauri::async_runtime::block_on(Installer::default().download(root.clone(), |_| {}))
        .unwrap();
    verify_selection(&pair.model, &pair.silero).unwrap();
    println!("Verified {}", root.display());
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(name: &'static str) -> Asset {
        Asset {
            name,
            bytes: 3,
            url: "",
            digest: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        }
    }
    #[test]
    fn size_and_integrity_before_activation() {
        let asset = sample("small");
        let mut hash = Sha256::new();
        let mut n = 0;
        let mut out = vec![];
        append(&asset, &mut n, &mut hash, &mut out, b"ab").unwrap();
        assert!(verify(&asset, n, hash.clone()).is_err());
        assert!(append(&asset, &mut n, &mut hash, &mut out, b"cd").is_err());
        assert_eq!(out, b"ab");
        append(&asset, &mut n, &mut hash, &mut out, b"c").unwrap();
        verify(&asset, n, hash).unwrap();
    }
    #[test]
    fn transactional_install_reopen_replace_and_reset() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let assets = [sample(MODELS[0].name), sample(MODELS[1].name)];
        let stage = || {
            let dir = tempfile::Builder::new()
                .prefix("pair-")
                .rand_bytes(6)
                .tempdir_in(root)
                .unwrap();
            for asset in &assets {
                fs::write(dir.path().join(asset.name), b"abc").unwrap();
            }
            dir
        };
        let state = Installer::default();
        let first = state.activate(root, stage(), false, |_| Ok(())).unwrap();
        assert!(state
            .activate(root, stage(), false, |_| Err("engine rejected".into()))
            .is_err());
        assert!(state
            .activate(root, stage(), false, |_| {
                state.cancel.store(true, SeqCst);
                Ok(())
            })
            .is_err());
        state.cancel.store(false, SeqCst);
        assert_eq!(root.read_dir().unwrap().count(), 2);
        assert_eq!(installed(root, &assets).unwrap(), Some(first));
        let old = active_dir(root).unwrap().unwrap();
        let second = state.activate(root, stage(), false, |_| Ok(())).unwrap();
        assert!(!old.exists());
        fs::write(&second.model, b"bad").unwrap();
        assert!(installed(root, &assets).is_err());
        fs::remove_file(&second.silero).unwrap();
        assert!(installed(root, &assets).is_err());
        let manual = root.join("custom.bin");
        fs::write(&manual, b"abc").unwrap();
        forget(root).unwrap();
        assert!(manual.exists());
        assert!(!Path::new(&second.model).exists());
        assert_eq!(installed(root, &assets).unwrap(), None);
        fs::write(root.join("active"), "pair-../../outside").unwrap();
        assert!(installed(root, &assets).is_err());
        assert!(forget(root).is_err());
    }

    #[test]
    fn migrate_only_verified_owned_pair_and_keep_rollback() {
        let temp = tempfile::tempdir().unwrap();
        let pack = Pack::at(
            &temp.path().join("models"),
            &temp.path().join("local"),
            "speech",
            "speech",
        )
        .unwrap();
        let state = Installer::default();
        let assets = MODELS.map(|a| sample(a.name));
        assert_eq!(restore(&pack, &assets, &state).unwrap(), None);
        home::directory(&pack.legacy, true).unwrap();
        let dir = stage(&pack.legacy).unwrap();
        let old = dir.path().to_owned();
        for asset in &assets {
            fs::write(old.join(asset.name), "abc").unwrap();
        }
        fs::write(old.join("extra"), "private").unwrap();
        state
            .activate(&pack.legacy, dir, false, |_| Ok(()))
            .unwrap();
        let owner = old.join(".managed");
        let id = fs::read(&owner).unwrap();
        fs::write(&owner, "pair-000000").unwrap();
        assert!(restore(&pack, &assets, &state).is_err());
        assert!(forget(&pack.legacy).is_err());
        fs::write(&owner, &id).unwrap();
        #[cfg(unix)]
        for path in [owner, pack.legacy.join("active"), old.join(assets[0].name)] {
            let original = temp.path().join("outside");
            fs::rename(&path, &original).unwrap();
            std::os::unix::fs::symlink(&original, &path).unwrap();
            assert!(restore(&pack, &assets, &state).is_err());
            assert!(forget(&pack.legacy).is_err());
            fs::remove_file(&path).unwrap();
            fs::rename(original, path).unwrap();
        }
        let payload = old.join(assets[1].name);
        fs::write(&payload, "bad").unwrap();
        assert!(restore(&pack, &assets, &state).is_err());
        assert!(pack.pending().unwrap());
        assert_eq!(pack.root.read_dir().unwrap().count(), 0);
        fs::write(&payload, "abc").unwrap();
        let first = restore(&pack, &assets, &state).unwrap().unwrap();
        let new = active_dir(&pack.root).unwrap().unwrap();
        assert!(!new.join("extra").exists());
        fs::write(new.join("sentinel"), "keep").unwrap();
        assert_eq!(restore(&pack, &assets, &state).unwrap(), Some(first));
        forget(&pack.root).unwrap();
        assert!(new.join("sentinel").exists());
        assert_eq!(restore(&pack, &assets, &state).unwrap(), None);
        assert!(installed(&pack.legacy, &assets).unwrap().is_some());
        assert!(old.join("extra").exists());
    }
}
