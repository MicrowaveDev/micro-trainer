//! A painted library field authorizes one local translation within its session.
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    turn_id: String,
    #[serde(default)]
    assisted: bool,
    revision: u32,
    document_key: String,
    block_key: String,
    index: usize,
    field: String,
    #[serde(default)]
    translated: bool,
    rewrite: Option<String>,
}

impl Display {
    fn turn<'a>(&self, state: &'a mut Value) -> Option<&'a mut Value> {
        state["turns"]
            .as_array_mut()?
            .iter_mut()
            .find(|t| t["turnId"] == self.turn_id && t["revision"] == self.revision)
    }

    fn matches(&self, card: &Value) -> bool {
        card["documentKey"] == self.document_key && card["blockKey"] == self.block_key
    }

    // Only the session worker mutates this cache. Returning the source claims the job.
    pub fn shown(
        &self,
        state: &mut Value,
        archive: Option<&mut mt_archive::Archive>,
        enabled: bool,
        measure: bool,
        ms: u64,
    ) -> Option<String> {
        if !matches!(self.field.as_str(), "answer" | "senior" | "example") {
            return None;
        }
        let row = self.turn(state)?;
        let card = if self.assisted {
            if self.index != 0
                || self.rewrite.is_some()
                || self.translated
                || row["luna"]["status"] != "Library"
                || !self.matches(&row["luna"]["card"])
            {
                return None;
            }
            &row["luna"]["card"]
        } else {
            row["cards"].get(self.index).filter(|c| self.matches(c))?
        };
        let source = card[&self.field].as_str()?;
        let cached = &card["translations"][&self.field];
        let text = if let Some(text) = &self.rewrite {
            text.as_str()
        } else if self.translated {
            cached.as_str()?
        } else {
            source
        };
        if let Some(a) = archive {
            a.shown(&format!("{}/{}", self.document_key, self.block_key), text);
        }
        if cfg!(debug_assertions) && measure {
            println!(
                "{}",
                json!({
                    "turnId": self.turn_id, "revision": self.revision,
                    "endMs": row["endMs"], "finalMs": row["finalMs"],
                    "resolvedMs": row["resolvedMs"], "shownMs": ms,
                    "documentKey": self.document_key, "key": self.block_key,
                    "field": self.field, "translated": self.translated,
                    "rewrite": self.rewrite.is_some()
                })
            );
        }
        // The UI reports a visible first line after two animation frames.
        // Store the first acknowledgement per source, separately from resolution.
        if row["luna"].is_object() {
            let key = if self.assisted {
                "assistedShownMs"
            } else {
                "localShownMs"
            };
            if row[key].is_null() {
                row[key] = json!(ms)
            }
        }
        if enabled && !self.assisted {
            self.claim(row, None)
        } else {
            None
        }
    }

    pub fn retry(&self, state: &mut Value, attempt: u64) -> Option<String> {
        self.claim(self.turn(state)?, Some(attempt))
    }

    fn claim(&self, row: &mut Value, retry: Option<u64>) -> Option<String> {
        if row["translateAnswers"] != true
            || row["language"] != "ru"
            || self.rewrite.is_some()
            || self.translated
            || !matches!(self.field.as_str(), "answer" | "senior" | "example")
        {
            return None;
        }
        let card = row["cards"]
            .get_mut(self.index)
            .filter(|c| self.matches(c))?;
        let cached = &card["translations"][&self.field];
        // An old double-click must not restart even a very fast second failure.
        let attempt = match retry {
            None if cached.is_null() => 1,
            Some(n) if cached["error"].as_u64() == Some(n) => n.checked_add(1)?,
            _ => return None,
        };
        let input = card[&self.field].as_str()?.to_owned();
        card["translations"][&self.field] = json!({"pending":attempt});
        Some(input)
    }

    pub fn complete(&self, state: &mut Value, result: Option<String>) {
        let Some(row) = self.turn(state).filter(|t| t["language"] == "ru") else {
            return;
        };
        let Some(card) = row["cards"]
            .as_array_mut()
            .and_then(|cards| cards.iter_mut().find(|c| self.matches(c)))
        else {
            return;
        };
        let slot = &mut card["translations"][&self.field];
        if let Some(attempt) = slot["pending"].as_u64() {
            *slot = result
                .filter(|s| !s.trim().is_empty())
                .map_or(json!({"error":attempt}), Value::String);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mt_archive::Archive;

    #[test]
    fn assisted_display_needs_exact_selected_card_and_keeps_first_paint() {
        let mut state = json!({"turns":[{"turnId":"t","revision":1,"cards":[],"luna":{"status":"Library","card":{"documentKey":"d","blockKey":"b","answer":"Original"}}}]});
        let mut display:Display=serde_json::from_value(json!({"turnId":"t","revision":1,"assisted":true,"index":0,"documentKey":"d","blockKey":"wrong","field":"answer"})).unwrap();
        display.shown(&mut state, None, false, false, 5);
        assert!(state["turns"][0]["assistedShownMs"].is_null());
        display.block_key = "b".into();
        for ms in [10, 20] {
            display.shown(&mut state, None, false, false, ms);
        }
        assert_eq!(state["turns"][0]["assistedShownMs"], 10);
        assert!(state["turns"][0]["localShownMs"].is_null());
    }

    #[test]
    fn only_painted_fields_translate_once_and_archive_the_visible_version() {
        let d = tempfile::tempdir().unwrap();
        let mut archive = Archive::start(d.path(), "test", "", "demo").unwrap();
        let mut expected = Archive::start(d.path(), "reference", "", "demo").unwrap();
        let mut state = json!({"turns":[{"turnId":"t","revision":1,"language":"ru","translateAnswers":true,
            "cards":[{"documentKey":"d","blockKey":"b","answer":"Original","senior":"Long"},
                     {"documentKey":"other","blockKey":"b","answer":"Other"}]}]});
        let mut event: Display = serde_json::from_value(json!({"turnId":"t","revision":1,"documentKey":"d","blockKey":"b","index":0,"field":"answer"})).unwrap();
        assert_eq!(
            event
                .shown(&mut state, Some(&mut archive), true, false, 0)
                .as_deref(),
            Some("Original")
        );
        expected.shown("d/b", "Original");
        assert!(event.shown(&mut state, None, true, false, 0).is_none());
        let mut senior = event.clone();
        senior.field = "senior".into();
        assert_eq!(
            senior.shown(&mut state, None, true, false, 0).as_deref(),
            Some("Long")
        );
        senior.complete(&mut state, None);
        assert!(senior.shown(&mut state, None, true, false, 0).is_none());
        state["turns"][0]["cards"]
            .as_array_mut()
            .unwrap()
            .swap(0, 1);
        event.complete(&mut state, Some("Перевод".into()));
        event.translated = true;
        event.shown(&mut state, Some(&mut archive), true, false, 0);
        assert_eq!(archive.meta["cards"], expected.meta["cards"]);
        event.index = 1;
        assert!(event
            .shown(&mut state, Some(&mut archive), true, false, 0)
            .is_none());
        expected.shown("d/b", "Перевод");
        assert_eq!(archive.meta["cards"], expected.meta["cards"]);
        let mut rewrite = event.clone();
        rewrite.translated = false;
        rewrite.rewrite = Some("Local variant".into());
        assert!(rewrite
            .shown(&mut state, Some(&mut archive), true, false, 0)
            .is_none());
        expected.shown("d/b", "Local variant");
        assert_eq!(archive.meta["cards"], expected.meta["cards"]);
        assert_eq!(state["turns"][0]["cards"][1]["answer"], "Original");
        assert_eq!(
            state["turns"][0]["cards"][1]["translations"]["senior"]["error"],
            1
        );
        assert!(state["turns"][0]["cards"][0]["translations"].is_null());
        state["turns"][0]["revision"] = json!(2);
        state["turns"][0]["cards"][1]["translations"]["answer"] = json!({"pending":1});
        let before = state.clone();
        event.complete(&mut state, Some("Stale".into()));
        assert_eq!(state, before);
    }

    #[test]
    fn only_a_current_failed_field_can_be_retried_once_per_attempt() {
        let mut state = json!({"turns":[{"turnId":"t","revision":1,"language":"ru","translateAnswers":true,
            "cards":[{"documentKey":"d","blockKey":"b","answer":"Original","senior":"Long",
            "translations":{"answer":"Готово","senior":{"error":1}}}]}]});
        let senior: Display = serde_json::from_value(json!({"turnId":"t","revision":1,
            "documentKey":"d","blockKey":"b","index":0,"field":"senior"}))
        .unwrap();
        let mut stale = senior.clone();
        stale.revision = 0;
        assert!(stale.retry(&mut state, 1).is_none());
        assert_eq!(senior.retry(&mut state, 1).as_deref(), Some("Long"));
        assert!(senior.retry(&mut state, 1).is_none());
        senior.complete(&mut state, None);
        assert!(senior.retry(&mut state, 1).is_none());
        assert_eq!(senior.retry(&mut state, 2).as_deref(), Some("Long"));
        senior.complete(&mut state, Some("Подробно".into()));
        assert_eq!(
            state["turns"][0]["cards"][0]["translations"]["senior"],
            "Подробно"
        );
        assert!(senior.retry(&mut state, 2).is_none());
        assert_eq!(
            state["turns"][0]["cards"][0]["translations"]["answer"],
            "Готово"
        );
    }
}

// No card identity or text. This path has no archive or translation handle.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GeneratedDisplay {
    turn_id: String,
    revision: u32,
    visible: bool,
    first_line: bool,
    following: bool,
}
impl GeneratedDisplay {
    pub fn record(self, state: &mut Value, ms: u64) {
        if !self.visible
            || !self.first_line
            || (self.following && state.get("liveId").is_some() && state["liveId"] != self.turn_id)
        {
            return;
        }
        if let Some(row) = state["turns"].as_array_mut().and_then(|rows| {
            rows.iter_mut().find(|r| {
                r["turnId"] == self.turn_id
                    && r["revision"] == self.revision
                    && r["luna"]["status"] == "Generated"
                    && r["assistedShownMs"].is_null()
            })
        }) {
            row["assistedShownMs"] = json!(ms);
        }
    }
}
