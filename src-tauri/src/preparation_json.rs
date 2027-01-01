//! Interview v1. The document id is also the only selectable filename stem.
use super::{dated, slug, Card, Result, FORMAT};
use serde::{Deserialize, Deserializer};
use std::collections::BTreeSet;

fn nullable<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Option<String>, D::Error> {
    Option::deserialize(d)
}

fn present<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Interview {
    version: u8,
    id: String,
    #[serde(deserialize_with = "nullable")]
    company: Option<String>,
    #[serde(deserialize_with = "nullable")]
    role: Option<String>,
    #[serde(deserialize_with = "nullable")]
    language: Option<String>,
    questions: Vec<Question>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Question {
    id: String,
    question: String,
    #[serde(deserialize_with = "nullable")]
    answer: Option<String>,
    #[serde(default, deserialize_with = "present")]
    senior: Option<String>,
    #[serde(default, deserialize_with = "present")]
    example: Option<String>,
    tags: Vec<String>,
}

fn topic(tag: &str) -> bool {
    slug(tag)
        && !matches!(
            tag.to_ascii_lowercase().split_once(['-', '_']).map(|p| p.0),
            Some("company" | "role" | "interview")
        )
}

pub fn parse_json(stem: &str, raw: &str) -> Result<(Vec<String>, Vec<Card>)> {
    let doc: Interview = serde_json::from_str(raw).map_err(|_| FORMAT)?;
    if doc.version != 1
        || !dated(stem)
        || doc.id != stem
        || !(1..=1024).contains(&doc.questions.len())
        || [&doc.company, &doc.role, &doc.language]
            .into_iter()
            .flatten()
            .any(|s| !slug(s))
    {
        return Err(FORMAT);
    }
    let mut base = Vec::new();
    if let Some(company) = doc.company {
        base.push(format!("company:{company}"));
    }
    if let Some(role) = doc.role {
        base.push(format!("role:{role}"));
    }
    base.push(format!("interview:{stem}"));
    let mut ids = BTreeSet::new();
    let mut topics = BTreeSet::new();
    let mut visible = BTreeSet::new();
    let mut cards = Vec::new();
    for q in doc.questions {
        if !slug(&q.id)
            || !ids.insert(q.id.clone())
            || q.tags.len() > 5
            || q.tags.iter().any(|t| !topic(t))
            || q.tags.iter().collect::<BTreeSet<_>>().len() != q.tags.len()
            || [
                Some(&q.question),
                q.answer.as_ref(),
                q.senior.as_ref(),
                q.example.as_ref(),
            ]
            .into_iter()
            .flatten()
            .any(|s| s.is_empty() || s.trim() != s || s.contains('\0'))
        {
            return Err(FORMAT);
        }
        topics.extend(q.tags.iter().cloned());
        if topics.len() > 512 {
            return Err(FORMAT);
        }
        let Some(answer) = q.answer else {
            if q.senior.is_some() || q.example.is_some() {
                return Err(FORMAT);
            }
            continue;
        };
        visible.extend(q.tags.iter().cloned());
        let mut tags = base.clone();
        tags.extend(q.tags);
        cards.push(Card {
            document_key: stem.into(),
            block_key: q.id,
            question: q.question,
            answer,
            senior: q.senior,
            example: q.example,
            tags,
        });
    }
    if cards.is_empty() {
        return Err(FORMAT);
    }
    base.extend(visible);
    Ok((base, cards))
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &str = "2024-02-29-demo";
    const SAMPLE: &str = include_str!("../../contracts/interviews/2024-02-29-demo.json");
    #[test]
    fn contract() {
        let (tags, cards) = parse_json(KEY, SAMPLE).unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(
            tags,
            ["role:backend", "interview:2024-02-29-demo", "queues"]
        );
        assert_eq!(cards[0].tags, tags);
        assert_eq!(cards[0].block_key, "q01");
        assert_eq!(cards[0].senior.as_deref(), Some("Bound the backlog."));
        assert!(parse_json("2024-02-29-other", SAMPLE).is_err());
        assert!(parse_json(KEY, &SAMPLE.replacen('{', r#"{"version":1,"#, 1)).is_err());
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../contracts/interviews/invalid.json")).unwrap();
        for case in cases {
            assert!(parse_json(KEY, &case.to_string()).is_err());
        }
    }
}
