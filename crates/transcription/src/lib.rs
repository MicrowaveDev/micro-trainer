//! English and Russian turn detection for a session-scoped, background speech worker.
//! Callers supply 16 kHz, mono signed PCM and a common monotonic clock.
//! No audio, hypotheses, or model paths are logged by this crate.
#[cfg(feature = "whisper")]
mod native;
#[cfg(feature = "whisper")]
pub use native::{Speech, SpeechBackend};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub channel: String,
    pub start_ms: u64,
    pub segment_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub turn_id: String,
    pub revision: u32,
    pub query: bool,
}

fn language_code(language: &str) -> Result<&'static str, String> {
    match language {
        "en" => Ok("en"),
        "ru" => Ok("ru"),
        "auto" => Ok("auto"),
        _ => Err("Expected auto, en or ru for speech recognition".into()),
    }
}

fn normalize(text: &str) -> String {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn without_fillers(text: &str) -> impl Iterator<Item = &str> {
    const FILLERS: &[&str] = &[
        "okay",
        "ok",
        "yeah",
        "yes",
        "and",
        "so",
        "well",
        "right",
        "um",
        "uh",
        "sorry",
        "please",
        "ну",
        "и",
        "а",
        "да",
        "нет",
        "ладно",
        "так",
        "окей",
        "угу",
        "хорошо",
        "понятно",
        "верно",
        "пожалуйста",
        "извините",
    ];
    text.split_whitespace()
        .skip_while(|word| FILLERS.contains(word))
}

/// Only final interviewer speech is eligible. Suppress backchannels even
/// when punctuation inferred by Whisper makes them look like questions.
pub fn should_query(channel: &str, text: &str) -> bool {
    if channel != "Call" {
        return false;
    }
    let normalized = normalize(text);
    let mut words = without_fillers(&normalized);
    let Some(first) = words.next() else {
        return false;
    };
    if text.trim_end().ends_with("...") || text.trim_end().ends_with('…') {
        return false;
    }
    if words.next().is_none() {
        let follow_up = normalized.starts_with("а ") || normalized.starts_with("and ");
        return text.trim_end().ends_with('?')
            && (follow_up
                || matches!(
                    first,
                    "как" | "зачем" | "почему" | "когда" | "why" | "how" | "when"
                ));
    }
    text.trim_end().ends_with('?')
        || matches!(
            first,
            "what"
                | "how"
                | "why"
                | "when"
                | "where"
                | "who"
                | "which"
                | "whose"
                | "could"
                | "can"
                | "would"
                | "do"
                | "did"
                | "are"
                | "is"
                | "describe"
                | "explain"
                | "compare"
                | "tell"
                | "give"
                | "design"
                | "show"
                | "outline"
                | "что"
                | "кто"
                | "как"
                | "зачем"
                | "почему"
                | "когда"
                | "где"
                | "сколько"
                | "чем"
                | "какой"
                | "какие"
                | "какая"
                | "какое"
                | "каким"
                | "каких"
                | "какую"
                | "расскажите"
                | "объясните"
                | "опишите"
                | "приведите"
                | "покажите"
                | "сравните"
                | "расскажи"
                | "объясни"
                | "опиши"
                | "можете"
                | "можно"
                | "можешь"
        )
        || normalized.contains("walk me through")
}

#[cfg(any(feature = "whisper", test))]
#[derive(Default)]
struct History {
    last: Option<Turn>,
}

#[cfg(any(feature = "whisper", test))]
impl History {
    fn finalize(&mut self, channel: &str, start_ms: u64, end_ms: u64, text: String) -> Turn {
        let mut next = Turn {
            channel: channel.to_owned(),
            start_ms,
            segment_ms: start_ms,
            end_ms,
            text,
            turn_id: format!("voice-{channel}-{start_ms}"),
            revision: 1,
            query: false,
        };
        if let Some(last) = self.last.as_ref() {
            let recent = start_ms.saturating_sub(last.end_ms) < 1700;
            let normalized = normalize(&next.text);
            let continuation = matches!(
                normalized.split_whitespace().next(),
                Some(
                    "and"
                        | "or"
                        | "under"
                        | "with"
                        | "during"
                        | "for"
                        | "using"
                        | "without"
                        | "или"
                        | "и"
                        | "при"
                        | "с"
                        | "без"
                        | "для"
                        | "на"
                        | "под"
                )
            );
            // An acknowledgement like “И хорошо” should never revise a
            // previous question and issue its request again.
            if recent
                && without_fillers(&normalized).next().is_some()
                && (continuation
                    || last.text.ends_with([',', '-', '…'])
                    || last.text.ends_with("..."))
                && last.text.len() < 2048
            {
                next.start_ms = last.start_ms;
                next.turn_id.clone_from(&last.turn_id);
                next.revision = last.revision + 1;
                next.text = format!(
                    "{} {}",
                    last.text.trim_end_matches("...").trim_end_matches('…'),
                    next.text
                );
            }
        }
        next.query = should_query(channel, &next.text);
        self.last = Some(next.clone());
        next
    }
}

#[cfg(not(feature = "whisper"))]
pub struct Speech {
    _private: (),
}

#[cfg(not(feature = "whisper"))]
impl Speech {
    pub fn load(model: &str, silero: &str) -> Result<Self, String> {
        Self::load_language(model, silero, "en")
    }
    pub fn load_language(_: &str, _: &str, language: &str) -> Result<Self, String> {
        language_code(language)?;
        Err("Local recognition requires a build with the whisper feature".into())
    }
    pub fn push(&mut self, _: &str, _: u64, _: &[i16]) -> Result<Vec<Turn>, String> {
        Err("Local recognition unavailable".into())
    }
    pub fn finish(&mut self) -> Result<Vec<Turn>, String> {
        Err("Local recognition unavailable".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn language_selection_is_explicit() {
        for language in ["auto", "en", "ru"] {
            assert_eq!(language_code(language).unwrap(), language);
            assert!(Speech::load_language("", "", language).is_err());
        }
        assert!(Speech::load_language("", "", "fr")
            .err()
            .unwrap()
            .contains("auto"));
    }
    #[test]
    fn russian_and_mixed_turns() {
        for text in [
            "Ну, да?",
            "Понятно.",
            "Хорошо",
            "Как бы вы…",
            "Я использовал кеш.",
        ] {
            assert!(!should_query("Call", text));
        }
        for text in [
            "Как работает очередь.",
            "А почему?",
            "А retries?",
            "Расскажите про retries",
            "Что такое cache?",
            "Почему?",
        ] {
            assert!(should_query("Call", text));
            assert!(!should_query("Mic", text));
        }
        let mut history = History::default();
        let a = history.finalize("Call", 0, 500, "Как работает cache…".into());
        let b = history.finalize("Call", 1450, 2000, "под нагрузкой?".into());
        assert_eq!(a.turn_id, b.turn_id);
        assert_eq!(b.revision, 2);
        assert_eq!(b.text, "Как работает cache под нагрузкой?");
        assert!(!a.query && b.query);
    }
    #[test]
    fn acknowledgement_does_not_repeat_previous_question() {
        let mut history = History::default();
        let q = history.finalize("Call", 0, 500, "Что такое кеш?".into());
        let reply = history.finalize("Call", 1450, 2000, "И хорошо.".into());
        assert_ne!(q.turn_id, reply.turn_id);
        assert!(q.query && !reply.query);
    }

    #[test]
    fn finals_only_from_interviewer() {
        for text in [
            "Okay?",
            "Um, yeah",
            "Right.",
            "How do you...",
            "I would like to",
        ] {
            assert!(!should_query("Call", text));
        }
        for text in [
            "Walk me through caching.",
            "Sorry, what causes this.",
            "Describe a queue",
            "And how would you test it?",
        ] {
            assert!(should_query("Call", text));
            assert!(!should_query("Mic", text));
        }
    }
    #[test]
    fn short_continuation_revises_then_new_question_splits() {
        let mut history = History::default();
        let a = history.finalize("Call", 0, 500, "How do you deploy...".into());
        let b = history.finalize("Call", 1450, 2000, "without downtime?".into());
        let c = history.finalize("Call", 3000, 3500, "What about monitoring?".into());
        assert_eq!(a.turn_id, b.turn_id);
        assert_eq!(b.revision, 2);
        assert_eq!(b.start_ms, 0);
        assert!(!a.query && b.query);
        assert_ne!(b.turn_id, c.turn_id);
        assert_eq!(c.revision, 1);
    }
}
