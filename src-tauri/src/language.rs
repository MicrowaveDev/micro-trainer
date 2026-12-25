//! Text-level routing for the English knowledge library. Only Call updates memory.
use mt_memora_client::Card;

#[derive(Default)]
pub struct Interview {
    previous: Option<&'static str>,
}

fn has_russian(text: &str) -> bool {
    text.chars().any(|c| matches!(c, 'А'..='я' | 'ё' | 'Ё'))
}

impl Interview {
    pub fn target(&mut self, preference: &str, text: &str) -> &'static str {
        match preference {
            "ru" => return "ru",
            "en" => return "en",
            _ => (),
        }
        let mut ru = 0;
        let mut en = 0;
        for word in text
            .split(|c: char| !c.is_alphabetic())
            .filter(|s| !s.is_empty())
        {
            if has_russian(word) {
                ru += 1
            } else if word.is_ascii() && !word.chars().all(|c| c.is_uppercase()) {
                en += 1
            }
        }
        // Acronyms and brief follow-ups should not flip a conversation.
        if ru >= 2 || (ru > 0 && self.previous.is_none()) {
            self.previous = Some("ru")
        } else if ru == 0 && (en >= 3 || self.previous.is_none() && en != 0) {
            self.previous = Some("en")
        }
        self.previous.unwrap_or("en")
    }
}

/// Only the query needs translation before retrieval.
pub fn answers(
    question: &str,
    search: impl FnOnce(&str) -> Result<Vec<Card>, String>,
    translate: impl Fn(&str, &str) -> Result<String, String>,
    current: impl Fn() -> bool,
) -> Result<Vec<Card>, String> {
    let valid = || {
        if current() {
            Ok(())
        } else {
            Err("Request expired".to_string())
        }
    };
    valid()?;
    let query = if has_russian(question) {
        translate(question, "en")?
    } else {
        question.to_owned()
    };
    valid()?;
    let variants = search(&query)?;
    valid()?;
    Ok(variants)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn short_followups_and_overrides() {
        let mut lang = Interview::default();
        for (text, expected) in [
            ("Как работает load balancing?", "ru"),
            ("And DNS?", "ru"),
            ("Почему?", "ru"),
            ("How do you deploy safely?", "en"),
            ("TCP?", "en"),
        ] {
            assert_eq!(lang.target("auto", text), expected);
        }
        assert_eq!(lang.target("ru", "Explain load balancing."), "ru");
        assert_eq!(lang.target("en", "Объясните работу кэша."), "en");
    }
    #[test]
    fn originals_stay_english_and_only_query_goes_to_search() {
        let lib = crate::session::fixture();
        let source = &lib.cards[..2];
        let result = answers(
            "Что такое кэш?",
            |q| {
                assert_eq!(q, "What is a cache?");
                Ok(source.to_vec())
            },
            |_, lang| {
                assert_eq!(lang, "en");
                Ok("What is a cache?".into())
            },
            || true,
        )
        .unwrap();
        assert_eq!(result, source);
        assert_eq!(
            answers(
                "What is a cache?",
                |_| Ok(source.to_vec()),
                |_, _| panic!(),
                || true
            )
            .unwrap(),
            source
        );
        assert!(answers(
            "Что такое кэш?",
            |_| panic!(),
            |_, _| Err("missing".into()),
            || true
        )
        .is_err());
    }
    #[test]
    fn superseded_translation_never_reaches_search() {
        let valid = Cell::new(true);
        assert!(answers(
            "Что такое кэш?",
            |_| panic!(),
            |_, _| {
                valid.set(false);
                Ok("What is a cache?".into())
            },
            || valid.get()
        )
        .is_err())
    }
}

#[test]
#[ignore = "uses the explicitly selected cloud-disabled local Ollama on port 11434"]
fn local_russian_loop() {
    let model = std::env::var("MT_TEST_TRANSLATOR").expect("Choose an installed model");
    let lib = crate::session::fixture();
    let source = &lib.cards[3];
    let result = answers(
        "Как работает балансировка нагрузки?",
        |query| {
            println!("English synthetic query: {query}");
            Ok(mt_memora_client::local_search(query, "", &lib.cards))
        },
        |text, lang| mt_translation::translate(&model, text, lang),
        || true,
    )
    .unwrap();
    assert_eq!(
        result.first().map(|c| &c.block_key),
        Some(&source.block_key)
    );
    let translated = mt_translation::translate(&model, &result[0].answer, "ru").unwrap();
    println!("Russian synthetic answer: {translated}");
    assert!(has_russian(&translated));
    assert!(!has_russian(&source.answer));
}
