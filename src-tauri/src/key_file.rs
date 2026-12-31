//! Only a source descriptor crosses back to the WebView.
use crate::{luna, Store};
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::{Arc, OnceLock, Weak},
};
use tauri::{Manager, State};

const STORAGE: &str = "Cannot access the private key file preference.";
const INVALID: &str = "Choose a regular file containing OPENAI_KEY.";

fn location(app: &tauri::AppHandle) -> Result<PathBuf, &'static str> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|_| STORAGE)?
        .join("luna-key-path.json"))
}

fn read(path: &Path, preference: bool) -> Option<String> {
    use rustix::fs::{open, Mode, OFlags};
    if !path.is_absolute() {
        return None;
    }
    let file = fs::File::from(
        open(
            path,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .ok()?,
    );
    let meta = file.metadata().ok()?;
    if !meta.is_file()
        || meta.len() > 65536
        || (preference && (meta.mode() & 0o077 != 0 || meta.nlink() != 1))
    {
        return None;
    }
    let mut input = String::new();
    file.take(65537).read_to_string(&mut input).ok()?;
    (input.len() <= 65536).then_some(input)
}

pub fn key(path: &Path) -> Option<String> {
    luna::key_line(&read(path, false)?)
}

const LOCKED: &str = "Keychain unavailable";
const REMOVED: &str = "keyRemovedPreferenceFailed";
const FORMAT: &str = "Invalid API key";
type ResultKey<T> = Result<T, &'static str>;

trait Vault {
    fn get(&self) -> ResultKey<Vec<u8>>;
    fn set(&self, value: &[u8]) -> ResultKey<()>;
    fn remove(&self) -> ResultKey<()>;
}

struct Keychain;
#[cfg(not(test))]
impl Vault for Keychain {
    fn get(&self) -> ResultKey<Vec<u8>> {
        security_framework::passwords::get_generic_password(SERVICE, ACCOUNT).map_err(|_| LOCKED)
    }
    fn set(&self, value: &[u8]) -> ResultKey<()> {
        security_framework::passwords::set_generic_password(SERVICE, ACCOUNT, value)
            .map_err(|_| LOCKED)
    }
    fn remove(&self) -> ResultKey<()> {
        match security_framework::passwords::delete_generic_password(SERVICE, ACCOUNT) {
            Ok(()) => Ok(()),
            Err(e) if e.code() == -25300 => Ok(()), // errSecItemNotFound
            Err(_) => Err(LOCKED),
        }
    }
}
#[cfg(not(test))]
const SERVICE: &str = "dev.microwave.microtrainer.luna";
#[cfg(not(test))]
const ACCOUNT: &str = "OpenAI";

#[cfg(test)]
impl Vault for Keychain {
    fn get(&self) -> ResultKey<Vec<u8>> {
        Err(LOCKED)
    }
    fn set(&self, _: &[u8]) -> ResultKey<()> {
        Err(LOCKED)
    }
    fn remove(&self) -> ResultKey<()> {
        Err(LOCKED)
    }
}

// Preserve the legacy JSON path verbatim. Missing preferences allow runtime
// credentials. A deliberate removal or unreadable preference never does.
#[derive(Clone, Default, PartialEq)]
pub enum Source {
    #[default]
    Runtime,
    File(PathBuf),
    Keychain,
    Disabled,
    Broken,
}
fn restore(store: &Path) -> Source {
    if matches!(store.symlink_metadata(), Err(e) if e.kind()==std::io::ErrorKind::NotFound) {
        return Source::Runtime;
    }
    match read(store, true)
        .and_then(|s| serde_json::from_str::<String>(&s).ok())
        .as_deref()
    {
        Some("keychain") => Source::Keychain,
        Some("disabled") => Source::Disabled,
        Some("runtime") => Source::Runtime,
        Some(p) if Path::new(p).is_absolute() => Source::File(p.into()),
        _ => Source::Broken,
    }
}
fn valid(value: &str) -> bool {
    (20..=512).contains(&value.len())
        && value.starts_with("sk-")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}
impl Source {
    pub fn resolve(&self) -> Option<String> {
        match self {
            Self::Runtime => luna::runtime_key(),
            Self::File(path) => key(path),
            Self::Keychain => None,
            _ => None,
        }
    }
    fn status(&self, available: Option<bool>) -> Value {
        let (source, ready) = match self {
            Self::Runtime if self.resolve().is_some() => ("runtime", Some(true)),
            Self::File(_) => ("file", Some(self.resolve().is_some())),
            Self::Keychain => ("keychain", available),
            Self::Broken => ("broken", Some(false)),
            _ => ("none", Some(false)),
        };
        json!({"source":source,"available":ready,"runtime":*self==Self::Disabled && luna::runtime_key().is_some()})
    }
}
fn secret(vault: &impl Vault) -> Option<String> {
    String::from_utf8(vault.get().ok()?)
        .ok()
        .filter(|s| valid(s))
}

fn change(
    store: &Path,
    current: &mut Source,
    next: Source,
    value: Option<&str>,
    vault: &impl Vault,
) -> ResultKey<()> {
    let value = value.map(str::trim);
    if restore(store) != *current {
        return Err(STORAGE);
    }
    if next == Source::Keychain && !value.is_some_and(valid) {
        return Err(FORMAT);
    }
    if *current == Source::Keychain && next == Source::Keychain {
        return vault.set(value.ok_or(FORMAT)?.as_bytes());
    }
    let marker = match &next {
        Source::File(path) if path != store && key(path).is_some() => {
            path.to_str().ok_or(INVALID)?
        }
        Source::Keychain => "keychain",
        Source::Disabled => "disabled",
        Source::Runtime if luna::runtime_key().is_some() => "runtime",
        _ => return Err(INVALID),
    };
    let dir = store.parent().ok_or(STORAGE)?;
    fs::create_dir_all(dir).map_err(|_| STORAGE)?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|_| STORAGE)?;
    file.as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|_| STORAGE)?;
    file.write_all(&serde_json::to_vec(marker).map_err(|_| STORAGE)?)
        .map_err(|_| STORAGE)?;
    file.as_file().sync_all().map_err(|_| STORAGE)?;
    if next == Source::Keychain {
        vault.set(value.ok_or(FORMAT)?.as_bytes())?;
    } else if *current == Source::Keychain {
        if next != Source::Disabled {
            return Err(STORAGE);
        }
        vault.remove()?;
    }
    if file.persist(store).is_err() {
        if *current == Source::Keychain {
            // The marker still pins Keychain. Report the actual deletion so
            // Ready immediately falls back to Local and removal can be retried.
            return Err(REMOVED);
        }
        if next == Source::Keychain {
            vault.remove()?;
        }
        return Err(STORAGE);
    }
    *current = next;
    Ok(())
}

#[derive(Default)]
enum Cache {
    #[default]
    Unchecked,
    Loading(Arc<OnceLock<Option<String>>>),
    Unavailable,
    Ready(Arc<String>),
}

#[derive(Default)]
pub struct Credentials {
    source: Option<Source>,
    cache: Cache,
    writing: bool,
    revision: u64,
}

// A worker can outlive Stop. Only the Hub owns the saved key between sends.
#[derive(Clone, Default)]
pub struct Access {
    source: Option<Source>,
    saved: Weak<String>,
}

impl Access {
    pub fn resolve(&self) -> Option<String> {
        match self.source.as_ref()? {
            Source::Keychain => Some((*self.saved.upgrade()?).clone()),
            source => source.resolve(),
        }
    }
}

impl Credentials {
    fn status(&self) -> Value {
        self.source
            .as_ref()
            .unwrap_or(&Source::Broken)
            .status(match self.cache {
                Cache::Ready(_) => Some(true),
                Cache::Unavailable => Some(false),
                _ => None,
            })
    }

    pub fn authorize(&self) -> Option<Access> {
        if self.writing {
            return None;
        }
        let source = self.source.as_ref()?;
        let saved = match (source, &self.cache) {
            (Source::Keychain, Cache::Ready(key)) => Arc::downgrade(key),
            (Source::Keychain, _) => return None,
            _ => {
                source.resolve()?;
                Weak::new()
            }
        };
        Some(Access {
            source: Some(source.clone()),
            saved,
        })
    }

    pub fn clear(&mut self) {
        self.cache = Cache::Unavailable;
        self.source = None;
        self.revision += 1;
    }

    #[cfg(test)]
    pub fn batch(paid: bool) -> Self {
        if paid {
            Self {
                source: Some(Source::Runtime),
                ..Default::default()
            }
        } else {
            Self {
                source: Some(Source::Keychain),
                cache: Cache::Ready(Arc::new("dry".into())),
                ..Default::default()
            }
        }
    }
}

fn initialize(store: &Store, source: impl FnOnce() -> Source) -> Value {
    let mut hub = store.lock().unwrap();
    hub.keys.source.get_or_insert_with(source);
    hub.keys.status()
}

pub fn initial(app: &tauri::AppHandle, store: &Store) -> Value {
    initialize(store, || {
        location(app).map(|p| restore(&p)).unwrap_or(Source::Broken)
    })
}

const CHANGED: &str = "Key settings changed.";

fn check(store: &Store, retry: bool, vault: &impl Vault) -> ResultKey<Value> {
    let pending = {
        let mut hub = store.lock().unwrap();
        if hub.busy() || hub.keys.writing || hub.keys.source != Some(Source::Keychain) {
            return Err(CHANGED);
        }
        match &hub.keys.cache {
            Cache::Loading(pending) => pending.clone(),
            Cache::Ready(_) => return Ok(hub.keys.status()),
            Cache::Unavailable if !retry => return Ok(hub.keys.status()),
            _ => {
                let pending = Arc::new(OnceLock::new());
                hub.keys.cache = Cache::Loading(pending.clone());
                pending
            }
        }
    };
    // Join the same prompt without blocking Start, Stop or a source change.
    let result = pending.get_or_init(|| secret(vault));
    let mut hub = store.lock().unwrap();
    if matches!(&hub.keys.cache, Cache::Loading(active) if Arc::ptr_eq(active, &pending)) {
        hub.keys.cache = result
            .as_ref()
            .map_or(Cache::Unavailable, |v| Cache::Ready(Arc::new(v.clone())));
    }
    Ok(hub.keys.status())
}

fn modify(
    store: &Store,
    path: &Path,
    next: Source,
    value: Option<&str>,
    vault: &impl Vault,
    picker: Option<(u64, u64)>,
) -> ResultKey<Value> {
    let (mut current, revision) = {
        let mut hub = store.lock().unwrap();
        if hub.busy()
            || hub.keys.writing
            || picker.is_some_and(|p| p != (hub.folder.generation, hub.keys.revision))
        {
            return Err(CHANGED);
        }
        let current = hub.keys.source.clone().ok_or(STORAGE)?;
        hub.keys.writing = true;
        (current, hub.keys.revision)
    };
    let result = change(path, &mut current, next, value, vault);
    let mut hub = store.lock().unwrap();
    let keys = &mut hub.keys;
    keys.writing = false;
    if keys.revision != revision {
        return Err(CHANGED);
    }
    if result == Err(REMOVED) {
        keys.cache = Cache::Unavailable;
        keys.revision += 1;
    }
    result?;
    keys.revision += 1;
    keys.cache = if current == Source::Keychain {
        Cache::Ready(Arc::new(value.ok_or(FORMAT)?.trim().to_owned()))
    } else {
        Cache::Unchecked
    };
    keys.source = Some(current);
    Ok(keys.status())
}

#[tauri::command]
pub async fn luna_key(
    app: tauri::AppHandle,
    action: String,
    value: Option<String>,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<Store>();
        let next = match action.as_str() {
            "check" | "retry" => return check(&store, action == "retry", &Keychain),
            "save" => Source::Keychain,
            "remove" => Source::Disabled,
            "runtime" => Source::Runtime,
            _ => return Err(STORAGE),
        };
        modify(
            &store,
            &location(&app)?,
            next,
            value.as_deref(),
            &Keychain,
            None,
        )
    })
    .await
    .map_err(|_| STORAGE)?
    .map_err(String::from)
}

#[tauri::command]
pub async fn luna_file(app: tauri::AppHandle, store: State<'_, Store>) -> Result<Value, String> {
    let picker = {
        let hub = store.lock().unwrap();
        if hub.busy() || hub.keys.writing {
            return Err(CHANGED.into());
        }
        (hub.folder.generation, hub.keys.revision)
    };
    let Some(handle) = rfd::AsyncFileDialog::new()
        .set_title("Choose a file containing OPENAI_KEY · ⌘⇧. shows hidden files")
        .pick_file()
        .await
    else {
        return Ok(Value::Null);
    };
    Ok(modify(
        &store,
        &location(&app)?,
        Source::File(handle.path().to_owned()),
        None,
        &Keychain,
        Some(picker),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        os::unix::fs::symlink,
    };

    #[derive(Default)]
    struct Mock {
        key: RefCell<Option<Vec<u8>>>,
        locked: Cell<bool>,
        reads: Cell<usize>,
        fail_commit: RefCell<Option<PathBuf>>,
    }
    impl Vault for Mock {
        fn get(&self) -> ResultKey<Vec<u8>> {
            self.reads.set(self.reads.get() + 1);
            if self.locked.get() {
                return Err(LOCKED);
            }
            self.key.borrow().clone().ok_or(LOCKED)
        }
        fn set(&self, value: &[u8]) -> ResultKey<()> {
            if self.locked.get() {
                return Err(LOCKED);
            }
            self.key.replace(Some(value.to_vec()));
            Ok(())
        }
        fn remove(&self) -> ResultKey<()> {
            if self.locked.get() {
                return Err(LOCKED);
            }
            self.key.take();
            if let Some(store) = self.fail_commit.take() {
                for file in fs::read_dir(store.parent().unwrap()).unwrap() {
                    let path = file.unwrap().path();
                    if path != store {
                        fs::remove_file(path).unwrap();
                    }
                }
            }
            Ok(())
        }
    }

    const FIRST: &str = "sk-synthetic-fixture-first";
    const SECOND: &str = "sk-synthetic-fixture-second";

    fn prepared(path: &Path) -> (Store, Mock) {
        let vault = Mock::default();
        change(
            path,
            &mut Source::Runtime,
            Source::Keychain,
            Some(FIRST),
            &vault,
        )
        .unwrap();
        let store = Store::default();
        assert_eq!(
            initialize(&store, || restore(path))["available"],
            Value::Null
        );
        (store, vault)
    }

    fn start(store: &Store, dir: &Path, assisted: bool) -> Result<Access, String> {
        let mut hub = store.lock().unwrap();
        hub.imported = Some(crate::session::fixture());
        hub.import_id = "v1".into();
        let options = json!({
            "provider":"import","libraryId":"v1","mode":"typed","earlyPack":dir,
            "luna":assisted.then(|| json!({"revision":"v1","tag":"","mode":"typed","provider":"import"}))
        });
        hub.start(serde_json::from_value(options).unwrap())?;
        Ok(hub.active.as_ref().unwrap().access.clone())
    }

    fn stop(store: &Store) {
        store.lock().unwrap().stop();
        for _ in 0..200 {
            if !store.lock().unwrap().busy() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("session did not stop");
    }

    #[test]
    fn one_read_for_five_interviews_and_one_hundred_dispatches() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("path.json");
        let (store, vault) = prepared(&path);
        let local = start(&store, dir.path(), false).unwrap();
        stop(&store);
        assert_eq!(vault.reads.get(), 0);
        let mut sends = 0;
        for _ in 0..5 {
            assert_eq!(check(&store, false, &vault).unwrap()["available"], true);
            let session = start(&store, dir.path(), true).unwrap();
            assert!(local.resolve().is_none());
            for _ in 0..20 {
                luna::dispatch(&session, |key| {
                    assert!(key == FIRST);
                    sends += 1;
                    Ok(Value::Null)
                })
                .unwrap();
            }
            stop(&store);
        }
        assert_eq!((vault.reads.get(), sends), (1, 100));
        let access = store.lock().unwrap().keys.authorize().unwrap();
        store.lock().unwrap().keys.clear();
        assert!(access.resolve().is_none());
        let next = Store::default();
        initialize(&next, || restore(&path));
        check(&next, false, &vault).unwrap();
        assert_eq!(vault.reads.get(), 2);
    }

    #[test]
    fn denial_is_sticky_until_retry_and_writes_revoke_only_on_commit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("path.json");
        let (store, vault) = prepared(&path);
        vault.locked.set(true);
        assert_eq!(check(&store, false, &vault).unwrap()["available"], false);
        vault.locked.set(false);
        assert_eq!(initialize(&store, || panic!())["available"], false);
        assert_eq!(check(&store, false, &vault).unwrap()["available"], false);
        assert!(start(&store, dir.path(), true).is_err());
        let local = start(&store, dir.path(), false).unwrap();
        assert!(luna::dispatch(&local, |_| panic!("unexpected send")).is_err());
        stop(&store);
        assert_eq!(vault.reads.get(), 1);
        assert_eq!(check(&store, true, &vault).unwrap()["available"], true);
        let access = || store.lock().unwrap().keys.authorize();
        let old = access().unwrap();
        let replace = || modify(&store, &path, Source::Keychain, Some(SECOND), &vault, None);
        vault.locked.set(true);
        assert_eq!(replace(), Err(LOCKED));
        assert!(old.resolve().as_deref() == Some(FIRST));
        vault.locked.set(false);
        assert!(!replace().unwrap().to_string().contains("synthetic"));
        assert!(old.resolve().is_none());
        let new = access().unwrap();
        assert!(new.resolve().as_deref() == Some(SECOND));
        vault.fail_commit.replace(Some(path.clone()));
        let remove = || modify(&store, &path, Source::Disabled, None, &vault, None);
        assert_eq!(remove(), Err(REMOVED));
        assert!(new.resolve().is_none() && access().is_none());
        assert_eq!(check(&store, false, &vault).unwrap()["available"], false);
        remove().unwrap();
        assert!(access().is_none());
        assert_eq!(vault.reads.get(), 2);
    }

    #[test]
    fn concurrent_init_and_checks_share_one_prompt_even_during_changes() {
        use std::sync::{
            atomic::{AtomicUsize, Ordering::SeqCst},
            Barrier,
        };
        struct Delayed {
            gate: Barrier,
            reads: AtomicUsize,
        }
        impl Vault for Delayed {
            fn get(&self) -> ResultKey<Vec<u8>> {
                if self.reads.fetch_add(1, SeqCst) == 0 {
                    self.gate.wait();
                    self.gate.wait();
                }
                Ok(FIRST.as_bytes().to_vec())
            }
            fn set(&self, _: &[u8]) -> ResultKey<()> {
                Ok(())
            }
            fn remove(&self) -> ResultKey<()> {
                Ok(())
            }
        }
        for next in [None, Some(Source::Keychain), Some(Source::Disabled)] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("path.json");
            let (store, vault) = prepared(&path);
            let delayed = Delayed {
                gate: Barrier::new(2),
                reads: AtomicUsize::new(0),
            };
            std::thread::scope(|scope| {
                let first = scope.spawn(|| check(&store, false, &delayed));
                delayed.gate.wait();
                assert!(initialize(&store, || panic!())["available"].is_null());
                assert!(start(&store, dir.path(), true).is_err());
                if let Some(source) = next.clone() {
                    modify(&store, &path, source, Some(SECOND), &vault, None).unwrap();
                } else {
                    scope.spawn(|| check(&store, false, &delayed).unwrap());
                }
                delayed.gate.wait();
                first.join().unwrap().unwrap();
            });
            assert_eq!(delayed.reads.load(SeqCst), 1);
            let access = store.lock().unwrap().keys.authorize();
            assert!(
                access.and_then(|a| a.resolve()).as_deref()
                    == match next {
                        None => Some(FIRST),
                        Some(Source::Keychain) => Some(SECOND),
                        _ => None,
                    }
            );
        }
    }

    #[test]
    fn save_seeds_cache_and_reserves_mutation_without_blocking_local() {
        struct Saving<'a>(&'a Store, &'a Path);
        impl Vault for Saving<'_> {
            fn get(&self) -> ResultKey<Vec<u8>> {
                panic!("unexpected readback")
            }
            fn set(&self, _: &[u8]) -> ResultKey<()> {
                assert_eq!(
                    modify(self.0, self.1, Source::Disabled, None, self, None),
                    Err(CHANGED)
                );
                let dir = self.1.parent().unwrap();
                assert!(start(self.0, dir, true).is_err());
                assert!(start(self.0, dir, false).unwrap().resolve().is_none());
                stop(self.0);
                Ok(())
            }
            fn remove(&self) -> ResultKey<()> {
                panic!("unexpected deletion")
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("path.json");
        let store = Store::default();
        initialize(&store, || Source::Runtime);
        let vault = Saving(&store, &path);
        modify(&store, &path, Source::Keychain, Some(FIRST), &vault, None).unwrap();
        assert_eq!(check(&store, false, &vault).unwrap()["available"], true);
        assert!(
            store
                .lock()
                .unwrap()
                .keys
                .authorize()
                .unwrap()
                .resolve()
                .as_deref()
                == Some(FIRST)
        );
    }

    #[test]
    fn legacy_path_and_failed_migration_preserve_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("config/path.json");
        let source = dir.path().join("synthetic.txt");
        let bad = dir.path().join("bad.txt");
        fs::write(&source, "OTHER=no\nOPENAI_KEY=synthetic-secret\n").unwrap();
        let vault = Mock::default();
        let mut current = restore(&store);
        assert!(current == Source::Runtime);
        change(
            &store,
            &mut current,
            Source::File(source.clone()),
            None,
            &vault,
        )
        .unwrap();
        assert_eq!(fs::metadata(&store).unwrap().mode() & 0o777, 0o600);
        assert_eq!(
            fs::read(&store).unwrap(),
            serde_json::to_vec(&source).unwrap()
        );
        assert!(restore(&store) == current);
        assert!(current.resolve().as_deref() == Some("synthetic-secret"));
        assert!(!current.status(None).to_string().contains("synthetic"));
        fs::write(&bad, "OTHER=no").unwrap();
        assert_eq!(
            change(
                &store,
                &mut current,
                Source::File(bad.clone()),
                None,
                &vault
            ),
            Err(INVALID)
        );
        fs::remove_file(&bad).unwrap();
        symlink(&source, &bad).unwrap();
        assert_eq!(
            change(&store, &mut current, Source::File(bad), None, &vault),
            Err(INVALID)
        );
        vault.locked.set(true);
        assert_eq!(
            change(&store, &mut current, Source::Keychain, Some(FIRST), &vault),
            Err(LOCKED)
        );
        assert!(restore(&store) == Source::File(source.clone()));
        vault.locked.set(false);
        change(&store, &mut current, Source::Keychain, Some(FIRST), &vault).unwrap();
        assert!(restore(&store) == Source::Keychain);
        assert_eq!(fs::read_to_string(&store).unwrap(), "\"keychain\"");
        assert!(key(&source).as_deref() == Some("synthetic-secret"));
        assert_eq!(
            current.status(None),
            json!({"source":"keychain","available":null,"runtime":false})
        );
    }

    #[test]
    fn private_preference_errors_do_not_select_runtime_or_touch_vault() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("path.json");
        let vault = Mock::default();
        let mut current = Source::Runtime;
        for data in ["", "invalid", "\"relative\"", "\"keychain\""] {
            fs::write(&store, data).unwrap();
            fs::set_permissions(
                &store,
                fs::Permissions::from_mode(if data.contains("keychain") {
                    0o644
                } else {
                    0o600
                }),
            )
            .unwrap();
            assert!(restore(&store) == Source::Broken);
            assert!(restore(&store).resolve().is_none());
            assert_eq!(
                change(&store, &mut current, Source::Keychain, Some(FIRST), &vault),
                Err(STORAGE)
            );
            assert!(vault.key.borrow().is_none());
        }
        fs::remove_file(&store).unwrap();
        fs::create_dir(&store).unwrap();
        let mut broken = restore(&store);
        assert_eq!(
            change(&store, &mut broken, Source::Keychain, Some(FIRST), &vault),
            Err(STORAGE)
        );
        assert!(vault.key.borrow().is_none());
        assert!(broken == Source::Broken);
    }

    #[test]
    fn deleted_key_with_failed_marker_commit_can_be_removed_again() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("path.json");
        let vault = Mock::default();
        let mut current = restore(&store);
        change(&store, &mut current, Source::Keychain, Some(FIRST), &vault).unwrap();
        vault.fail_commit.replace(Some(store.clone()));
        assert_eq!(
            change(&store, &mut current, Source::Disabled, None, &vault),
            Err(REMOVED)
        );
        assert!(secret(&vault).is_none());
        assert!(restore(&store) == Source::Keychain);
        change(&store, &mut current, Source::Disabled, None, &vault).unwrap();
        assert!(restore(&store) == Source::Disabled);
    }

    #[test]
    fn replace_retry_and_remove_never_fall_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("path.json");
        let vault = Mock::default();
        let mut current = restore(&store);
        change(
            &store,
            &mut current,
            Source::Keychain,
            Some(&format!("  {FIRST}\n")),
            &vault,
        )
        .unwrap();
        for bad in [
            "",
            "sk-short",
            "OPENAI_KEY=sk-synthetic-1234567",
            "sk-synthetic-not a key",
            "sk-synthetic-first\nsecond",
            &"sk-a".repeat(150),
        ] {
            assert_eq!(
                change(&store, &mut current, Source::Keychain, Some(bad), &vault),
                Err(FORMAT)
            );
        }
        vault.locked.set(true);
        assert!(secret(&vault).is_none());
        assert_eq!(
            change(&store, &mut current, Source::Keychain, Some(SECOND), &vault),
            Err(LOCKED)
        );
        assert_eq!(
            change(&store, &mut current, Source::Disabled, None, &vault),
            Err(LOCKED)
        );
        assert!(restore(&store) == Source::Keychain);
        vault.locked.set(false);
        assert!(secret(&vault).as_deref() == Some(FIRST));
        change(&store, &mut current, Source::Keychain, Some(SECOND), &vault).unwrap();
        assert!(secret(&vault).as_deref() == Some(SECOND));
        assert_eq!(
            current.status(Some(true)),
            json!({"source":"keychain","available":true,"runtime":false})
        );
        change(&store, &mut current, Source::Disabled, None, &vault).unwrap();
        assert!(vault.key.borrow().is_none());
        assert!(restore(&store) == Source::Disabled);
        assert!(restore(&store).resolve().is_none());
    }
}
