use crate::{
    folder::{Grant, UNAVAILABLE},
    session::{Hub, Library},
    Store,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tauri::{Manager, State};

#[derive(Default)]
pub struct Connection {
    pub(crate) grant: Option<Grant>,
    // Keep preparation cards separate from imports and Memora.
    pub library: Option<Library>,
    pub(crate) saved: bool,
    pub(crate) recording_root: Option<PathBuf>,
    save_on_selection: bool,
    pub active: bool,
    pub stale: bool,
    pub revision: String,
    pub generation: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, tag = "action")]
pub enum Action {
    Open,
    Choose,
    Discover {},
    Standard {},
    Catalog,
    Select {
        key: String,
        token: String,
        tag: String,
    },
    Refresh,
    Remember {
        enabled: bool,
    },
    Disconnect,
    Leave,
}

pub fn location(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_local_data_dir()
        .map_err(|_| "App storage unavailable")?
        .join("interview-folder.json"))
}

impl Connection {
    pub fn separate(&self, path: &Path) -> Result<(), String> {
        if self.grant.as_ref().is_some_and(|g| g.overlaps(path)) {
            return Err("Choose separate interview and recording folders.".into());
        }
        Ok(())
    }
    pub fn validate(&self, lib: &Library, stale: bool) -> Result<(), String> {
        if !self.active || self.stale != stale || lib.client.is_some() {
            return Err("Review the interview before starting.".into());
        }
        let grant = self.grant.as_ref().ok_or(UNAVAILABLE)?;
        let current = grant.list().and_then(|keys| {
            if !grant
                .selected
                .as_ref()
                .is_some_and(|key| keys.contains(key))
            {
                return Err(UNAVAILABLE);
            }
            grant.cards()
        });
        match current {
            Ok(cards) if !stale && cards == *lib.cards => Ok(()),
            Err(_) if stale => Ok(()),
            _ => Err("Interview changed. Reload and review before starting.".into()),
        }
    }
}

impl Hub {
    pub fn restore_folder(&mut self, store: &Path) -> Result<Value, String> {
        if self.busy() || self.folder.generation != 0 {
            return Err("Library already in use".into());
        }
        self.folder.generation += 1;
        let restored = Grant::restore(store).inspect_err(|_| {
            self.folder.active = true;
            self.folder.saved = true;
        })?;
        if let Some(grant) = restored {
            if grant.indexing.is_none() {
                self.folder.active = true;
                self.folder.saved = true;
                return Ok(
                    json!({"error":"Choose your folder again to allow local metadata indexing, or disconnect."}),
                );
            }
            self.folder.grant = Some(grant);
            self.folder.saved = true;
            return self.change_folder(store, Action::Open, None);
        }
        Ok(Value::Null)
    }

    pub(crate) fn change_folder(
        &mut self,
        store: &Path,
        request: Action,
        chosen: Option<PathBuf>,
    ) -> Result<Value, String> {
        if self.busy() {
            return Err("Session active".into());
        }
        let state = &mut self.folder;
        let standard = || {
            if state.saved || state.grant.is_some() {
                return Err(UNAVAILABLE);
            }
            let grant = Grant::standard(chosen.as_deref().ok_or(UNAVAILABLE)?)?;
            if state
                .recording_root
                .as_ref()
                .is_some_and(|p| grant.overlaps(p))
            {
                return Err("Choose separate interview and recording folders.");
            }
            Ok(grant)
        };
        if matches!(request, Action::Discover {}) {
            // Existence only. Do not list entries or persist access.
            return Ok(json!(standard().is_ok()));
        }
        if matches!(request, Action::Catalog) {
            return match &state.grant {
                Some(grant) => Ok(json!(grant.catalog()?)),
                None => Ok(Value::Null),
            };
        }
        #[cfg(early_live)]
        let previous = state
            .library
            .clone()
            .filter(|_| self.knowledge.authorized());
        #[cfg(not(early_live))]
        let previous: Option<Library> = None;
        state.generation += 1;
        if !state.active
            && !matches!(
                request,
                Action::Open | Action::Select { .. } | Action::Choose | Action::Standard {}
            )
        {
            return Err("Open Interview folder first".into());
        }
        match request {
            Action::Leave | Action::Disconnect => {
                if matches!(request, Action::Disconnect) {
                    Grant::forget(store)?;
                    state.saved = false;
                    state.grant = None;
                    state.save_on_selection = false;
                }
                state.active = matches!(request, Action::Disconnect);
                state.stale = false;
                state.library = None;
                state.revision.clear();
                #[cfg(early_live)]
                self.knowledge.revoke();
                return Ok(Value::Null);
            }
            Action::Open => {
                if state.saved && state.grant.is_none() {
                    state.active = true;
                    return Ok(
                        json!({"error":"Choose your folder again to allow local metadata indexing, or disconnect."}),
                    );
                }
                state.active = true;
            }
            Action::Choose | Action::Standard {} => {
                let automatic = matches!(request, Action::Standard {});
                let grant = if automatic {
                    standard()?
                } else {
                    Grant::new(chosen.ok_or(UNAVAILABLE)?)?
                };
                grant.list()?;
                // Connecting from the topic menu keeps the current source until selection.
                if state.saved {
                    Grant::forget(store)?
                }
                state.saved = false;
                state.save_on_selection = automatic;
                state.grant = Some(grant);
                state.library = None;
            }
            Action::Remember { enabled } => {
                let grant = state.grant.as_ref().ok_or(UNAVAILABLE)?;
                if enabled {
                    grant.save(store)?
                } else {
                    Grant::forget(store)?
                }
                state.saved = enabled;
                state.save_on_selection = false;
            }
            Action::Catalog | Action::Discover {} => unreachable!(),
            Action::Select { .. } | Action::Refresh => {}
        }
        let Some(grant) = &state.grant else {
            if matches!(request, Action::Select { .. }) {
                return Err(UNAVAILABLE.into());
            }
            return Ok(Value::Null);
        };
        let mut next = grant.clone();
        let switching = matches!(request, Action::Select { .. });
        if let Action::Select { key, tag, .. } = &request {
            next.topic = Some(tag.clone());
            next.selected = Some(key.clone());
        }
        let result = next.list().and_then(|keys| {
            if let Some(key) = &next.selected {
                if !keys.contains(key) {
                    return Err(UNAVAILABLE);
                }
                let cards = match &request {
                    Action::Select { token, tag, .. } => next.select(token, tag)?,
                    _ => next.cards()?,
                };
                if switching && (state.saved || state.save_on_selection) {
                    next.save(store)?;
                    state.saved = true;
                    state.save_on_selection = false;
                }
                state.library = Some(Library {
                    client: None,
                    cards: cards.into(),
                });
            }
            Ok(())
        });
        if switching {
            // Failed switches leave both the selected name and the cards intact.
            result?;
            state.active = true;
            state.grant = Some(next);
        }
        let grant = state.grant.as_ref().unwrap();
        state.stale = result.is_err() && state.library.is_some();
        // Start refreshes. Preserve an active grant only for an identical read.
        if !matches!(request, Action::Refresh)
            || state.stale
            || state.revision.is_empty()
            || !matches!((&previous,&state.library),(Some(a),Some(b)) if a.cards==b.cards)
        {
            state.revision = uuid::Uuid::new_v4().to_string();
            #[cfg(early_live)]
            self.knowledge.revoke();
        }
        let topic = grant.topic.as_deref().filter(|tag| {
            state.library.as_ref().is_some_and(|lib| {
                tag.is_empty()
                    || lib
                        .cards
                        .iter()
                        .any(|card| card.tags.iter().any(|t| t == tag))
            })
        });
        Ok(
            json!({"topic":topic,"saveOnSelection":state.save_on_selection,"label":grant.label(),"catalog":grant.catalog().ok(),"selected":grant.selected,
            "saved":state.saved,"error":result.err(),"stale":state.stale,
            "revision":state.revision,"cards":state.library.as_ref().map(|lib|&*lib.cards)}),
        )
    }
}

#[tauri::command]
pub async fn interview_folder(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    request: Action,
) -> Result<Value, String> {
    let file = location(&app)?;
    let generation = {
        let hub = store.lock().unwrap();
        if hub.busy() {
            return Err("Session active".into());
        }
        hub.folder.generation
    };
    let mut chosen = None;
    if matches!(request, Action::Discover {} | Action::Standard {}) {
        chosen = app.path().home_dir().ok();
    } else if matches!(request, Action::Choose) {
        let Some(dir) = rfd::AsyncFileDialog::new().pick_folder().await else {
            return Ok(json!({"cancelled":true}));
        };
        chosen = Some(dir.path().to_owned());
    }
    let mut hub = store.lock().unwrap();
    if generation != hub.folder.generation {
        return Err("Library changed".into());
    }
    hub.change_folder(&file, request, chosen)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{Duration, Instant},
    };
    #[test]
    fn catalog_is_scoped_bounded_and_independent() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("prep");
        fs::create_dir(&data).unwrap();
        let store = temp.path().join("saved");
        let key = "2026-01-01-one";
        let meta = data.join(format!("{key}.memora.json"));
        let extra = data.join(format!("{key}.trainer.json"));
        let md = data.join(format!("{key}.md"));
        let original = r#"{"company":"old","role":"dev","topics":{"Secret":["cache","cache"]}}"#;
        fs::write(&meta, original).unwrap();
        fs::write(&extra, r#"{"company":"new"}"#).unwrap();
        fs::write(&md, [255]).unwrap(); // Catalog must not decode Markdown.
        for (i, bad) in [
            r##"{"role":"a","topics":{"Q":["#ROLE/foo"]}}"##,
            r#"{"role":"a","topics":{"Q":[],"Q":[]}}"#,
            "bad",
        ]
        .iter()
        .enumerate()
        {
            fs::write(data.join(format!("2026-01-02-bad{i}.md")), "").unwrap();
            fs::write(data.join(format!("2026-01-02-bad{i}.memora.json")), bad).unwrap();
        }
        let mut hub = Hub::default();
        let choose = |hub: &mut Hub| {
            hub.change_folder(&store, Action::Choose, Some(data.clone()))
                .unwrap()
        };
        let change = |hub: &mut Hub, a| hub.change_folder(&store, a, None);
        let catalog = choose(&mut hub)["catalog"].clone();
        assert_eq!(catalog["skipped"], 3);
        assert_eq!(
            catalog["entries"][0]["tags"],
            json!([
                "company:new",
                "role:dev",
                format!("interview:{key}"),
                "cache"
            ])
        );
        assert!(!catalog.to_string().contains("Secret"));
        let old = selection(&hub, key, "cache");
        fs::write(&md, "### 1. Secret\nAnswer").unwrap();
        choose(&mut hub);
        assert!(change(&mut hub, old).is_err());
        assert!(!hub.folder.active);
        let old = selection(&hub, key, "cache");
        fs::write(&meta, original.replace("cache", "different")).unwrap();
        assert!(change(&mut hub, old).is_err());
        let missing = selection(&hub, key, "cache");
        assert!(change(&mut hub, missing).is_err());
        let valid = selection(&hub, key, "different");
        change(&mut hub, valid).unwrap();
        #[cfg(early_live)]
        {
            let scope = crate::session::Grant {
                provider: "folder".into(),
                mode: "typed".into(),
                revision: hub.folder.revision.clone(),
                tag: "different".into(),
            };
            let token = crate::knowledge::allow_example(&mut hub, scope.clone());
            change(&mut hub, Action::Refresh).unwrap();
            assert_eq!(hub.folder.revision, scope.revision);
            assert!(hub
                .knowledge
                .snapshot(Some(&token), Some(&scope))
                .unwrap()
                .is_some());
            fs::write(&md, "### 1. Secret\nRevised answer").unwrap();
            change(&mut hub, Action::Refresh).unwrap();
            assert_ne!(hub.folder.revision, scope.revision);
            assert!(hub.knowledge.snapshot(Some(&token), Some(&scope)).is_err());
        }
        let revision = hub.folder.revision.clone();
        let pick = selection(&hub, key, "different");
        fs::remove_file(&meta).unwrap();
        assert!(change(&mut hub, pick).is_err());
        assert_eq!(hub.folder.revision, revision);
        assert_eq!(
            change(&mut hub, Action::Catalog).unwrap()["entries"],
            json!([])
        );
        fs::write(&meta, vec![b'a'; 1024 * 1024 + 1]).unwrap();
        assert_eq!(change(&mut hub, Action::Catalog).unwrap()["skipped"], 4);
        fs::write(&meta, original).unwrap();
        fs::remove_file(&extra).unwrap();
        std::os::unix::fs::symlink(&meta, &extra).unwrap();
        assert_eq!(change(&mut hub, Action::Catalog).unwrap()["skipped"], 4);
        fs::remove_file(&extra).unwrap();
        let pick = selection(&hub, key, "cache");
        change(&mut hub, Action::Disconnect).unwrap();
        assert!(change(&mut hub, pick).is_err());
        assert!(change(&mut hub, Action::Catalog).unwrap().is_null());
        let mut legacy = Grant::new(data).unwrap();
        legacy.indexing = None;
        legacy.selected = Some(key.into());
        legacy.save(&store).unwrap();
        let mut fresh = Hub::default();
        assert!(fresh.restore_folder(&store).unwrap()["error"].is_string());
        assert!(change(&mut fresh, Action::Catalog).unwrap().is_null());
        change(&mut fresh, Action::Disconnect).unwrap();
        assert!(!store.exists());
    }
    fn selection(hub: &Hub, key: &str, tag: &str) -> Action {
        let catalog = hub.folder.grant.as_ref().unwrap().catalog().unwrap();
        let token = catalog
            .entries
            .into_iter()
            .find(|e| e.key == key)
            .unwrap()
            .token;
        Action::Select {
            key: key.into(),
            tag: tag.into(),
            token,
        }
    }
    #[test]
    fn standard_is_opt_in_pinned_and_remembers_only_after_selection() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let store = home.join("saved");
        let base = home.join("MicroTrainer");
        let data = base.join("interviews");
        let mut hub = Hub::default();
        let call = |hub: &mut Hub, action| hub.change_folder(&store, action, Some(home.clone()));
        assert!(serde_json::from_value::<Action>(json!({"action":"standard","path":"/"})).is_err());
        assert_eq!(call(&mut hub, Action::Discover {}).unwrap(), false);
        assert!(!base.exists());
        fs::create_dir_all(home.join("other/interviews")).unwrap();
        std::os::unix::fs::symlink(home.join("other"), &base).unwrap();
        assert!(call(&mut hub, Action::Standard {}).is_err());
        fs::remove_file(&base).unwrap();
        fs::create_dir(&base).unwrap();
        std::os::unix::fs::symlink(home.join("other"), &data).unwrap();
        assert!(call(&mut hub, Action::Standard {}).is_err());
        fs::remove_file(&data).unwrap();
        fs::create_dir(&data).unwrap();
        assert!(Grant::standard(Path::new(".")).is_err());
        assert!(Grant::standard(&base.join("..")).is_err());
        hub.folder.recording_root = Some(data.join("records"));
        assert!(call(&mut hub, Action::Standard {}).is_err());
        hub.folder.recording_root = Some(base.join("records"));
        assert_eq!(call(&mut hub, Action::Discover {}).unwrap(), true);
        assert!(hub.folder.grant.is_none());
        let key = "2024-02-29-demo";
        let file = data.join(format!("{key}.json"));
        let raw = include_str!("../../contracts/interviews/2024-02-29-demo.json");
        fs::write(&file, raw).unwrap();
        call(&mut hub, Action::Standard {}).unwrap();
        assert!(!hub.folder.active && !store.exists());
        assert!(Hub::default().restore_folder(&store).unwrap().is_null());
        let bad = selection(&hub, key, "missing");
        assert!(call(&mut hub, bad).is_err());
        assert!(!store.exists());
        fs::create_dir(&store).unwrap();
        let pick = selection(&hub, key, "queues");
        assert!(call(&mut hub, pick).is_err());
        assert!(!hub.folder.active && hub.folder.library.is_none());
        fs::remove_dir(&store).unwrap();
        let pick = selection(&hub, key, "queues");
        assert_eq!(call(&mut hub, pick).unwrap()["saved"], true);
        let mut fresh = Hub::default();
        assert_eq!(fresh.restore_folder(&store).unwrap()["topic"], "queues");
        assert!(call(&mut fresh, Action::Standard {}).is_err());
        fs::write(&file, raw.replace("queues", "new")).unwrap();
        assert!(Hub::default().restore_folder(&store).unwrap()["topic"].is_null());
        call(&mut fresh, Action::Remember { enabled: false }).unwrap();
        let pick = selection(&fresh, key, "new");
        assert_eq!(call(&mut fresh, pick).unwrap()["saved"], false);
        assert!(!store.exists());
        call(&mut fresh, Action::Remember { enabled: true }).unwrap();
        call(&mut fresh, Action::Disconnect).unwrap();
        assert!(fresh.folder.grant.is_none() && !store.exists());
        assert!(Hub::default().restore_folder(&store).unwrap().is_null());
    }
    #[test]
    fn json_refresh_requires_review_after_edit() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("prep");
        fs::create_dir(&data).unwrap();
        let store = temp.path().join("saved");
        let key = "2024-02-29-demo";
        let file = data.join(format!("{key}.json"));
        let raw = include_str!("../../contracts/interviews/2024-02-29-demo.json");
        fs::write(&file, raw).unwrap();
        let mut hub = Hub::default();
        let change = |hub: &mut Hub, action| hub.change_folder(&store, action, None);
        let catalog = hub
            .change_folder(&store, Action::Choose, Some(data))
            .unwrap();
        assert!(!catalog.to_string().contains("Absorb bursts"));
        let pick = selection(&hub, key, "queues");
        change(&mut hub, pick).unwrap();
        let old = hub.folder.library.clone().unwrap();
        let revision = hub.folder.revision.clone();
        #[cfg(early_live)]
        let scope = crate::session::Grant {
            provider: "folder".into(),
            mode: "typed".into(),
            revision: revision.clone(),
            tag: "queues".into(),
        };
        #[cfg(early_live)]
        let token = crate::knowledge::allow_example(&mut hub, scope.clone());
        fs::write(&file, raw.replace("Bound the backlog.", "Changed")).unwrap();
        assert!(hub.folder.validate(&old, false).is_err());
        change(&mut hub, Action::Refresh).unwrap();
        assert_ne!(revision, hub.folder.revision);
        #[cfg(early_live)]
        assert!(hub.knowledge.snapshot(Some(&token), Some(&scope)).is_err());
        assert_eq!(
            hub.folder.library.as_ref().unwrap().cards[0]
                .senior
                .as_deref(),
            Some("Changed")
        );
        fs::write(&file, "{}").unwrap();
        assert_eq!(change(&mut hub, Action::Refresh).unwrap()["stale"], true);
        assert!(hub.folder.validate(&old, false).is_err());
    }
    #[test]
    fn local_session_is_bound_to_the_reviewed_selection() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("preparations");
        fs::create_dir(&data).unwrap();
        let store = dir.path().join("saved");
        let key = "2025-01-01-one";
        let other = "2025-01-02-two";
        for id in [key, other] {
            fs::write(
                data.join(format!("{id}.memora.json")),
                r#"{"role":"test","topics":{"What is a cache?":[]}}"#,
            )
            .unwrap();
            fs::write(data.join(format!("{id}.md")), "").unwrap();
        }
        let md = data.join(format!("{key}.md"));
        fs::write(&md, "### 1. What is a cache?\nA fast store.").unwrap();
        let mut hub = Hub::default();
        let change = |hub: &mut Hub, action| hub.change_folder(&store, action, None);
        change(&mut hub, Action::Open).unwrap();
        let initial = hub
            .change_folder(&store, Action::Choose, Some(data.clone()))
            .unwrap();
        assert!(initial["cards"].is_null());
        assert!(change(
            &mut hub,
            Action::Select {
                key: "../secret".into(),
                tag: String::new(),
                token: String::new()
            }
        )
        .is_err());
        assert!(
            serde_json::from_value::<Action>(json!({"action":"select","key":key,"path":"/"}))
                .is_err()
        );
        let pick = selection(&hub, key, "role:test");
        change(&mut hub, pick).unwrap();
        assert!(!store.exists());
        change(&mut hub, Action::Remember { enabled: true }).unwrap();
        let bad = selection(&hub, other, "");
        assert!(change(&mut hub, bad).is_err());
        let revision = hub.folder.revision.clone();
        let catalog = change(&mut hub, Action::Catalog).unwrap();
        assert!(!catalog.to_string().contains("What is a cache"));
        assert_eq!(hub.folder.revision, revision);
        assert_eq!(
            hub.folder.library.as_ref().unwrap().cards[0].answer,
            "A fast store."
        );
        let mut hub = Hub::default();
        let restored = hub.restore_folder(&store).unwrap();
        assert_eq!(restored["selected"], key);
        assert!(hub.folder.separate(&data).is_err());
        assert!(hub.imported.is_none());
        let mut opts = json!({"provider":"folder","revision":restored["revision"],"mode":"typed","tag":"role:test"});
        let start = |hub: &mut Hub, v: Value| hub.start(serde_json::from_value(v).unwrap());
        for patch in [
            json!({"provider":"browse"}),
            json!({"provider":"import"}),
            json!({"provider":"connected","allow":true}),
            json!({"provider":"direct","directConsent":true,"key":"fake"}),
            json!({"gpt":true,"key":"fake"}),
            json!({"translator":"local"}),
            json!({"allow":true}),
            json!({"revision":"wrong"}),
            json!({"tag":"missing"}),
            json!({"stale":true}),
        ] {
            let mut bad = opts.clone();
            bad.as_object_mut()
                .unwrap()
                .extend(patch.as_object().unwrap().clone());
            assert!(start(&mut hub, bad).is_err());
        }
        // A failed switch must still permit the reviewed interview to Start.
        let missing = selection(&hub, key, "removed");
        assert!(change(&mut hub, missing).is_err());
        assert_eq!(hub.folder.revision, opts["revision"]);
        start(&mut hub, opts.clone()).unwrap();
        hub.stop();
        let deadline = Instant::now() + Duration::from_secs(5);
        while hub.busy() {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::write(&md, "### 1. What is a cache?\nEdited.").unwrap();
        assert!(start(&mut hub, opts.clone()).is_err());
        let edited = change(&mut hub, Action::Refresh).unwrap();
        assert_eq!(edited["cards"][0]["answer"], "Edited.");
        assert!(start(&mut hub, opts.clone()).is_err());
        // A listing limit can fail while the old selected file remains readable.
        for n in 0..256 {
            for ext in ["md", "memora.json"] {
                fs::write(data.join(format!("2026-01-01-sample{n}.{ext}")), "").unwrap();
            }
        }
        let crowded = change(&mut hub, Action::Refresh).unwrap();
        assert_eq!(crowded["stale"], true);
        assert!(hub
            .folder
            .validate(hub.folder.library.as_ref().unwrap(), true)
            .is_ok());
        for n in 0..256 {
            fs::remove_file(data.join(format!("2026-01-01-sample{n}.md"))).unwrap();
        }
        fs::remove_file(&md).unwrap();
        let stale = change(&mut hub, Action::Refresh).unwrap();
        assert_eq!(stale["stale"], true);
        opts["revision"] = stale["revision"].clone();
        assert!(start(&mut hub, opts.clone()).is_err());
        opts["stale"] = json!(true);
        start(&mut hub, opts.clone()).unwrap();
        assert!(change(&mut hub, Action::Disconnect).is_err());
        let handle = hub.active.as_ref().unwrap();
        handle
            .commands
            .send(crate::session::Command::Ask("What is a cache?".into()))
            .unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while handle.snapshot.lock().unwrap()["turns"][0]["cards"][0]["answer"] != "Edited." {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10));
        }
        hub.stop();
        while hub.busy() {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10))
        }
        assert!(start(&mut hub, opts.clone()).is_err());
        change(&mut hub, Action::Leave).unwrap();
        assert!(hub.imported.is_none());
        assert!(start(&mut hub, opts).is_err());
        let missing = change(&mut hub, Action::Open).unwrap();
        assert_eq!(missing["selected"], key);
        assert!(missing["cards"].is_null());
        change(&mut hub, Action::Disconnect).unwrap();
        assert!(!store.exists());
        assert!(data.exists());
    }

    #[cfg(early_live)]
    #[test]
    #[ignore = "requires trusted local speech and E5 packs and documented synthetic WAV"]
    fn folder_wav() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("preparations");
        fs::create_dir(&data).unwrap();
        let store = dir.path().join("prefs");
        let key = "2025-01-01-practice";
        let question="Could you please explain what is a cache, how a cache stores reusable results close to readers and how an expiry policy can control stale reads?";
        let cards = crate::session::fixture().cards;
        let mut md = String::new();
        let mut topics = serde_json::Map::new();
        for (i, c) in cards.iter().take(6).enumerate() {
            let title = if i == 0 { question } else { &c.question };
            md.push_str(&format!("### {}. {title}\n\n{}\n", i + 1, c.answer));
            topics.insert(title.into(), json!(["cache"]));
        }
        let source = data.join(format!("{key}.md"));
        fs::write(&source, md).unwrap();
        fs::write(
            data.join(format!("{key}.memora.json")),
            json!({"role":"test","company":"example","topics":topics}).to_string(),
        )
        .unwrap();
        let mut hub = Hub::default();
        hub.change_folder(&store, Action::Open, None).unwrap();
        hub.change_folder(&store, Action::Choose, Some(data))
            .unwrap();
        let result = hub
            .change_folder(&store, selection(&hub, key, ""), None)
            .unwrap();
        let speech = PathBuf::from(std::env::var("MT_SPEECH_PACK").unwrap());
        let opts = json!({"provider":"folder","revision":result["revision"],"mode":"replay","language":"en","timing":"automatic","tag":"company:example","earlyPack":std::env::var("MT_E5_PACK").unwrap(),"model":speech.join("ggml-base.bin"),"silero":speech.join("ggml-silero-v6.2.0.bin"),"replay":std::env::var("MT_SYNTH").unwrap(),"root":dir.path().join("archive")});
        hub.start(serde_json::from_value(opts).unwrap()).unwrap();
        fs::remove_file(source).unwrap();
        let start = Instant::now();
        while hub.busy() {
            assert!(start.elapsed() < Duration::from_secs(90));
            std::thread::sleep(Duration::from_millis(20));
        }
        let s = hub.active.as_ref().unwrap().snapshot.lock().unwrap();
        assert_eq!(s["status"], "Saved", "{}", s["error"]);
        assert!(s.get("liveId").is_some(), "Expected automatic timing");
        assert!(s["turns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["prefix"] != true
                && t["cards"][0]["blockKey"] == "q01"
                && t["cards"][0]["documentKey"] == key));
    }
}
