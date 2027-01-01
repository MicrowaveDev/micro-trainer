use super::*;
use std::fs;
const EXAMPLE: &str = include_str!("../../../contracts/knowledge-pack.example.json");

#[test]
fn bounded_direct_children_and_identity() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("facts");
    fs::create_dir_all(data.join("nested")).unwrap();
    let folder = Folder::new(data.clone()).unwrap();
    fs::write(data.join(".hidden.json"), EXAMPLE).unwrap();
    fs::write(data.join("nested/child.json"), EXAMPLE).unwrap();
    assert!(directory::scan(&folder).is_err());
    let first = data.join("a.JSON");
    fs::write(&first, EXAMPLE).unwrap();
    assert_eq!(directory::scan(&folder).unwrap().evidence.len(), 2);
    let second = data.join("b.json");
    for content in [EXAMPLE, "{"] {
        fs::write(&second, content).unwrap();
        assert!(directory::scan(&folder).is_err());
    }
    fs::File::create(&second).unwrap().set_len(LIMIT).unwrap();
    assert_eq!(directory::scan(&folder).err(), Some(TOO_LARGE));
    fs::remove_file(&second).unwrap();
    std::os::unix::fs::symlink(&first, &second).unwrap();
    assert!(directory::scan(&folder).is_err());
    fs::remove_file(&second).unwrap();
    for i in 0..32 {
        fs::write(data.join(format!("{i}.json")), EXAMPLE).unwrap()
    }
    assert_eq!(directory::scan(&folder).err(), Some(TOO_LARGE));
    fs::rename(&data, dir.path().join("old")).unwrap();
    fs::create_dir(&data).unwrap();
    fs::write(&first, EXAMPLE).unwrap();
    assert!(directory::scan(&folder).is_err());
    assert!(
        serde_json::from_value::<Request>(json!({"action":"chooseFolder","path":"x"})).is_err()
    );
}

#[test]
fn reconnect_refresh_freeze_revoke_and_forget() {
    let dir = tempfile::tempdir().unwrap();
    let cards = dir.path().join("cards");
    let facts = dir.path().join("facts");
    fs::create_dir(&cards).unwrap();
    fs::create_dir(&facts).unwrap();
    let interview = dir.path().join("interview.json");
    let store = dir.path().join("saved.json");
    let key = "2026-01-01-one";
    let md = cards.join(format!("{key}.md"));
    let original = "### 1. Secret\nAnswer";
    fs::write(&md, original).unwrap();
    fs::write(
        cards.join(format!("{key}.memora.json")),
        r#"{"company":"test","role":"dev","topics":{"Secret":["cache"]}}"#,
    )
    .unwrap();
    let mut grant = Folder::new(cards).unwrap();
    grant.selected = Some(key.into());
    grant.save(&interview).unwrap();
    let launch = || {
        let mut hub = Hub::default();
        hub.restore_folder(&interview).unwrap();
        let summary = hub.restore_knowledge(Some(store.clone()));
        (hub, summary)
    };
    let (mut hub, none) = launch();
    assert!(none.is_null());
    let first = facts.join("a.json");
    let second = facts.join("b.json");
    fs::write(&first, EXAMPLE).unwrap();
    let folder = Folder::new(facts.clone()).unwrap();
    let pack = directory::scan(&folder).unwrap();
    let generation = hub.knowledge.generation;
    hub.knowledge.connect(generation, folder, pack).unwrap();
    let allow = |hub: &mut Hub| {
        let scope = Grant {
            revision: hub.folder.revision.clone(),
            tag: "cache".into(),
            mode: "typed".into(),
            provider: "folder".into(),
        };
        hub.manage_knowledge(Request::Allow {
            revision: hub.knowledge.loaded.as_ref().unwrap().0.clone(),
            scope,
        })
        .unwrap()
        .as_str()
        .unwrap()
        .to_string()
    };
    let (mut hub, off) = launch();
    assert!(off["permission"].is_null());
    use crate::connection::Action;
    let change = |hub: &mut Hub, request| hub.change_folder(&interview, request, None).unwrap();
    change(&mut hub, Action::Remember { enabled: false });
    allow(&mut hub);
    assert!(hub.knowledge.authorized());
    change(&mut hub, Action::Remember { enabled: true });
    assert!(!hub.knowledge.authorized());
    assert!(launch().1["permission"].is_null());
    allow(&mut hub);
    change(&mut hub, Action::Leave);
    change(&mut hub, Action::Open);
    assert!(!hub.knowledge.authorized());
    assert!(launch().1["permission"].is_null());
    let old = allow(&mut hub);
    let saved = fs::read_to_string(&store).unwrap();
    for secret in [&old, &hub.folder.revision, "Secret", "lantern-trial"] {
        assert!(!saved.contains(secret))
    }
    // Old releases had no policy field.
    let mut legacy: Value = serde_json::from_str(&saved).unwrap();
    legacy.as_object_mut().unwrap().remove("policy");
    fs::write(&store, legacy.to_string()).unwrap();
    fs::write(&second, EXAMPLE.replace("lantern", "new")).unwrap();
    let (mut hub, on) = launch();
    assert_eq!(on["count"], 4);
    let (token, scope) = hub.knowledge.permission.clone().unwrap();
    assert_ne!(token, old);
    assert_eq!(scope.tag, "cache");
    assert_eq!(on["policy"], "legacy");
    assert!(hub
        .knowledge
        .session_facts(false, None, None)
        .unwrap()
        .is_none());
    assert!(hub.knowledge.authorized());
    let start = |hub: &mut Hub| {
        hub.knowledge
            .session_facts(false, Some(&token), Some(&scope))
    };
    let frozen = start(&mut hub).unwrap().unwrap();
    fs::remove_file(second).unwrap();
    fs::write(&first, EXAMPLE.replace("Mira", "Edited")).unwrap();
    let current = start(&mut hub).unwrap().unwrap();
    assert_eq!(current.len(), 2);
    assert_eq!(hub.knowledge.status()["count"], 2);
    assert!(current[0].text.contains("Edited"));
    assert_eq!(frozen.len(), 4);
    assert!(frozen[0].text.contains("Mira"));
    hub.manage_knowledge(Request::Revoke { token }).unwrap();
    let (mut hub, off) = launch();
    assert!(off["permission"].is_null());
    allow(&mut hub);
    fs::write(&md, "### 1. Secret\nChanged").unwrap();
    assert!(launch().1["permission"].is_null());
    fs::write(&md, original).unwrap();
    let (mut hub, off) = launch();
    assert!(off["permission"].is_null());
    allow(&mut hub);
    fs::remove_file(&first).unwrap();
    let (mut hub, bad) = launch();
    assert!(bad["error"].is_string() && bad["permission"].is_null());
    fs::write(&first, EXAMPLE).unwrap();
    let token = allow(&mut hub);
    fs::remove_file(&store).unwrap();
    fs::create_dir(&store).unwrap();
    assert_eq!(
        hub.manage_knowledge(Request::Revoke { token }),
        Err(STORAGE)
    );
    assert!(!hub.knowledge.authorized());
    fs::remove_dir(&store).unwrap();
    allow(&mut hub);
    fs::remove_file(&store).unwrap();
    fs::create_dir(&store).unwrap();
    assert_eq!(
        hub.manage_knowledge(Request::Remove {
            revision: bad["revision"].as_str().unwrap().into()
        }),
        Err(STORAGE)
    );
    assert!(!hub.knowledge.authorized());
    fs::remove_dir(&store).unwrap();
    // A failed disconnect still denies access in memory. Repair storage and
    // reconnect as a fresh legacy installation to test a broken folder at Start.
    assert!(hub.manage_knowledge(Request::Adopt {}).unwrap()["policy"] == "off");
    let (mut hub, _) = launch();
    let folder = Folder::new(facts.clone()).unwrap();
    let pack = directory::scan(&folder).unwrap();
    let bad = hub
        .knowledge
        .connect(hub.knowledge.generation, folder, pack)
        .unwrap();
    let token = allow(&mut hub);
    let scope = hub.knowledge.permission.clone().unwrap().1;
    fs::write(&first, "{").unwrap();
    assert!(hub
        .knowledge
        .session_facts(false, Some(&token), Some(&scope))
        .unwrap()
        .is_none());
    assert_eq!(hub.knowledge.status()["error"], UNAVAILABLE);
    assert!(!hub.knowledge.authorized());
    assert!(hub.knowledge.snapshot(None, None).unwrap().is_none());
    fs::write(&first, EXAMPLE).unwrap();
    assert!(launch().1["permission"].is_null());
    hub.manage_knowledge(Request::Remove {
        revision: bad["revision"].as_str().unwrap().into(),
    })
    .unwrap();
    assert_eq!(launch().1["policy"], "off");
}

fn scope() -> Grant {
    Grant {
        revision: "v1".into(),
        provider: "import".into(),
        mode: "typed".into(),
        tag: String::new(),
    }
}

#[test]
fn automatic_only_after_choice_and_fresh_per_session() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().canonicalize().unwrap();
    let standard = crate::home::base(&home).unwrap().join("knowledge");
    let store = home.join("saved.json");
    let launch = || {
        let mut hub = Hub::default();
        hub.knowledge.standard = Some(standard.clone());
        hub.restore_knowledge(Some(store.clone()));
        hub
    };
    let start = |hub: &mut Hub, grant: &Grant| {
        hub.knowledge
            .session_facts(true, None, Some(grant))
            .unwrap()
    };
    let mut hub = launch();
    assert!(start(&mut hub, &scope()).is_none());
    assert!(!store.exists());
    hub.manage_knowledge(Request::Adopt {}).unwrap();
    assert!(!standard.exists());
    assert!(start(&mut hub, &scope()).is_none());
    fs::create_dir_all(&standard).unwrap();
    let file = standard.join("sample.json");
    fs::write(&file, EXAMPLE).unwrap();
    let frozen = start(&mut hub, &scope()).unwrap();
    assert!(hub
        .knowledge
        .session_facts(true, None, None)
        .unwrap()
        .is_none());
    assert!(hub
        .knowledge
        .session_facts(false, None, Some(&scope()))
        .unwrap()
        .is_none());
    let mut hub = launch();
    let next = Grant {
        revision: "new".into(),
        provider: "folder".into(),
        mode: "device".into(),
        tag: "role:test".into(),
    };
    fs::write(&file, EXAMPLE.replace("Mira", "Edited")).unwrap();
    assert!(start(&mut hub, &next).unwrap()[0].text.contains("Edited"));
    assert!(frozen[0].text.contains("Mira"));
    let added = standard.join("more.json");
    fs::write(&added, EXAMPLE.replace("lantern", "additional")).unwrap();
    assert_eq!(start(&mut hub, &next).unwrap().len(), 4);
    fs::write(&added, EXAMPLE).unwrap();
    assert!(start(&mut hub, &next).is_none());
    fs::remove_file(added).unwrap();
    assert_eq!(start(&mut hub, &next).unwrap().len(), 2);
    for invalid in ["{", ""] {
        fs::write(&file, invalid).unwrap();
        assert!(start(&mut hub, &next).is_none());
        assert_eq!(hub.knowledge.status()["count"], 0);
    }
    fs::remove_file(&file).unwrap();
    assert!(start(&mut hub, &scope()).is_none());
    fs::rename(&standard, home.join("old")).unwrap();
    fs::create_dir(&standard).unwrap();
    fs::write(&file, EXAMPLE).unwrap();
    assert!(start(&mut launch(), &scope()).is_none());
    assert!(start(&mut hub, &scope()).is_none());
}

#[test]
fn custom_never_falls_back_and_withdrawal_survives_mode_changes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let standard = root.join("standard");
    let custom = root.join("custom");
    let store = root.join("saved.json");
    for path in [&standard, &custom] {
        fs::create_dir(path).unwrap();
        fs::write(
            path.join("one.json"),
            EXAMPLE.replace("Mira", path.file_name().unwrap().to_str().unwrap()),
        )
        .unwrap();
    }
    let launch = || {
        let mut hub = Hub::default();
        hub.knowledge.standard = Some(standard.clone());
        hub.restore_knowledge(Some(store.clone()));
        hub
    };
    let start = |hub: &mut Hub| {
        hub.knowledge
            .session_facts(true, None, Some(&scope()))
            .unwrap()
    };
    let mut hub = launch();
    let folder = Folder::new(custom.clone()).unwrap();
    let pack = directory::scan(&folder).unwrap();
    hub.knowledge.connect(0, folder, pack).unwrap();
    let mut legacy: Value = serde_json::from_slice(&fs::read(&store).unwrap()).unwrap();
    legacy.as_object_mut().unwrap().remove("policy");
    fs::write(&store, legacy.to_string()).unwrap();
    let mut hub = launch();
    assert!(start(&mut hub).is_none());
    assert_eq!(hub.knowledge.status()["policy"], "legacy");
    hub.manage_knowledge(Request::Adopt {}).unwrap();
    assert!(start(&mut launch()).unwrap()[0].text.contains("custom"));
    hub.manage_knowledge(Request::Disable {}).unwrap();
    let mut hub = launch();
    hub.manage_knowledge(Request::Adopt {}).unwrap();
    assert!(start(&mut hub).is_none());
    hub.manage_knowledge(Request::Enable {}).unwrap();
    assert!(start(&mut hub).is_some());
    fs::remove_file(custom.join("one.json")).unwrap();
    assert!(start(&mut launch()).is_none());
    assert!(start(&mut hub).is_none());
    let pack = read(&standard.join("one.json")).unwrap();
    hub.knowledge
        .replace(hub.knowledge.generation, pack)
        .unwrap();
    assert!(start(&mut hub).unwrap()[0].text.contains("standard"));
    assert!(start(&mut launch()).is_none());
    fs::remove_file(&store).unwrap();
    fs::create_dir(&store).unwrap();
    assert_eq!(hub.manage_knowledge(Request::Disable {}), Err(STORAGE));
    assert!(start(&mut hub).is_none());
    assert_eq!(hub.manage_knowledge(Request::Enable {}), Err(STORAGE));
    assert_eq!(launch().manage_knowledge(Request::Adopt {}), Err(STORAGE));
    fs::remove_dir(&store).unwrap();
    hub.manage_knowledge(Request::Disable {}).unwrap();
    assert!(start(&mut launch()).is_none());
}

#[test]
fn no_standard_scan_through_parent_links_or_failed_storage() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().canonicalize().unwrap();
    fs::create_dir(home.join("knowledge")).unwrap();
    fs::write(home.join("knowledge/one.json"), EXAMPLE).unwrap();
    std::os::unix::fs::symlink(&home, home.join("MicroTrainer")).unwrap();
    let mut hub = Hub::default();
    hub.knowledge.standard = Some(home.join("MicroTrainer/knowledge"));
    assert_eq!(hub.manage_knowledge(Request::Adopt {}), Err(STORAGE));
    hub.restore_knowledge(Some(home.join("saved.json")));
    assert_eq!(
        hub.manage_knowledge(Request::Adopt {}).unwrap()["error"],
        UNAVAILABLE
    );
    assert!(hub.knowledge.folder.is_none());
}
