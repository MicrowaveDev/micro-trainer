use super::*;
use serde::Serialize;

#[derive(Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Policy {
    #[default]
    Legacy,
    Automatic,
    Off,
}

impl Knowledge {
    pub(super) fn status(&self) -> Value {
        let folder = self.folder.as_ref();
        json!({
            "policy": self.policy,
            "scoped": self.permission.is_some(),
            "folder": folder.is_some() || self.unreadable,
            "name": folder.map(Folder::label).or(self.temporary.as_deref()).unwrap_or_default(),
            "revision": self.loaded.as_ref().map(|(id,_)| id),
            "count": self.loaded.as_ref().map_or(0, |(_,facts)| facts.len()),
            "error": self.error,
        })
    }

    pub(super) fn enable(&mut self) -> Result<Value> {
        if self.unreadable || self.withdrawal_failed {
            return Err(STORAGE);
        }
        if self.policy != Policy::Automatic {
            if self.temporary.is_none() {
                self.persist(self.folder.as_ref(), Policy::Automatic, None)?;
            }
            self.policy = Policy::Automatic;
            self.permission = None;
            self.generation += 1;
        }
        self.refresh();
        Ok(self.status())
    }

    pub(super) fn disable(&mut self, remove: bool) -> Result<Value> {
        // Fail closed in this process even when we cannot update the saved decision.
        self.generation += 1;
        self.permission = None;
        self.policy = Policy::Off;
        let retained = self.folder.as_ref().filter(|_| !remove);
        self.withdrawal_failed =
            (!remove && self.unreadable) || self.persist(retained, Policy::Off, None).is_err();
        if self.withdrawal_failed {
            self.error = Some(STORAGE);
            return Err(STORAGE);
        }
        self.error = None;
        if remove {
            self.temporary = None;
            self.folder = None;
            self.loaded = None;
            self.unreadable = false;
        }
        Ok(self.status())
    }

    fn scan(&mut self) -> Result<Pack> {
        if self.folder.is_none() {
            let path = self.standard.clone().ok_or(UNAVAILABLE)?;
            // Walk from / without canonicalizing through any user-controlled link.
            let mut folder = Folder::pinned(path).map_err(|_| UNAVAILABLE)?;
            folder.indexing = None;
            self.persist(Some(&folder), self.policy, None)?;
            self.folder = Some(folder);
        }
        directory::scan(self.folder.as_ref().unwrap())
    }

    pub(super) fn refresh(&mut self) {
        if self.temporary.is_some() {
            return;
        }
        let result = self.scan();
        let error = result.as_ref().err().copied();
        self.install(result.unwrap_or_else(|_| remember::empty("")));
        self.error = error;
    }

    // Hub::start has already checked the provider, revision, input, cards and topic.
    pub fn session_facts(
        &mut self,
        automatic: bool,
        token: Option<&str>,
        scope: Option<&Grant>,
    ) -> Result<Option<Arc<Vec<Fact>>>> {
        // A sample/trial Start has no AI grant. It cannot consume a restored
        // interview token. Actual scope changes revoke it separately.
        if scope.is_none() && token.is_none() {
            self.generation += 1;
            return Ok(None);
        }
        if automatic && self.policy == Policy::Automatic && scope.is_some() && token.is_none() {
            self.generation += 1;
            self.refresh();
            return Ok(self
                .loaded
                .as_ref()
                .filter(|(_, facts)| !facts.is_empty())
                .map(|(_, facts)| facts.clone()));
        }
        match self.snapshot(token, scope) {
            Err(reason) if reason != CHANGED => {
                // Invalid legacy folder. The scoped token has already been revoked.
                self.error = Some(reason);
                if let Some((_, facts)) = &mut self.loaded {
                    *facts = Arc::default();
                }
                Ok(None)
            }
            result => result,
        }
    }
}
