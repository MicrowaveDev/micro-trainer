//! Native picker grants and immutable per-session evidence.
use crate::folder::Grant as Folder;
use crate::{
    session::{usable, Grant, Hub},
    Store,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::{collections::HashSet, io::Read, path::Path, sync::Arc};
use uuid::Uuid;
mod automatic;
use automatic::Policy;
mod directory;
mod remember;
const STORAGE: &str =
    "Check app storage. Saved Knowledge sharing may resume after restart. Retry disconnecting.";
const UNAVAILABLE: &str =
    "Check the Knowledge folder for valid v1 JSON files without links. Fix it before Start or choose another folder.";
const TOO_LARGE: &str =
    "Choose a smaller Knowledge folder and reconnect (32 JSON files, 500 facts, 16 MiB total).";

const LIMIT: u64 = 16 * 1024 * 1024;
const INVALID: &str = "Choose a valid v1 knowledge pack (JSON, up to 16 MiB).";
const CHANGED: &str = "Knowledge settings changed. Review Suggestions.";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pack {
    version: f64,
    name: String,
    evidence: Vec<Fact>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    id: String,
    pub title: String,
    pub text: String,
    #[serde(default)]
    tags: Vec<String>,
}

fn valid(value: &str, limit: usize) -> bool {
    // Match the schema's ECMAScript non-whitespace check.
    value.chars().count() <= limit
        && value
            .chars()
            .any(|c| c == '\u{85}' || (!c.is_whitespace() && c != '\u{feff}'))
}

fn read(path: &Path) -> Result<Pack> {
    use rustix::fs::{open, Mode, OFlags};
    let file = std::fs::File::from(
        open(
            path,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .map_err(|_| INVALID)?,
    );
    let mut budget = LIMIT;
    parse(file, &mut budget)
}
fn parse(file: std::fs::File, budget: &mut u64) -> Result<Pack> {
    let meta = file.metadata().map_err(|_| INVALID)?;
    if !meta.is_file() || meta.len() > *budget {
        return Err(INVALID);
    }
    let mut data = String::new();
    file.take(*budget + 1)
        .read_to_string(&mut data)
        .map_err(|_| INVALID)?;
    if data.len() as u64 > *budget {
        return Err(INVALID);
    }
    *budget -= data.len() as u64;
    let pack: Pack = serde_json::from_str(data.strip_prefix('\u{feff}').unwrap_or(&data))
        .map_err(|_| INVALID)?;
    let mut ids = HashSet::new();
    if pack.version != 1.
        || !valid(&pack.name, 120)
        || !(1..=500).contains(&pack.evidence.len())
        || pack.evidence.iter().any(|f| {
            !valid(&f.id, 64)
                || !ids.insert(&f.id)
                || !valid(&f.title, 200)
                || !valid(&f.text, 4000)
                || f.tags.len() > 16
                || f.tags.iter().any(|t| !valid(t, 64))
        })
    {
        return Err(INVALID);
    }
    Ok(pack)
}

#[derive(Default)]
pub struct Knowledge {
    generation: u64,
    pub standard: Option<PathBuf>,
    policy: Policy,
    temporary: Option<String>,
    error: Option<&'static str>,
    store: Option<PathBuf>,
    folder: Option<Folder>,
    unreadable: bool,
    withdrawal_failed: bool,
    loaded: Option<(String, Arc<Vec<Fact>>)>,
    // Replaced atomically with the pack. A new allowance always gets a fresh token.
    permission: Option<(String, Grant)>,
}
impl Knowledge {
    pub fn authorized(&self) -> bool {
        self.permission.is_some()
    }
    pub fn revoke(&mut self) {
        self.generation += 1;
        if self.permission.take().is_some() {
            if let Some(folder) = &self.folder {
                self.withdrawal_failed = self.save(folder, None).is_err();
            }
        }
    }
    fn replace(&mut self, generation: u64, pack: Pack) -> Result<Value> {
        if generation != self.generation {
            return Err(CHANGED);
        }
        // A temporary replacement must never reveal the previous folder on restart.
        if self.store.is_some() {
            self.persist(None, Policy::Off, None)?;
        }
        self.folder = None;
        self.temporary = Some(pack.name.clone());
        self.unreadable = false;
        self.withdrawal_failed = false;
        Ok(self.install(pack))
    }
    fn install(&mut self, pack: Pack) -> Value {
        self.generation += 1;
        self.permission = None;
        let revision = Uuid::new_v4().to_string();
        self.error = None;
        let mut summary = json!({"name":pack.name,"count":pack.evidence.len(),"revision":revision,"policy":self.policy});
        self.loaded = Some((revision, Arc::new(pack.evidence)));
        if self.folder.is_some() || self.unreadable {
            summary["folder"] = json!(true);
        }
        summary
    }
    pub fn snapshot(
        &mut self,
        token: Option<&str>,
        scope: Option<&Grant>,
    ) -> Result<Option<Arc<Vec<Fact>>>> {
        self.generation += 1;
        if let (Some((current, grant)), Some((revision, facts))) = (&self.permission, &self.loaded)
        {
            if Some(current.as_str()) == token && Some(grant) == scope {
                if let Some(folder) = &self.folder {
                    match directory::scan(folder) {
                        Ok(pack) => {
                            let fresh = Arc::new(pack.evidence);
                            self.loaded = Some((revision.clone(), fresh.clone()));
                            self.error = None;
                            return Ok(Some(fresh));
                        }
                        Err(reason) => {
                            self.revoke();
                            return Err(if self.withdrawal_failed {
                                STORAGE
                            } else {
                                reason
                            });
                        }
                    }
                }
                return Ok(Some(facts.clone()));
            }
        }
        self.revoke();
        if token.is_some() {
            Err(CHANGED)
        } else {
            Ok(None)
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Adopt {},
    Enable {},
    Disable {},
    Status {},
    Choose {},
    ChooseFolder {},
    Remove {
        revision: String,
    },
    #[cfg(test)] // Create old grants only in upgrade fixtures.
    Allow {
        revision: String,
        scope: Grant,
    },
    Revoke {
        token: String,
    },
}
impl Hub {
    pub(crate) fn manage_knowledge(&mut self, request: Request) -> Result<Value> {
        if matches!(request, Request::Status {}) {
            return Ok(self.knowledge.status());
        }
        if self.busy() {
            return Err(CHANGED);
        }
        let state = &mut self.knowledge;
        let current = state.loaded.as_ref().map(|(id, _)| id);
        match request {
            Request::Adopt {} if state.policy == Policy::Off => Ok(state.status()),
            Request::Adopt {} | Request::Enable {} => state.enable(),
            Request::Disable {} => state.disable(false),
            #[cfg(test)]
            Request::Allow { revision, scope }
                if current == Some(&revision) && state.policy == Policy::Legacy =>
            {
                let lib = match scope.provider.as_str() {
                    "folder"
                        if self.folder.active
                            && !self.folder.stale
                            && self.folder.revision == scope.revision =>
                    {
                        self.folder.library.as_ref()
                    }
                    "import" if !self.folder.active && self.import_id == scope.revision => {
                        self.imported.as_ref()
                    }
                    _ => None,
                }
                .ok_or(CHANGED)?;
                if scope.revision.is_empty()
                    || !matches!(scope.mode.as_str(), "typed" | "device")
                    || !lib.cards.iter().any(|c| usable(c, &scope.tag))
                {
                    return Err(CHANGED);
                }
                if state.unreadable {
                    return Err(STORAGE);
                }
                if let Some(folder) = &state.folder {
                    directory::scan(folder)?;
                    state.save(folder, remember::approval(&self.folder, &scope))?;
                    state.withdrawal_failed = false;
                }
                state.generation += 1;
                let token = Uuid::new_v4().to_string();
                state.permission = Some((token.clone(), scope));
                Ok(json!(token))
            }
            Request::Remove { revision } if current == Some(&revision) => state.disable(true),
            Request::Revoke { token } => {
                if state.permission.as_ref().is_some_and(|(t, _)| t == &token) {
                    state.revoke()
                }
                if state.withdrawal_failed {
                    return Err(STORAGE);
                }
                Ok(Value::Null)
            }
            _ => Err(CHANGED),
        }
    }
}
#[tauri::command]
pub async fn knowledge(store: tauri::State<'_, Store>, request: Request) -> Result<Value> {
    if !matches!(request, Request::Choose {} | Request::ChooseFolder {}) {
        return store.lock().unwrap().manage_knowledge(request);
    }
    let generation = {
        let mut hub = store.lock().unwrap();
        if hub.busy() {
            return Err(CHANGED);
        }
        hub.knowledge.generation += 1;
        hub.knowledge.generation
    };
    let folder = matches!(request, Request::ChooseFolder {});
    let picker = rfd::AsyncFileDialog::new();
    let Some(file) = (if folder {
        picker.pick_folder().await
    } else {
        picker
            .add_filter("Knowledge pack", &["json"])
            .pick_file()
            .await
    }) else {
        return Ok(Value::Null);
    };
    let (selected, pack) = tauri::async_runtime::spawn_blocking(move || -> Result<_> {
        if folder {
            let mut selected = Folder::new(file.path().into()).map_err(|_| UNAVAILABLE)?;
            selected.indexing = None;
            let pack = directory::scan(&selected)?;
            Ok((Some(selected), pack))
        } else {
            Ok((None, read(file.path())?))
        }
    })
    .await
    .map_err(|_| INVALID)??;
    let mut hub = store.lock().unwrap();
    if hub.busy() {
        return Err(CHANGED);
    }
    match selected {
        Some(folder) => hub.knowledge.connect(generation, folder, pack),
        None => hub.knowledge.replace(generation, pack),
    }
}

#[cfg(test)]
pub(crate) fn allow_example(hub: &mut Hub, scope: Grant) -> String {
    let example =
        serde_json::from_str(include_str!("../../contracts/knowledge-pack.example.json")).unwrap();
    let pack = hub
        .knowledge
        .replace(hub.knowledge.generation, example)
        .unwrap();
    hub.manage_knowledge(Request::Allow {
        revision: pack["revision"].as_str().unwrap().into(),
        scope,
    })
    .unwrap()
    .as_str()
    .unwrap()
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../../contracts/knowledge-pack.example.json");
    fn example() -> Pack {
        serde_json::from_str(EXAMPLE).unwrap()
    }

    #[test]
    fn knowledge_regular_bounded_closed_v1() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pack.json");
        let check = |bytes: &[u8]| {
            std::fs::write(&path, bytes).unwrap();
            read(&path).map(|p| p.evidence.len())
        };
        assert_eq!(check(EXAMPLE.as_bytes()), Ok(2));
        assert_eq!(check(&[0xff]), Err(INVALID));
        assert_eq!(check(b"{private"), Err(INVALID));
        let original: Value = serde_json::from_str(EXAMPLE).unwrap();
        for (ptr, bad) in [
            ("/version", json!(2)),
            ("/name", json!("🪴".repeat(121))),
            ("/evidence", json!([])),
            ("/evidence", json!(vec![&original["evidence"][0]; 501])),
            ("/evidence/0/id", json!("x".repeat(65))),
            ("/evidence/1/id", json!("lantern-trial")),
            ("/evidence/0/title", json!("x".repeat(201))),
            ("/evidence/0/text", json!("x".repeat(4001))),
            ("/evidence/0/text", json!(" \u{feff}")),
            ("/evidence/0/tags", Value::Null),
            ("/evidence/0/tags", json!(vec!["x"; 17])),
            ("/evidence/0/tags/0", json!("x".repeat(65))),
            ("/extra", json!(true)),
            ("/evidence/1/file", json!("private")),
        ] {
            let mut copy = original.clone();
            let (parent, field) = ptr.rsplit_once('/').unwrap();
            if let Some(slot) = copy.pointer_mut(ptr) {
                *slot = bad
            } else {
                copy.pointer_mut(parent).unwrap()[field] = bad
            }
            assert_eq!(check(copy.to_string().as_bytes()), Err(INVALID), "{ptr}");
        }
        assert_eq!(
            check(
                EXAMPLE
                    .replace("lantern-revision", "lantern-\\u0074rial")
                    .as_bytes()
            ),
            Err(INVALID)
        );
        assert_eq!(
            check(
                EXAMPLE
                    .replace("Fictional Lantern Library", &"🪴".repeat(120))
                    .as_bytes()
            ),
            Ok(2)
        );
        std::fs::File::create(&path)
            .unwrap()
            .set_len(LIMIT + 1)
            .unwrap();
        assert!(read(&path).is_err());
        assert!(read(dir.path()).is_err());
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(path, &link).unwrap();
        assert!(read(&link).is_err());
    }

    #[test]
    fn knowledge_grants_are_single_scope_and_stale_selection_cannot_restore_them() {
        let mut hub = Hub {
            imported: Some(crate::session::fixture()),
            import_id: "library".into(),
            ..Default::default()
        };
        let dir = tempfile::tempdir().unwrap();
        hub.restore_knowledge(Some(dir.path().join("saved.json")));
        let pack = hub.knowledge.replace(0, example()).unwrap();
        assert_eq!(pack.as_object().unwrap().len(), 4);
        let revision = pack["revision"].as_str().unwrap().to_owned();
        let scope = Grant {
            revision: "library".into(),
            tag: String::new(),
            mode: "typed".into(),
            provider: "import".into(),
        };
        let allow = |hub: &mut Hub| {
            hub.manage_knowledge(Request::Allow {
                revision: revision.clone(),
                scope: scope.clone(),
            })
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned()
        };
        assert!(hub
            .knowledge
            .snapshot(Some("forged"), Some(&scope))
            .is_err());
        assert!(hub
            .knowledge
            .snapshot(None, Some(&scope))
            .unwrap()
            .is_none());
        for other in [
            Grant {
                tag: "topic:other".into(),
                ..scope.clone()
            },
            Grant {
                mode: "device".into(),
                ..scope.clone()
            },
            Grant {
                revision: "different".into(),
                ..scope.clone()
            },
            Grant {
                provider: "folder".into(),
                ..scope.clone()
            },
        ] {
            let token = allow(&mut hub);
            assert!(hub.knowledge.snapshot(Some(&token), Some(&other)).is_err());
            assert!(hub.knowledge.snapshot(Some(&token), Some(&scope)).is_err());
        }
        let token = allow(&mut hub);
        let frozen = hub
            .knowledge
            .snapshot(Some(&token), Some(&scope))
            .unwrap()
            .unwrap();
        assert_eq!(frozen.len(), 2);
        assert!(hub.knowledge.snapshot(Some(&token), Some(&scope)).is_ok());
        hub.manage_knowledge(Request::Revoke {
            token: token.clone(),
        })
        .unwrap();
        assert!(hub.knowledge.snapshot(Some(&token), Some(&scope)).is_err());
        let token = allow(&mut hub);
        assert!(hub.knowledge.snapshot(Some(&token), None).is_err());
        let token = allow(&mut hub);
        let pending = hub.knowledge.generation;
        hub.knowledge.replace(pending, example()).unwrap();
        assert!(hub.knowledge.replace(pending, example()).is_err());
        assert!(hub.knowledge.snapshot(Some(&token), Some(&scope)).is_err());
        assert!(hub.manage_knowledge(Request::Remove { revision }).is_err());
        let pending = hub.knowledge.generation;
        let revision = hub.knowledge.loaded.as_ref().unwrap().0.clone();
        hub.manage_knowledge(Request::Remove { revision }).unwrap();
        assert!(hub.knowledge.replace(pending, example()).is_err());
        assert!(hub.knowledge.loaded.is_none());
        assert_eq!(frozen[0].id, "lantern-trial");
    }
}

#[cfg(test)]
mod reconnect_tests;
