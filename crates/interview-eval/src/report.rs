use super::{input::Label, private, Result};
use serde_json::{json, Value};
use std::collections::HashSet;

fn matches(l: &Label, e: &Value, index: usize, mode: &str) -> bool {
    if e["channel"] != l.channel || e["superseded"] == true || e["status"] == "duplicate" {
        return false;
    }
    match mode {
        "questions" => l.id == e["turnId"],
        "transcript" => Some(index + 1) == l.turn,
        _ => l.end_ms.is_some_and(|end| {
            let finish = e["endMs"].as_u64().unwrap();
            finish.abs_diff(end) <= 2000
                && finish > l.start_ms
                && e["startMs"].as_u64().unwrap() < end
        }),
    }
}

fn align(events: &[Value], labels: &[Label], mode: &str) -> Vec<Value> {
    let mut used = HashSet::new();
    let mut results = Vec::new();
    for l in labels {
        let mut candidates: Vec<_> = events
            .iter()
            .enumerate()
            .filter(|(i, e)| matches(l, e, *i, mode))
            .collect();
        candidates.sort_by_key(|(_, e)| {
            l.end_ms
                .unwrap_or_default()
                .abs_diff(e["endMs"].as_u64().unwrap_or_default())
        });
        let (event, reason) = match candidates.first().copied() {
            Some((index, event)) if used.insert(index) => {
                (Some(event), event["status"].as_str().unwrap())
            }
            Some(_) => (None, "shared_turn_review"),
            None if mode == "audio" && l.end_ms.is_none() => (None, "unverified_end"),
            None => (None, "unmatched"),
        };
        let ids: Vec<_> = candidates.iter().map(|(_, e)| &e["turnId"]).collect();
        results.push(json!({
            "id":l.id, "text":l.text, "channel":l.channel, "turn":l.turn,
            "startMs":l.start_ms, "endMs":l.end_ms, "reference":l.extra, "event":event,
            "reason":reason, "candidates":ids, "verdict":"unverified"
        }));
    }
    results
}

fn lines(rows: &[Value]) -> String {
    rows.iter().map(|v| format!("{v}\n")).collect()
}

// Numeric entities prevent inline Markdown, autolinks, HTML and table delimiters.
fn cell(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' {
                c.to_string()
            } else {
                format!("&#{};", c as u32)
            }
        })
        .collect()
}
fn table(rows: &[Value], questions: bool) -> String {
    let mut out=String::from("\n| ID | Input | Recognized / replayed | Decision | First Simple | Top 3 in order |\n|---|---|---|---|---|---|\n");
    for r in rows {
        let (id, e, status) = if questions {
            (&r["id"], &r["event"], &r["reason"])
        } else {
            (&r["turnId"], r, &r["status"])
        };
        let show = |v: &Value| cell(v.as_str().unwrap_or("—"));
        let titles = e["top3"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| show(&c["question"]))
            .collect::<Vec<_>>()
            .join(" / ");
        let suffix = if e["superseded"] == true {
            " (superseded)"
        } else {
            ""
        };
        out.push_str(&format!(
            "| {} | {} | {} | {}{} | {} | {} |\n",
            show(id),
            show(&r["text"]),
            show(&e["text"]),
            show(status),
            suffix,
            show(&e["first"]),
            titles
        ));
    }
    out
}
pub fn save(manifest: Value, events: &[Value], labels: &[Label], mode: &str) -> Result<()> {
    let questions = align(events, labels, mode);
    let mut md=String::from("# Offline lexical replay\n\nUnverified. Original Simple is simulated. No translation, server, GPT, screen or real-time measurements. No correctness or latency verdict. Inspect all events for extra turns and revisions. See events.jsonl for full styles and timings.\n");
    let mut counts = std::collections::BTreeMap::new();
    for event in events {
        *counts
            .entry(event["status"].as_str().unwrap())
            .or_insert(0usize) += 1;
    }
    md.push_str(&format!(
        "\n{} events, {} reference rows.\n",
        events.len(),
        questions.len()
    ));
    for (status, count) in counts {
        md.push_str(&format!("\n- {status} {count}"));
    }
    md.push('\n');
    if !questions.is_empty() {
        md.push_str("\n## Reference questions\n");
        md.push_str(&table(&questions, true));
    } else {
        md.push_str("\nNo reference labels. Question coverage unknown.\n");
    }
    md.push_str("\n## All events\n");
    md.push_str(&table(events, false));
    private::publish([
        ("manifest.json", format!("{manifest:#}")),
        ("events.jsonl", lines(events)),
        ("questions.jsonl", lines(&questions)),
        ("report.md", md),
    ])
}

#[test]
fn audio_requires_a_verified_end_and_latest_revision() {
    let events = vec![
        json!({"channel":"Call","turnId":"x","startMs":0,"endMs":200,"superseded":true}),
        json!({"channel":"Mic","turnId":"y","startMs":0,"endMs":200}),
        json!({"channel":"Call","turnId":"x","startMs":0,"endMs":300,"revision":2,"status":"empty"}),
    ];
    let labels = crate::input::labels(
        r#"{"id":"a","text":"a","startMs":0,"approxEndMs":200}
{"id":"b","text":"b","startMs":0,"endMs":200}
{"id":"c","text":"c","startMs":0,"endMs":2400}"#,
        &[],
    )
    .unwrap();
    let results = align(&events, &labels, "audio");
    assert_eq!(results[0]["reason"], "unverified_end");
    assert_eq!(results[1]["event"]["revision"], 2);
    assert_eq!(results[2]["reason"], "unmatched");
}
