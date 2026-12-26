use super::{check, private, Result};
use mt_memora_client::Card;
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    io::Read,
};

#[derive(Deserialize)]
pub struct Case {
    pub authorized: bool,
    pub roles: HashMap<String, String>,
    pub language: String,
    pub tag: String,
    pub library: String,
    pub transcript: Option<String>,
    pub labels: Option<String>,
    pub call: Option<String>,
    pub mic: Option<String>,
    pub whisper: Option<String>,
    pub silero: Option<String>,
}

pub fn read(name: &str, kind: &str, hashes: &mut Value) -> Result<String> {
    let mut s = String::new();
    private::open(name)?
        .read_to_string(&mut s)
        .map_err(|_| "input read failed")?;
    use sha2::{Digest, Sha256};
    hashes[kind] = format!("{:x}", Sha256::digest(s.as_bytes())).into();
    Ok(s)
}

pub fn cards(data: &str) -> Result<Vec<Card>> {
    let cards: Vec<Card> = serde_json::from_str(data).map_err(|_| "invalid library")?;
    let mut keys = HashSet::new();
    check(!cards.is_empty())?;
    for c in &cards {
        check(
            !c.document_key.trim().is_empty()
                && !c.block_key.trim().is_empty()
                && !c.question.trim().is_empty()
                && keys.insert((&c.document_key, &c.block_key)),
        )?;
    }
    Ok(cards)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    pub id: String,
    pub text: String,
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub turn: Option<usize>,
    #[serde(default = "call")]
    pub channel: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
fn call() -> String {
    "Call".into()
}

pub fn labels(data: &str, cards: &[Card]) -> Result<Vec<Label>> {
    let mut ids = HashSet::new();
    data.lines()
        .map(|line| {
            let l: Label = serde_json::from_str(line).map_err(|_| "invalid label")?;
            check(
                !l.id.trim().is_empty()
                    && ids.insert(l.id.clone())
                    && !l.text.trim().is_empty()
                    && l.turn != Some(0)
                    && matches!(l.channel.as_str(), "Call" | "Mic")
                    && l.end_ms.is_none_or(|e| e > l.start_ms),
            )?;
            if let Some(keys) = l.extra.get("acceptable") {
                for key in keys.as_array().ok_or("label keys")? {
                    check(cards.iter().any(|c| {
                        key["documentKey"] == c.document_key && key["blockKey"] == c.block_key
                    }))?;
                }
            }
            Ok(l)
        })
        .collect()
}

pub struct Row {
    pub channel: String,
    pub start: u64,
    pub end: Option<u64>,
    pub text: String,
    pub id: String,
    pub revision: u32,
}

pub fn markdown(data: &str, case: &Case) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    let mut previous = 0;
    for line in data.lines() {
        let Some((prefix, text)) = line.strip_prefix("**").and_then(|v| v.split_once("** — "))
        else {
            continue;
        };
        let Some((stamp, role)) = prefix.split_once(" · ") else {
            continue;
        };
        let (min, sec) = stamp.split_once(':').ok_or("invalid time")?;
        check(
            min.len() >= 2
                && sec.len() == 2
                && min.bytes().chain(sec.bytes()).all(|b| b.is_ascii_digit()),
        )?;
        let sec = sec.parse::<u64>().map_err(|_| "invalid seconds")?;
        let start = min
            .parse::<u64>()
            .ok()
            .and_then(|m| m.checked_mul(60))
            .and_then(|m| m.checked_add(sec))
            .and_then(|s| s.checked_mul(1000))
            .ok_or("invalid minutes")?;
        check(sec < 60 && start >= previous && !text.trim().is_empty())?;
        previous = start;
        rows.push(Row {
            channel: case.roles.get(role).ok_or("unknown role")?.clone(),
            start,
            end: None,
            text: text.trim().into(),
            id: format!("turn-{}", rows.len() + 1),
            revision: 1,
        });
    }
    check(!rows.is_empty())?;
    Ok(rows)
}
