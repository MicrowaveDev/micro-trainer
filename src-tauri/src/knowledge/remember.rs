use super::*;
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    pub folder: Option<Folder>,
    #[serde(default)]
    pub policy: Policy,
    pub approval: Option<Approval>,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Approval {
    fingerprint: String,
    tag: String,
    mode: String,
}

pub(super) fn approval(source: &crate::connection::Connection, scope: &Grant) -> Option<Approval> {
    if !source.active
        || !source.saved
        || source.stale
        || source.revision != scope.revision
        || scope.provider != "folder"
        || !matches!(scope.mode.as_str(), "typed" | "device")
    {
        return None;
    }
    let cards = &*source.library.as_ref()?.cards;
    if !cards.iter().any(|c| usable(c, &scope.tag)) {
        return None;
    }
    let grant = source.grant.as_ref()?;
    grant.selected.as_ref()?;
    // The interview picker grant binds its directory identity and selected preparation.
    let bytes = serde_json::to_vec(&(grant, cards, &scope.tag, &scope.mode)).ok()?;
    Some(Approval {
        fingerprint: format!("{:x}", Sha256::digest(bytes)),
        tag: scope.tag.clone(),
        mode: scope.mode.clone(),
    })
}

impl Knowledge {
    pub(super) fn save(&self, folder: &Folder, approval: Option<Approval>) -> Result<()> {
        self.persist(Some(folder), self.policy, approval)
    }
    pub(super) fn persist(
        &self,
        folder: Option<&Folder>,
        policy: Policy,
        approval: Option<Approval>,
    ) -> Result<()> {
        Folder::write_state(
            self.store.as_deref().ok_or(STORAGE)?,
            &Saved {
                folder: folder.cloned(),
                policy,
                approval,
            },
        )
        .map_err(|_| STORAGE)
    }
    pub(super) fn connect(&mut self, generation: u64, folder: Folder, pack: Pack) -> Result<Value> {
        if self.generation != generation {
            return Err(CHANGED);
        }
        self.save(&folder, None)?;
        self.temporary = None;
        self.folder = Some(folder);
        self.unreadable = false;
        self.withdrawal_failed = false;
        Ok(self.install(pack))
    }
}
impl Hub {
    pub fn restore_knowledge(&mut self, store: Option<PathBuf>) -> Value {
        let state = &mut self.knowledge;
        if state.store.is_some() || state.loaded.is_some() {
            return Value::Null;
        }
        state.store = store;
        let Some(path) = state.store.as_deref() else {
            return Value::Null;
        };
        let saved = match Folder::read_state::<Saved>(path) {
            Ok(None) => return Value::Null,
            Ok(Some(saved)) => saved,
            Err(_) => {
                state.unreadable = true;
                state.install(empty("Saved folder"));
                state.error = Some(STORAGE);
                return state.status();
            }
        };
        state.policy = saved.policy;
        state.folder = saved.folder;
        if state.policy != Policy::Legacy {
            if state.policy == Policy::Automatic {
                state.refresh();
            } else if let Some(folder) = &state.folder {
                state.install(empty(folder.label()));
            }
            return state.status();
        }
        let Some(folder) = &state.folder else {
            state.unreadable = true;
            state.install(empty("Saved folder"));
            state.error = Some(STORAGE);
            return state.status();
        };
        let result = directory::scan(folder);
        let error = result.as_ref().err().copied();
        let pack = result.unwrap_or_else(|_| empty(folder.label()));

        let mut summary = state.install(pack);
        state.error = error;
        summary["error"] = json!(error);
        if let Some(old) = saved.approval {
            let scope = Grant {
                revision: self.folder.revision.clone(),
                provider: "folder".into(),
                mode: old.mode.clone(),
                tag: old.tag.clone(),
            };
            if error.is_none() && approval(&self.folder, &scope) == Some(old) {
                let token = Uuid::new_v4().to_string();
                summary["permission"] = json!({"token":token,"tag":scope.tag,"mode":scope.mode,"revision":scope.revision});
                state.permission = Some((token, scope));
            } else if state.save(state.folder.as_ref().unwrap(), None).is_err() {
                state.withdrawal_failed = true;
                state.error = Some(STORAGE);
                summary["error"] = json!(STORAGE);
            }
        }
        summary
    }
}
pub(super) fn empty(name: &str) -> Pack {
    Pack {
        version: 1.,
        name: name.into(),
        evidence: vec![],
    }
}
