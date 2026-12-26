//! Debug replay only. The session never waits for the selector or its pipes.
use crate::session::Command;
use mt_memora_client::Card;
use serde_json::{json, Value};
use std::{
    io::{self, BufRead, Write},
    sync::{mpsc, Arc, OnceLock},
    thread,
    time::Instant,
};

#[derive(Clone)]
pub struct Probe {
    output: mpsc::Sender<Value>,
    pub start: Arc<OnceLock<Instant>>,
    pub select: bool,
    pub pending: Option<Value>,
}

impl Probe {
    pub fn new(select: bool) -> Self {
        let (output, events) = mpsc::channel::<Value>();
        thread::spawn(move || {
            for event in events {
                if writeln!(io::stdout(), "MT {event}").is_err() {
                    break;
                }
            }
        });
        Self {
            output,
            start: Default::default(),
            select,
            pending: None,
        }
    }

    pub fn emit(&self, mut event: Value) {
        event["ms"] = json!(self.start.get().map(|t| t.elapsed().as_millis()));
        let _ = self.output.send(event);
    }

    pub fn expire(&mut self, ms: u64, reason: &str) {
        if let Some(t) = self.pending.take() {
            self.emit(json!({"event":"expired","turnId":t["turnId"],"revision":t["revision"],"status":reason,"elapsedMs":ms.saturating_sub(t["finalMs"].as_u64().unwrap())}));
        }
    }

    pub fn listen(&self, tx: mpsc::Sender<Command>) {
        if self.select {
            thread::spawn(move || {
                for line in io::stdin().lock().lines().map_while(Result::ok) {
                    if let Ok(v) = serde_json::from_str(&line) {
                        if tx.send(Command::Decision(v)).is_err() {
                            break;
                        }
                    }
                }
            });
        }
    }
}

pub fn decide(row: &mut Value, v: &Value, cards: &[Card], ms: u64) -> &'static str {
    if row["turnId"] != v["turnId"]
        || row["revision"] != v["revision"]
        || row["result"] != "Searching…"
    {
        return "stale";
    }
    let status = if ms.saturating_sub(row["finalMs"].as_u64().unwrap()) >= 2000 {
        "timeout"
    } else {
        match v["choice"].as_str() {
            Some("WAIT") => "wait",
            Some("SKIP") => "skip",
            Some("1" | "2" | "3" | "4" | "5") => {
                let Some(ids) = v["indices"].as_array().filter(|a| a.len() == 5) else {
                    return invalid(row, ms);
                };
                let mut unique = std::collections::HashSet::new();
                if !ids.iter().all(|i| {
                    i.as_u64()
                        .is_some_and(|n| n < cards.len() as u64 && unique.insert(n))
                }) {
                    return invalid(row, ms);
                }
                let index = v["choice"].as_str().unwrap().parse::<usize>().unwrap() - 1;
                row["cards"] = json!([cards[ids[index].as_u64().unwrap() as usize]]);
                "show"
            }
            _ => "invalid",
        }
    };
    row["resolvedMs"] = json!(ms);
    row["result"] = json!(if status == "show" {
        "Library"
    } else {
        "No match"
    });
    status
}

fn invalid(row: &mut Value, ms: u64) -> &'static str {
    row["resolvedMs"] = json!(ms);
    row["result"] = json!("No match");
    "invalid"
}

#[test]
fn selection_is_single_use_and_bound_to_the_current_revision() {
    let cards = crate::session::fixture().cards;
    let row = json!({"turnId":"t","revision":2,"finalMs":100,"result":"Searching…","cards":[]});
    let valid = json!({"turnId":"t","revision":2,"indices":[3,2,4,0,1],"choice":"2"});
    for (field, value, expected) in [
        ("revision", json!(1), "stale"),
        ("turnId", json!("old"), "stale"),
        ("choice", json!("2."), "invalid"),
        ("choice", json!("6"), "invalid"),
        ("choice", json!("WAIT"), "wait"),
        ("choice", json!("SKIP"), "skip"),
        ("indices", json!([0, 1, 1, 3, 4]), "invalid"),
        ("indices", json!([0, 10000, 2, 3, 4]), "invalid"),
    ] {
        let mut v = valid.clone();
        v[field] = value;
        let mut pending = row.clone();
        assert_eq!(decide(&mut pending, &v, &cards, 300), expected);
        assert_eq!(pending["cards"], json!([]));
    }
    assert_eq!(decide(&mut row.clone(), &valid, &cards, 2100), "timeout");
    let mut pending = row;
    assert_eq!(decide(&mut pending, &valid, &cards, 2099), "show");
    assert_eq!(pending["cards"], json!([cards[2]]));
    assert_eq!(decide(&mut pending, &valid, &cards, 2099), "stale");
}
