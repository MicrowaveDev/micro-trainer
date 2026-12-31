//! Native key file selection. The WebView can ask to choose or forget a
//! file, but cannot provide a path or obtain the selected path or contents.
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
fn restore(store: &Path) -> Option<PathBuf> {
    let path: PathBuf = serde_json::from_str(&read(store, true)?).ok()?;
    path.is_absolute().then_some(path)
}

fn remember(store: &Path, selected: Option<&Path>) -> Result<(), &'static str> {
    let Some(path) = selected else {
        return match fs::remove_file(store) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            _ => Err(STORAGE),
        };
    };
    if key(path).is_none() {
        return Err(INVALID);
    }
    let dir = store.parent().ok_or(STORAGE)?;
    fs::create_dir_all(dir).map_err(|_| STORAGE)?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|_| STORAGE)?;
    file.as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|_| STORAGE)?;
    file.write_all(&serde_json::to_vec(path).map_err(|_| STORAGE)?)
        .map_err(|_| STORAGE)?;
    file.persist(store).map_err(|_| STORAGE)?;
    Ok(())
}

pub fn initial(app: &tauri::AppHandle, store: &Store) -> (bool, bool) {
    let mut hub = store.lock().unwrap();
    let path = location(app).ok().and_then(|p| restore(&p));
    let available = luna::resolve_key(path.as_deref()).is_some();
    let remembered = path.is_some();
    hub.key_file = path;
    (available, remembered)
}

#[tauri::command]
pub async fn luna_file(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    forget: bool,
) -> Result<Value, String> {
    let file = location(&app)?;
    let generation = {
        let hub = store.lock().unwrap();
        if hub.busy() {
            return Err("Stop the session first.".into());
        }
        hub.folder.generation
    };
    let selected = if forget {
        None
    } else {
        let Some(handle) = rfd::AsyncFileDialog::new()
            .set_title("Choose a file containing OPENAI_KEY · ⌘⇧. shows hidden files")
            .pick_file()
            .await
        else {
            return Ok(Value::Null);
        };
        Some(handle.path().to_owned())
    };
    let mut hub = store.lock().unwrap();
    if hub.busy() || generation != hub.folder.generation {
        return Err("Session changed.".into());
    }
    remember(&file, selected.as_deref())?;
    hub.key_file = selected;
    Ok(
        json!({"lunaAvailable":luna::resolve_key(hub.key_file.as_deref()).is_some(),"lunaRemembered":hub.key_file.is_some()}),
    )
}

#[test]
fn remember_only_private_path_and_forget_without_touching_source() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("config/path.json");
    let source = dir.path().join("synthetic.txt");
    let bad = dir.path().join("bad.txt");
    fs::write(&source, "OTHER=no\nOPENAI_KEY=synthetic-secret\n").unwrap();
    remember(&store, Some(&source)).unwrap();
    assert_eq!(fs::metadata(&store).unwrap().mode() & 0o777, 0o600);
    assert_eq!(
        fs::read(&store).unwrap(),
        serde_json::to_vec(&source).unwrap()
    );
    assert_eq!(restore(&store).as_ref(), Some(&source));
    assert_eq!(key(&source).as_deref(), Some("synthetic-secret"));
    fs::write(&bad, "OTHER=no").unwrap();
    assert_eq!(remember(&store, Some(&bad)), Err(INVALID));
    fs::remove_file(&bad).unwrap();
    symlink(&source, &bad).unwrap();
    assert_eq!(remember(&store, Some(&bad)), Err(INVALID));
    assert_eq!(restore(&store).as_ref(), Some(&source));
    fs::set_permissions(&store, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(restore(&store).is_none());
    remember(&store, None).unwrap();
    assert!(!store.exists() && source.exists());
}
