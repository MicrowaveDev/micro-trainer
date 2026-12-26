mod audio;
mod input;
mod private;
mod report;
use input::{Case, Row};
use mt_memora_client::{language, local_search, Card};
use serde_json::{json, Value};
use std::{collections::HashMap, env, time::Instant};

type Result<T> = std::result::Result<T, &'static str>;
fn check(ok: bool) -> Result<()> {
    ok.then_some(()).ok_or("validation failed")
}

fn evaluate(rows: Vec<Row>, case: &Case, cards: &[Card], prepared: bool) -> Vec<Value> {
    let mut lang = language::Interview::default();
    let mut latest: HashMap<String, (u32, usize)> = HashMap::new();
    let mut events: Vec<Value> = Vec::new();
    for row in rows {
        let begin = Instant::now();
        let mut duplicate = false;
        if let Some(&(revision, index)) = latest.get(&row.id) {
            if revision >= row.revision {
                duplicate = true
            } else {
                events[index]["superseded"] = true.into();
            }
        }
        if !duplicate {
            latest.insert(row.id.clone(), (row.revision, events.len()));
        }
        let query = !duplicate
            && row.channel == "Call"
            && (prepared || mt_transcription::should_query(&row.channel, &row.text));
        let mut target = None;
        let mut search_text = None;
        let mut search_us = None;
        let mut top = Vec::new();
        let status = if duplicate {
            "duplicate"
        } else if row.channel != "Call" {
            "mic"
        } else if !query {
            "skipped"
        } else {
            target = Some(lang.target(&case.language, &row.text));
            match language::answers(
                &row.text,
                |q| {
                    search_text = Some(q.to_owned());
                    let start = Instant::now();
                    let result = local_search(q, &case.tag, cards);
                    search_us = Some(start.elapsed().as_micros() as u64);
                    Ok(result)
                },
                |_, _| Err("translation unavailable".into()),
                || true,
            ) {
                Ok(found) if found.is_empty() => "empty",
                Ok(found) => {
                    top = found;
                    "answered"
                }
                Err(_) => "translation_error",
            }
        };
        let first = top.first().map(|c| &c.answer);
        let shown = top.first().map(|card| {
            json!({
                "turnId":row.id, "revision":row.revision, "index":0, "field":"answer",
                "documentKey":card.document_key, "blockKey":card.block_key,
                "translated":false, "simulated":true
            })
        });
        events.push(json!({
            "turnId":row.id, "revision":row.revision, "channel":row.channel,
            "startMs":row.start, "endMs":row.end, "text":row.text, "status":status,
            "superseded":false, "query":query, "language":target, "searchText":search_text,
            "searchUs":search_us, "coreUs":begin.elapsed().as_micros() as u64,
            "first":first, "shown":shown, "top3":top,
            "translation":if status=="translation_error"{"unavailable"}else{"disabled"},
            "source":"local", "gpt":false
        }));
    }
    events
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    check(
        args.len() == 7
            && args[..4] == ["run", "--case", ".", "--input"]
            && args[5..] == ["--engine", "local"],
    )?;
    let mode = args[4].to_str().ok_or("invalid mode")?;
    check(matches!(mode, "transcript" | "questions" | "audio"))?;
    let cwd = env::current_dir().map_err(|_| "case unavailable")?;
    private::directory(&cwd)?;
    private::outside_git(&cwd)?;
    let mut hashes = json!({});
    let case: Case = serde_json::from_str(&input::read("case.json", "case", &mut hashes)?)
        .map_err(|_| "invalid case")?;
    check(
        case.authorized
            && matches!(case.language.as_str(), "en" | "ru" | "auto")
            && !case.roles.is_empty()
            && case
                .roles
                .iter()
                .all(|(role, ch)| !role.trim().is_empty() && matches!(ch.as_str(), "Call" | "Mic")),
    )?;
    let cards = input::cards(&input::read(&case.library, "library", &mut hashes)?)?;
    let labels = match &case.labels {
        Some(name) => input::labels(&input::read(name, "labels", &mut hashes)?, &cards)?,
        None => vec![],
    };
    let mut runtime = json!({});
    let rows = match mode {
        "transcript" => input::markdown(
            &input::read(
                case.transcript.as_deref().ok_or("missing transcript")?,
                "transcript",
                &mut hashes,
            )?,
            &case,
        )?,
        "questions" => {
            check(!labels.is_empty())?;
            labels
                .iter()
                .map(|l| Row {
                    channel: l.channel.clone(),
                    start: l.start_ms,
                    end: l.end_ms,
                    text: l.text.clone(),
                    id: l.id.clone(),
                    revision: 1,
                })
                .collect()
        }
        _ => audio::replay(&case, &mut hashes, &mut runtime)?,
    };
    let events = evaluate(rows, &case, &cards, mode == "questions");
    let manifest = json!({
        "version":env!("CARGO_PKG_VERSION"), "sha256":hashes, "input":mode,
        "language":case.language, "tag":case.tag, "cards":cards.len(),
        "engine":"local", "runtime":runtime, "translation":false, "verified":false,
        "scoresAvailable":false, "events":events.len(), "labels":labels.len()
    });
    report::save(manifest, &events, &labels, mode)
}

fn main() {
    std::panic::set_hook(Box::new(|_| eprintln!("evaluation aborted")));
    if let Err(code) = run() {
        eprintln!("{code}");
        std::process::exit(1)
    }
    println!("evaluation complete");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revisions_and_display_follow_live() {
        let case:Case=serde_json::from_value(json!({"authorized":true,"language":"auto","tag":"topic","roles":{"A":"Call"},"library":"cards"})).unwrap();
        let cards: Vec<Card> = (0..4)
            .map(|i| Card {
                document_key: "d".into(),
                block_key: i.to_string(),
                question: "What is a cache?".into(),
                answer: format!("simple {i}"),
                tags: if i == 3 { vec!["topic".into()] } else { vec![] },
                senior: None,
                example: None,
            })
            .collect();
        let rows = [1, 2, 2, 1]
            .into_iter()
            .map(|revision| Row {
                channel: "Call".into(),
                start: 1,
                end: Some(99),
                text: "What is a cache?".into(),
                id: "voice".into(),
                revision,
            })
            .collect();
        let events = evaluate(rows, &case, &cards, false);
        assert_eq!(events[0]["superseded"], true);
        assert_eq!(
            events[1]["top3"],
            json!(local_search("What is a cache?", "topic", &cards))
        );
        assert_eq!(events[1]["top3"].as_array().unwrap().len(), 3);
        assert_eq!(events[1]["first"], "simple 3");
        assert_eq!(events[1]["shown"]["field"], "answer");
        for e in &events[2..] {
            assert_eq!(e["status"], "duplicate");
            assert!(e["searchText"].is_null());
        }
    }
}
