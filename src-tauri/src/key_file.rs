//! Only a source descriptor crosses back to the WebView.
use crate::{luna, Store};
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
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
            Self::Keychain => secret(&Keychain),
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

pub fn initial(app: &tauri::AppHandle, store: &Store) -> Value {
    let mut hub = store.lock().unwrap();
    if !hub.busy() {
        hub.key_source = location(app).map(|p| restore(&p)).unwrap_or(Source::Broken);
    }
    hub.key_source.status(None)
}

#[tauri::command]
pub async fn luna_key(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    action: String,
    value: Option<String>,
) -> Result<Value, String> {
    let mut hub = store.lock().unwrap();
    if hub.busy() {
        return Err("Stop the session first.".into());
    }
    let next = match action.as_str() {
        "check" if hub.key_source == Source::Keychain => {
            drop(hub);
            return Ok(Source::Keychain.status(Some(secret(&Keychain).is_some())));
        }
        "save" => Source::Keychain,
        "remove" => Source::Disabled,
        "runtime" => Source::Runtime,
        _ => return Err(STORAGE.into()),
    };
    change(
        &location(&app)?,
        &mut hub.key_source,
        next,
        value.as_deref(),
        &Keychain,
    )?;
    Ok(hub.key_source.status(Some(true)))
}

#[tauri::command]
pub async fn luna_file(app: tauri::AppHandle, store: State<'_, Store>) -> Result<Value, String> {
    let (generation, source) = {
        let hub = store.lock().unwrap();
        if hub.busy() {
            return Err("Stop the session first.".into());
        }
        (hub.folder.generation, hub.key_source.clone())
    };
    let Some(handle) = rfd::AsyncFileDialog::new()
        .set_title("Choose a file containing OPENAI_KEY · ⌘⇧. shows hidden files")
        .pick_file()
        .await
    else {
        return Ok(Value::Null);
    };
    let mut hub = store.lock().unwrap();
    if hub.busy() || generation != hub.folder.generation || source != hub.key_source {
        return Err("Session changed.".into());
    }
    change(
        &location(&app)?,
        &mut hub.key_source,
        Source::File(handle.path().to_owned()),
        None,
        &Keychain,
    )?;
    Ok(hub.key_source.status(None))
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
        fail_commit: RefCell<Option<PathBuf>>,
    }
    impl Vault for Mock {
        fn get(&self) -> ResultKey<Vec<u8>> {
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
