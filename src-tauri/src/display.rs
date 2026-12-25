//! A painted library field authorizes one local translation within its session.
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    turn_id: String,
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
        let card = row["cards"].get(self.index).filter(|c| self.matches(c))?;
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
        if !enabled
            || row["translateAnswers"] != true
            || row["language"] != "ru"
            || self.rewrite.is_some()
            || !cached.is_null()
        {
            return None;
        }
        let input = source.to_owned();
        row["cards"][self.index]["translations"][&self.field] = json!({"pending":true});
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
        if slot["pending"] == true {
            *slot = result
                .filter(|s| !s.trim().is_empty())
                .map_or(json!({"error":true}), Value::String);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mt_archive::Archive;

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
            true
        );
        assert!(state["turns"][0]["cards"][0]["translations"].is_null());
        state["turns"][0]["revision"] = json!(2);
        state["turns"][0]["cards"][1]["translations"]["answer"] = json!({"pending":true});
        let before = state.clone();
        event.complete(&mut state, Some("Stale".into()));
        assert_eq!(state, before);
    }
}
