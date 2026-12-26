//! Text-level routing for the English knowledge library. Only Call updates memory.
use crate::Card;

#[derive(Default)]
pub struct Interview {
    previous: Option<&'static str>,
}

pub fn has_russian(text: &str) -> bool {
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
