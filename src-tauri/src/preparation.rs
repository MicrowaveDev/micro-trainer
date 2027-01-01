#[path = "preparation_json.rs"]
mod json;
use crate::Card;
pub use json::parse_json;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

pub const FORMAT: &str =
    "Unsupported interview format. Check interview JSON or Markdown with matching metadata.";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Deserialize)]
struct Metadata {
    role: String,
    #[serde(default)]
    company: Option<String>,
    #[serde(deserialize_with = "unique_titles")]
    topics: BTreeMap<String, Vec<String>>,
}

fn unique_titles<'de, D: Deserializer<'de>>(
    d: D,
) -> std::result::Result<BTreeMap<String, Vec<String>>, D::Error> {
    struct Titles;
    impl<'de> serde::de::Visitor<'de> for Titles {
        type Value = BTreeMap<String, Vec<String>>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("topics by question")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((title, tags)) = map.next_entry()? {
                if out.insert(title, tags).is_some() {
                    return Err(serde::de::Error::custom(FORMAT));
                }
            }
            Ok(out)
        }
    }
    d.deserialize_map(Titles)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Override {
    company: String,
}

fn slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 160
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

pub fn dated(s: &str) -> bool {
    let Some((date, name)) = s.split_at_checked(11) else {
        return false;
    };
    if !slug(name)
        || !date.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 4 | 7 | 10) {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
    {
        return false;
    }
    let year = date[..4].parse::<usize>().unwrap();
    let month = date[5..7].parse::<usize>().unwrap();
    let day = date[8..10].parse::<usize>().unwrap();
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    year > 0
        && day > 0
        && day
            <= match month {
                2 if leap => 29,
                2 => 28,
                4 | 6 | 9 | 11 => 30,
                1..=12 => 31,
                _ => 0,
            }
}

fn answers(body: &str) -> Result<(String, Option<String>, Option<String>)> {
    let body = body.trim();
    if body.is_empty() {
        return Err(FORMAT);
    }
    if !body.starts_with("**Simple:**") {
        return Ok((body.to_owned(), None, None));
    }
    let mut parts: [Option<String>; 3] = Default::default();
    let mut current = 0;
    for line in body.lines() {
        let mut content = line;
        for (index, marker) in ["**Simple:**", "**Senior:**", "**Example:**"]
            .iter()
            .enumerate()
        {
            if let Some(text) = line.strip_prefix(marker) {
                if index < current || parts[index].is_some() {
                    return Err(FORMAT);
                }
                current = index;
                content = text.trim_start();
                break;
            }
        }
        let part = parts[current].get_or_insert_with(String::new);
        if !part.is_empty() {
            part.push('\n')
        }
        part.push_str(content);
    }
    let [simple, senior, example] = parts.map(|part| part.map(|s| s.trim().to_owned()));
    if [&simple, &senior, &example]
        .iter()
        .any(|s| s.as_deref() == Some(""))
    {
        return Err(FORMAT);
    }
    Ok((simple.ok_or(FORMAT)?, senior, example))
}

// Accept an intentionally small Markdown subset. A malformed heading or
// fenced example must never silently become part of the preceding answer.
fn heading(line: &str) -> Result<Option<(usize, &str)>> {
    let text = line.trim_start();
    let rest = text.trim_start_matches('#');
    let level = text.len() - rest.len();
    if level == 0 || (level == 1 && !rest.is_empty() && !rest.starts_with(char::is_whitespace)) {
        return Ok(None);
    }
    if level > 6
        || text != line
        || !rest.starts_with(' ')
        || rest[1..].trim() != &rest[1..]
        || rest.len() == 1
    {
        return Err(FORMAT);
    }
    Ok(Some((level, &rest[1..])))
}

fn excluded(section: &str) -> bool {
    let lower = section.to_ascii_lowercase();
    let words = lower
        .split(|c: char| !c.is_ascii_alphabetic())
        .collect::<Vec<_>>();
    words.iter().any(|w| {
        matches!(
            *w,
            "notes" | "note" | "private" | "interviewer" | "interviewers"
        )
    }) || lower.contains("questions to ask")
        || lower.contains("questions for them")
}

fn ambiguous(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let clean = lower.replace(['*', '_'], "");
    [
        "note:",
        "notes:",
        "private:",
        "private note",
        "personal note",
        "interviewer:",
        "questions to ask",
        "questions for the interviewer",
        "questions to the interviewer",
    ]
    .iter()
    .any(|marker| clean.contains(marker))
}

fn metadata(stem: &str, meta: &str, extra: Option<&str>) -> Result<Metadata> {
    let mut data: Metadata = serde_json::from_str(meta).map_err(|_| FORMAT)?;
    if let Some(raw) = extra {
        data.company = Some(
            serde_json::from_str::<Override>(raw)
                .map_err(|_| FORMAT)?
                .company,
        );
    }
    if !dated(stem) || !slug(&data.role) || data.company.as_deref().is_some_and(|s| !slug(s)) {
        return Err(FORMAT);
    }
    if data.topics.is_empty() || data.topics.len() > 1024 {
        return Err(FORMAT);
    }
    for raw in data.topics.values() {
        for tag in raw {
            if tag.is_empty()
                || tag.trim() != tag
                || tag.chars().any(char::is_control)
                || matches!(
                    tag.trim_start_matches('#')
                        .split_once([':', '/', '.', '_', '-'])
                        .map(|(s, _)| s.trim().to_ascii_lowercase())
                        .as_deref(),
                    Some("company" | "role" | "interview")
                )
            {
                return Err(FORMAT);
            }
        }
    }
    Ok(data)
}

pub fn catalog_tags(stem: &str, meta: &str, extra: Option<&str>) -> Result<Vec<String>> {
    let data = metadata(stem, meta, extra)?;
    let mut tags = std::collections::BTreeSet::new();
    for tag in data.topics.into_values().flatten() {
        if tag.len() > 512 {
            return Err(FORMAT);
        }
        tags.insert(tag);
        if tags.len() > 512 {
            return Err(FORMAT);
        }
    }
    let mut result = vec![];
    if let Some(company) = data.company {
        result.push(format!("company:{company}"))
    }
    result.push(format!("role:{}", data.role));
    result.push(format!("interview:{stem}"));
    result.extend(tags);
    Ok(result)
}

pub fn parse(stem: &str, md: &str, meta: &str, extra: Option<&str>) -> Result<Vec<Card>> {
    let mut data = metadata(stem, meta, extra)?;
    if md.contains("<!--") || md.contains("-->") || md.contains("```") || md.contains("~~~") {
        return Err(FORMAT);
    }
    let mut cards = Vec::new();
    let mut skip_level = None;
    let mut lines = md.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((level, title)) = heading(line)? else {
            continue;
        };
        if let Some(parent) = skip_level {
            if level > parent {
                continue;
            }
            skip_level = None;
        }
        if level != 3 || !title.starts_with(|c: char| c.is_ascii_digit()) {
            if excluded(title) {
                skip_level = Some(level)
            }
            continue;
        }

        let (number, title) = title.split_once(". ").ok_or(FORMAT)?;
        let n = cards.len() + 1;
        if n > 1024 || number != n.to_string() || title.is_empty() || title.trim() != title {
            return Err(FORMAT);
        }
        let raw = data.topics.remove(title).ok_or(FORMAT)?;
        let mut tags = Vec::new();
        if let Some(company) = &data.company {
            tags.push(format!("company:{company}"))
        }
        tags.push(format!("role:{}", data.role));
        tags.push(format!("interview:{stem}"));
        tags.extend(raw);
        let mut body = String::new();
        while let Some(&line) = lines.peek() {
            if heading(line)?.is_some() {
                break;
            }
            if ambiguous(line) {
                return Err(FORMAT);
            }
            lines.next();
            body.push_str(line);
            body.push('\n');
        }
        let (answer, senior, example) = answers(&body)?;
        cards.push(Card {
            document_key: stem.into(),
            block_key: format!("q{n:02}"),
            question: title.into(),
            answer,
            senior,
            example,
            tags,
        });
    }
    if !data.topics.is_empty() || cards.is_empty() {
        return Err(FORMAT);
    }
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &str = "2024-02-29-practice";
    #[test]
    fn full_document() {
        let mut md = String::from("# Title\n## Introduction\n### Notes\nSkip this\n");
        let mut topics = serde_json::Map::new();
        for n in 1..=29 {
            if n == 29 {
                md.push_str("## Questions to the interviewer\n- One?\n- Two?\n## Close\n")
            }
            md.push_str(&format!("### {n}. Why {n}?\n\nCafé — {n}.\n\nMore.\n"));
            topics.insert(format!("Why {n}?"), serde_json::json!(["one", "topic:two"]));
        }
        let meta =
            serde_json::json!({"role":"dev_ops","company":"old","topics":topics}).to_string();
        let cards = parse(KEY, &md, &meta, Some(r#"{"company":"example"}"#)).unwrap();
        assert_eq!(cards.len(), 29);
        assert_eq!(cards[0].block_key, "q01");
        assert_eq!(cards[27].answer, "Café — 28.\n\nMore.");
        assert_eq!(cards[28].block_key, "q29");
        assert_eq!(
            cards[28].tags,
            [
                "company:example",
                "role:dev_ops",
                "interview:2024-02-29-practice",
                "one",
                "topic:two"
            ]
        );
        assert!(parse(KEY, &md[..md.find("### 29").unwrap()], &meta, None).is_err());
    }
    #[test]
    fn private_and_ambiguous_sections() {
        let meta = r#"{"role":"test","topics":{"Why?":[],"Closing?":[]}}"#;
        let md="### 1. Why?\n#include <header>\n## Private notes\n### 2. Hidden?\nSecret\n## Questions for the interviewer\n### 2. Ask?\nAlso secret\n## Wrap up\n### 2. Closing?\nDone";
        let cards = parse(KEY, md, meta, None).unwrap();
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].answer, "#include <header>");
        assert_eq!(cards[1].answer, "Done");
        for bad in [
            "Note: secret",
            "**Private notes:** secret",
            "Answer. <!-- hidden -->",
            "~~~\n### 2. Example?\n~~~",
            "```md\n### 2. Example?\n```",
            " ### 2. Faux?",
            "###2. Invalid",
            "###  2. Invalid",
        ] {
            assert!(parse(KEY, &md.replace("#include <header>", bad), meta, None).is_err());
        }
    }

    #[test]
    fn variants_and_invalid_data() {
        let meta = r#"{"role":"test","topics":{"Why?":["work"]}}"#;
        let md = "### 1. Why?\n\n**Simple:** A\n**Senior:** B\n**Example:** C";
        let c = &parse(KEY, md, meta, None).unwrap()[0];
        assert_eq!(c.tags[0], "role:test");
        assert_eq!(c.senior.as_deref(), Some("B"));
        assert_eq!(
            parse(KEY, "### 1. Why?\nA\n#hashtag\nB\n## End", meta, None).unwrap()[0].answer,
            "A\n#hashtag\nB"
        );
        let plain = "A.\n\nExample: B";
        assert_eq!(answers(plain).unwrap().0, plain);
        assert!(answers("**Simple:** One").unwrap().1.is_none());
        assert_eq!(
            answers("**Simple:** One\n**Example:** Two")
                .unwrap()
                .2
                .as_deref(),
            Some("Two")
        );
        assert_eq!(
            answers("**Simple:** One\n**Senior:** Two")
                .unwrap()
                .1
                .as_deref(),
            Some("Two")
        );
        for bad in [
            "### 1. Why?\n## Next",
            "### 2. Why?\nA",
            "### 1. Why?\n**Simple:**",
            "### 1. Why?\nA\n### 2. Why?\nB",
        ] {
            assert!(parse(KEY, bad, meta, None).is_err());
        }
        for bad in [
            "company:other",
            "Role:x",
            "#company/x",
            "COMPANY.x",
            "role_x",
            "role-x",
            "interview:x",
            "",
        ] {
            assert!(parse(KEY, md, &meta.replace("work", bad), None).is_err());
        }
        assert!(parse(
            KEY,
            md,
            &meta.replace("\"Why?\":", "\"Why?\":[],\"Why?\":"),
            None
        )
        .is_err());
        assert!(parse(KEY, md, meta, Some(r#"{"company":"test","role":"x"}"#)).is_err());
        assert!(!dated("2025-02-29-invalid"));
    }
}
