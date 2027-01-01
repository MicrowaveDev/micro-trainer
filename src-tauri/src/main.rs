#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(any(early_live, test))]
mod call_feed;
mod connection;
#[cfg(debug_assertions)]
mod context;
mod display;
#[cfg(early_live)]
mod e5;
#[cfg(early_live)]
mod early;
mod fallback;
mod folder;
mod home;
mod models;
#[cfg(early_live)]
mod prefix;
mod preparation;
#[cfg(early_live)]
mod suggestions;
use models::*;
#[cfg(early_live)]
mod key_file;
#[cfg(early_live)]
mod knowledge;
mod language;
#[cfg(any(early_live, test))]
mod luna;
mod session;
use mt_memora_client::{Card, Client};
use serde_json::{json, Value};
use session::*;
use std::{
    path::PathBuf,
    sync::{atomic::Ordering, Arc, Mutex},
};
use tauri::{Manager, State};
type Store = Mutex<Hub>;
fn demo_requested(args: impl Iterator<Item = std::ffi::OsString>) -> bool {
    args.skip(1).any(|arg| arg == "--demo")
}

#[test]
fn demo_requires_an_exact_argument() {
    let demo = |args: &[&str]| demo_requested(args.iter().map(std::ffi::OsString::from));
    assert!(!demo(&["micro-trainer"]));
    assert!(!demo(&["--demo", "--demo=false", "--demonstrate"]));
    assert!(demo(&["micro-trainer", "--demo"]));
}

#[tauri::command]
fn init(app: tauri::AppHandle, store: State<Store>) -> Value {
    #[cfg(debug_assertions)]
    if let Some(probe) = app.try_state::<ReplayProbe>() {
        return probe.0.clone();
    }
    #[cfg(early_live)]
    let luna_key = key_file::initial(&app, &store);
    #[cfg(not(early_live))]
    let luna_key = Value::Null;
    let folder = connection::location(&app)
        .and_then(|file| store.lock().unwrap().restore_folder(&file))
        .unwrap_or_else(
            |_| json!({"error":"Cannot reopen interview folder. Disconnect or choose a folder."}),
        );
    let home = app.path().home_dir().ok().filter(|p| p.is_absolute());
    #[cfg(early_live)]
    let knowledge = {
        let mut hub = store.lock().unwrap();
        hub.knowledge.standard = home
            .as_deref()
            .and_then(|p| home::base(p).ok())
            .map(|p| p.join("knowledge"));
        hub.restore_knowledge(
            connection::location(&app)
                .ok()
                .map(|p| p.with_file_name("knowledge-folder.json")),
        )
    };
    #[cfg(not(early_live))]
    let knowledge = Value::Null;
    let root = home
        .as_deref()
        .and_then(|p| home::base(p).ok())
        .map(|p| p.join("records"));
    let old_home = home.map(|p| p.join("MicroTrainer-recordings"));
    let legacy_root = app
        .path()
        .document_dir()
        .ok()
        .map(|p| p.join("Micro Trainer/Interviews"));
    json!({
        "root":root,"legacyRoot":legacy_root,"oldHome":old_home,
        "folder":folder,"folderSupported":cfg!(unix),
        "cards":*fixture().cards,
        "speech":cfg!(feature="whisper-cpu"),
        "earlyAvailable":cfg!(early_live),
        "lunaKey":luna_key,"knowledge":knowledge,
        "demo":demo_requested(std::env::args_os())
    })
}
#[tauri::command]
fn recover(
    store: State<Store>,
    root: PathBuf,
    current_root: PathBuf,
) -> Result<Vec<(PathBuf, String)>, String> {
    let mut hub = store.lock().unwrap();
    // Recovery may still target a pre-upgrade archive. Guard the current destination.
    hub.folder.recording_root = Some(current_root);
    home::records(&root, false)?;
    hub.folder.separate(&root)?;
    mt_archive::recover(&root).map_err(|e| e.to_string())
}
#[tauri::command]
async fn choose_path(folder: bool) -> Result<Option<String>, String> {
    let dialog = rfd::AsyncFileDialog::new();
    let selection = if folder {
        dialog.pick_folder().await
    } else {
        dialog.add_filter("GGML model", &["bin"]).pick_file().await
    };
    selection
        .map(|file| {
            file.path()
                .to_str()
                .map(str::to_owned)
                .ok_or_else(|| "Choose a path with valid Unicode characters.".to_owned())
        })
        .transpose()
}
#[tauri::command]
fn devices() -> Result<Vec<String>, String> {
    mt_audio::microphones()
}
#[tauri::command]
fn pin(window: tauri::Window, on: bool) -> Result<(), String> {
    window.set_always_on_top(on).map_err(|e| e.to_string())
}
fn local_library(data: &str) -> Result<Library, String> {
    let cards: Vec<Card> = serde_json::from_str(data).map_err(|_| "Invalid card JSON")?;
    if cards.is_empty() {
        return Err("Add at least one card".into());
    }
    let mut seen = std::collections::HashSet::new();
    if cards.iter().any(|c| {
        c.document_key.is_empty()
            || c.block_key.is_empty()
            || c.question.trim().is_empty()
            || !seen.insert((&c.document_key, &c.block_key))
    }) {
        return Err("Missing or duplicate card keys".into());
    }
    Ok(Library {
        cards: Arc::new(cards),
        client: None,
    })
}

#[test]
fn validate_local_cards_before_replacing() {
    let card = r#"{"documentKey":"guide","blockKey":"1","question":"Why?","answer":"Because","tags":["practice"]}"#;
    let valid = format!("[{card}]");
    let store = Store::default();
    commit_library(&store, local_library(&valid), 0, false).unwrap();
    let old_id = store.lock().unwrap().import_id.clone();
    commit_library(&store, local_library(&valid), 0, false).unwrap();
    let mut hub = store.lock().unwrap();
    assert_ne!(old_id, hub.import_id);
    assert!(hub
        .start(
            serde_json::from_value(json!({"mode":"typed","provider":"import","libraryId":old_id}))
                .unwrap()
        )
        .is_err());
    drop(hub);
    for invalid in ["[]", "bad", &format!("[{card},{card}]")] {
        assert!(commit_library(&store, local_library(invalid), 0, false).is_err());
        let hub = store.lock().unwrap();
        let cards = &hub.imported.as_ref().unwrap().cards;
        assert_eq!(cards[0].tags[0], "practice");
        assert_eq!(
            mt_memora_client::local_search("Why?", "practice", cards)[0].answer,
            "Because"
        );
    }
}

#[tauri::command]
async fn load(
    store: State<'_, Store>,
    origin: String,
    password: String,
    token: String,
    import: Option<String>,
) -> Result<serde_json::Value, String> {
    let search = import.is_none() && !token.trim().is_empty();
    let generation = {
        let mut hub = store.lock().unwrap();
        if hub.busy() {
            return Err("Session active".into());
        }
        if hub.folder.active {
            return Err("Leave Interview folder first".into());
        }
        hub.folder.generation += 1;
        if import.is_none() {
            hub.memora = None;
            hub.memora_id.clear();
            hub.search_enabled = false;
        }
        hub.folder.generation
    };
    let lib = tauri::async_runtime::spawn_blocking(move || -> Result<Library, String> {
        if let Some(data) = import {
            return local_library(&data);
        }
        let client = Client::login(&origin, &password, &token).map_err(|e| e.to_string())?;
        let cards = client.library().map_err(|e| e.to_string())?;
        Ok(Library {
            client: Some(client),
            cards: Arc::new(cards),
        })
    })
    .await
    .map_err(|_| "Loading failed")?;
    commit_library(&store, lib, generation, search)
}

fn commit_library(
    store: &Store,
    result: Result<Library, String>,
    generation: u64,
    search: bool,
) -> Result<serde_json::Value, String> {
    let lib = result?;
    let cards = (*lib.cards).clone();
    let mut hub = store.lock().unwrap();
    if hub.busy() {
        return Err("Session active".into());
    }
    if hub.folder.active || generation != hub.folder.generation {
        return Err("Library changed".into());
    }
    let id = uuid::Uuid::new_v4().to_string();
    if lib.client.is_some() {
        hub.memora = Some(lib);
        hub.memora_id = id.clone();
        hub.search_enabled = search;
    } else {
        #[cfg(early_live)]
        hub.knowledge.revoke();
        hub.imported = Some(lib);
        hub.import_id = id.clone();
    }
    Ok(json!({"cards":cards,"id":id,"search":search}))
}
#[tauri::command]
async fn local_styles(
    store: State<'_, Store>,
    model: String,
    text: String,
    language: String,
) -> Result<Value, String> {
    if store.lock().unwrap().folder.active {
        return Err("AI assistance is off for local interviews".into());
    }
    tauri::async_runtime::spawn_blocking(move || mt_translation::styles(&model, &text, &language))
        .await
        .map_err(|_| "Local generation failed")?
}

#[tauri::command]
fn start(
    app: tauri::AppHandle,
    store: State<Store>,
    mut options: Options,
) -> Result<String, String> {
    #[cfg(early_live)]
    let installer = app.state::<suggestions::Setup>();
    #[cfg(early_live)]
    let _guard = installer.idle()?;
    if options.review {
        options.review_home = app.path().home_dir().ok();
    }
    store.lock().unwrap().start(options)
}
#[tauri::command]
fn snapshot(store: State<Store>) -> Value {
    store
        .lock()
        .unwrap()
        .active
        .as_ref()
        .map(|h| h.snapshot.lock().unwrap().clone())
        .unwrap_or_default()
}
#[tauri::command]
fn control(
    _app: tauri::AppHandle,
    store: State<Store>,
    session: String,
    action: String,
    data: Value,
) -> Result<(), String> {
    let hub = store.lock().unwrap();
    let h = hub
        .active
        .as_ref()
        .filter(|h| h.id == session)
        .ok_or("Session expired")?;
    let cmd = match action.as_str() {
        "stop" => {
            hub.stop();
            return Ok(());
        }
        "ask" => Command::Ask(
            data.as_str()
                .unwrap_or_default()
                .trim()
                .chars()
                .take(2000)
                .collect(),
        ),
        #[cfg(debug_assertions)]
        "probeView" => {
            if let Some(p) = _app.try_state::<ReplayProbe>().and_then(|r| r.1.clone()) {
                p.emit(json!({"event":"view","data":data}));
                return Ok(());
            }
            return Err("No replay probe".into());
        }
        "generatedShown" if !h.stop.requested() => Command::GeneratedShown(
            serde_json::from_value(data).map_err(|_| "Invalid generated display event")?,
        ),
        "shown" => {
            #[cfg(debug_assertions)]
            if let Some(p) = _app.try_state::<ReplayProbe>().and_then(|r| r.1.clone()) {
                p.emit(json!({"event":"shown","data":data}));
            }
            // Earlier acknowledgements still drain during finalization.
            if h.stop.requested() {
                return Ok(());
            }
            Command::shown(data)?
        }
        "retryTranslation" if !h.stop.requested() => {
            let attempt = data["attempt"].as_u64().ok_or("Missing attempt")?;
            Command::RetryTranslation(
                serde_json::from_value(data).map_err(|_| "Invalid translation request")?,
                attempt,
            )
        }
        "cancelRepair" if h.snapshot.lock().unwrap()["repair"] == "Running" => {
            hub.cancel_repair();
            return Ok(());
        }
        "open" => {
            let s = h.snapshot.lock().unwrap();
            if !matches!(s["status"].as_str(), Some("Saved" | "Partial")) {
                return Err("Archive unavailable".into());
            }
            return open_directory(std::path::Path::new(s["path"].as_str().ok_or("No path")?));
        }
        _ => return Err("Unknown command".into()),
    };
    h.commands.send(cmd).map_err(|_| "Session ended".into())
}
fn open_directory(path: &std::path::Path) -> Result<(), String> {
    let bin = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(bin)
        .env_remove("OPENAI_KEY")
        .env_remove("MT_LUNA_ENV_FILE")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn open_review(app: tauri::AppHandle, store: State<Store>, current: bool) -> Result<(), String> {
    let home = app.path().home_dir().map_err(|_| "Home unavailable")?;
    let mut path = home::base(&home)?.join("review");
    if current {
        let hub = store.lock().unwrap();
        let handle = hub.active.as_ref().ok_or("Session expired")?;
        if handle.snapshot.lock().unwrap()["review"]["status"] != "saved" {
            return Err("Review unavailable".into());
        }
        path.push(&handle.id);
    }
    if !home::directory(&path, false)? {
        return Err("No review folder found".into());
    }
    open_directory(&path)
}
#[tauri::command]
fn open_models(app: tauri::AppHandle) -> Result<(), String> {
    open_directory(&home::models(&app)?)
}
fn main() {
    tauri::Builder::default()
        .manage(Store::default())
        .manage(Installer::default())
        .setup(|_app| {
            #[cfg(early_live)]
            _app.manage(suggestions::Setup::default());
            #[cfg(debug_assertions)]
            if std::env::args().nth(1).as_deref() == Some("--synthetic-replay") {
                if let Err(error) = probe(_app) {
                    eprintln!("Replay setup failed: {error}");
                    _app.handle().exit(1);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            init,
            open_models,
            open_review,
            connection::interview_folder,
            #[cfg(early_live)]
            knowledge::knowledge,
            #[cfg(early_live)]
            key_file::luna_file,
            #[cfg(early_live)]
            key_file::luna_key,
            speech_files,
            install_speech,
            #[cfg(early_live)]
            suggestions::suggestion_files,
            #[cfg(early_live)]
            suggestions::install_suggestions,
            #[cfg(early_live)]
            suggestions::cancel_suggestions,
            #[cfg(early_live)]
            suggestions::remove_suggestions,
            cancel_speech,
            forget_speech,
            recover,
            devices,
            choose_path,
            pin,
            load,
            local_styles,
            start,
            snapshot,
            control
        ])
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                let store = w.state::<Store>();
                let hub = store.lock().unwrap();
                if hub.busy() {
                    api.prevent_close();
                    hub.cancel_repair();
                    hub.stop();
                    let done = hub.active.as_ref().unwrap().done.clone();
                    let window = w.clone();
                    std::thread::spawn(move || {
                        while !done.load(Ordering::SeqCst) {
                            std::thread::sleep(std::time::Duration::from_millis(30))
                        }
                        let _ = window.destroy();
                    });
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("Desktop startup failed")
        .run(|_app, _event| {
            #[cfg(early_live)]
            if matches!(_event, tauri::RunEvent::Exit) {
                let hub = _app.state::<Store>();
                let mut hub = hub.lock().unwrap();
                hub.keys.clear();
                if let Some(handle) = &hub.active {
                    handle.runtime.lock().unwrap().take();
                };
            }
        })
}

// Debug-only integration probe. Neither device capture nor real credentials are accepted.
#[cfg(debug_assertions)]
struct ReplayProbe(Value, Option<context::Probe>);
#[cfg(debug_assertions)]
fn probe(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(2);
    let dir = PathBuf::from(args.next().ok_or("Missing fixture directory")?).canonicalize()?;
    let root = dir.join("runs");
    let model = dir.join(args.next().ok_or("Missing model")?);
    let mut lib = fixture();
    let mut experiment = None;
    if let Some(origin) = args.next() {
        if matches!(origin.as_str(), "--baseline" | "--selector") {
            use std::io::IsTerminal;
            if std::io::stdout().is_terminal()
                || std::io::stdin().is_terminal()
                || std::env::var("MT_REPLAY_PIPE").as_deref() != Ok("1")
            {
                return Err("Use the offline replay runner".into());
            }
            let cards: Vec<Card> =
                serde_json::from_reader(std::fs::File::open(dir.join("cards.json"))?)?;
            let mut keys = std::collections::HashSet::new();
            if cards.len() < 5
                || cards.iter().any(|c| {
                    c.question.trim().is_empty()
                        || c.answer.trim().is_empty()
                        || !keys.insert((&c.document_key, &c.block_key))
                })
            {
                return Err("Invalid replay cards".into());
            }
            lib.cards = Arc::new(cards);
            experiment = Some(context::Probe::new(origin == "--selector"));
        } else {
            if !origin.starts_with("https://127.0.0.1:") {
                return Err("Expected loopback".into());
            }
            let credentials: Value = serde_json::from_reader(std::io::stdin())?;
            let client = Client::login_with_ca(
                &origin,
                credentials["password"].as_str().unwrap(),
                credentials["search"].as_str().unwrap(),
                &std::fs::read("ca.pem")?,
            )?;
            let cards = client.library()?;
            if cards.len() != 52 {
                return Err("Expected isolated corpus".into());
            }
            lib = Library {
                cards: Arc::new(cards),
                client: Some(client),
            }
        }
    }
    let provider = if experiment.is_some() {
        "import"
    } else if lib.client.is_some() {
        "connected"
    } else {
        "fixture"
    };
    let store = app.state::<Store>();
    let mut hub = store.lock().unwrap();
    let cards = lib.cards.clone();
    if lib.client.is_some() {
        hub.memora = Some(lib);
        hub.search_enabled = true;
    } else {
        hub.imported = Some(lib);
    }
    let mut opts: Options = serde_json::from_value(
        json!({"mode":"replay","replay":dir.join("replay"),"root":root,"provider":provider,"allow":true,"model":model,"silero":dir.join("silero.bin")}),
    )?;
    opts.measure = true;
    opts.language = std::env::var("MT_TEST_LANGUAGE").unwrap_or_else(|_| "en".into());
    opts.probe = experiment.clone();
    if experiment.is_none() {
        opts.translator = std::env::var("MT_TEST_TRANSLATOR").unwrap_or_default();
    }
    if let Some(window) = app.get_webview_window("main") {
        window.set_always_on_top(true)?;
        if experiment.is_some() {
            window.show()?;
            window.set_focus()?;
        }
    }
    let id = hub.start(opts)?;
    if let Some(p) = &experiment {
        p.listen(hub.active.as_ref().unwrap().commands.clone());
    }
    app.manage(ReplayProbe(
        json!({"root":root,"cards":*cards,"speech":true,"probe":id,"measureView":experiment.is_some(),"provider":provider}),
        experiment,
    ));
    let h = hub.active.as_ref().unwrap();
    let done = h.done.clone();
    let state = h.snapshot.clone();
    let app = app.handle().clone();
    std::thread::spawn(move || {
        while !done.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(100))
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        let s = state.lock().unwrap();
        for t in s["turns"].as_array().unwrap() {
            println!(
                "Result {} {} {} {}",
                t["turnId"], t["language"], t["result"], t["resolvedMs"]
            );
        }
        println!("Replay {} {}", s["status"], s["path"]);
        app.exit(if s["status"] == "Saved" { 0 } else { 1 });
    });
    Ok(())
}
