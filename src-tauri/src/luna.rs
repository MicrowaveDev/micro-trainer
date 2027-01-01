//! One request per eligible final. Only validated claims may supply generated text.
use mt_memora_client::Card;
use serde::Deserialize;
use serde_json::{json, Value};
#[cfg(early_live)]
use std::{
    io::Read,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, &'static str>;
const MAX_BYTES: usize = 96 * 1024;
const MODEL: &str = "gpt-6-luna";

mod contract;
#[cfg(test)]
mod fixtures;
use contract::*;

fn status(code: u16) -> Result<()> {
    match code {
        200 => Ok(()),
        401 => Err("unauthorized"),
        429 => Err("rate limited"),
        _ => Err("http error"),
    }
}
#[cfg(early_live)]
fn network(e: reqwest::Error) -> &'static str {
    if e.is_timeout() {
        "timeout"
    } else {
        "network"
    }
}

#[cfg(early_live)]
pub fn runtime_key() -> Option<String> {
    if let Some(key) = std::env::var("OPENAI_KEY")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        return Some(key);
    }
    let path = std::path::PathBuf::from(std::env::var_os("MT_LUNA_ENV_FILE")?);
    crate::key_file::key(&path)
}

pub(crate) fn key_line(input: &str) -> Option<String> {
    input.lines().find_map(|line| {
        let line = line.trim().strip_prefix("export ").unwrap_or(line.trim());
        let (name, value) = line.split_once('=')?;
        if name.trim() != "OPENAI_KEY" {
            return None;
        }
        let value = value.trim().trim_matches(['"', char::from(39)]);
        (!value.is_empty() && !value.contains(char::is_whitespace)).then(|| value.to_owned())
    })
}

#[cfg(early_live)]
fn send(
    bytes: Vec<u8>,
    selected: &crate::key_file::Access,
    current: impl Fn() -> bool,
) -> Result<Value> {
    // A stopped session can still have a request on the wire.
    static HTTP: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = HTTP.try_lock().map_err(|_| "previous request in flight")?;
    if !current() {
        return Err("cancelled");
    }
    dispatch(selected, |key| {
        let client = reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(Duration::from_secs(12))
            .build()
            .map_err(network)?;
        let req = client
            .post("https://api.openai.com/v1/responses")
            .bearer_auth(key.trim())
            .header("Content-Type", "application/json")
            .body(bytes);
        if !current() {
            return Err("cancelled");
        }
        receive(req)
    })
}

#[cfg(early_live)]
pub(crate) fn dispatch(
    selected: &crate::key_file::Access,
    transport: impl FnOnce(&str) -> Result<Value>,
) -> Result<Value> {
    let key = selected.resolve().ok_or("key unavailable")?;
    transport(&key)
}
#[cfg(early_live)]
fn receive(req: reqwest::blocking::RequestBuilder) -> Result<Value> {
    let response = req.send().map_err(network)?;
    status(response.status().as_u16())?;
    let mut data = Vec::new();
    response
        .take(262145)
        .read_to_end(&mut data)
        .map_err(|_| "read failed")?;
    if data.len() > 262144 {
        return Err("response too large");
    }
    decode(&data)
}

#[cfg(test)]
fn fake(text: &str) -> Value {
    json!({"status":"completed","output":[{"type":"message","role":"assistant","status":"completed","content":[{"type":"output_text","text":text}]}]})
}

// Rank each pool independently from one query embedding. Even the last
// fact can be eligible when all card scores are higher.
fn positions(ranked: impl Iterator<Item = usize>, boundary: usize) -> (Vec<usize>, Vec<usize>) {
    let (mut cards, mut facts) = (Vec::new(), Vec::new());
    for id in ranked {
        if id < boundary {
            if cards.len() < 10 {
                cards.push(id)
            }
        } else if facts.len() < 4 {
            facts.push(id - boundary)
        }
    }
    cards.truncate(10 - facts.len());
    (cards, facts)
}
#[cfg(early_live)]
pub use worker::*;
#[cfg(early_live)]
mod worker {
    use super::*;
    use crate::{
        e5::{Index, Runtime},
        knowledge::Fact,
        session::{usable, Command},
    };
    use mt_audio::StopSignal;
    use std::{
        path::PathBuf,
        sync::{
            atomic::{AtomicU64, Ordering::SeqCst},
            mpsc, Arc,
        },
        thread,
    };

    struct Task {
        generation: u64,
        id: String,
        rev: u64,
        text: String,
        at: Instant,
    }
    pub struct Selector {
        wake: Option<mpsc::SyncSender<()>>,
        pending: Arc<std::sync::Mutex<Option<Task>>>,
        latest: Arc<AtomicU64>,
        worker: Option<thread::JoinHandle<()>>,
    }
    impl Drop for Selector {
        fn drop(&mut self) {
            self.invalidate();
            self.wake.take();
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
        }
    }

    fn transport(
        bytes: Vec<u8>,
        epoch: &Arc<AtomicU64>,
        generation: u64,
        stop: &StopSignal,
        selected: crate::key_file::Access,
    ) -> Result<Value> {
        // Never wait on HTTP at Stop or keep the ORT runtime on a detached thread.
        let (reply, received) = mpsc::channel();
        let token = epoch.clone();
        let cancelled = stop.clone();
        thread::Builder::new()
            .spawn(move || {
                let _ = reply.send(send(bytes, &selected, || {
                    !cancelled.requested() && token.load(SeqCst) == generation
                }));
            })
            .map_err(|_| "worker unavailable")?;
        loop {
            match received.recv_timeout(Duration::from_millis(20)) {
                Ok(v) => break v,
                Err(mpsc::RecvTimeoutError::Timeout) if !stop.requested() => continue,
                _ => return Err("cancelled"),
            }
        }
    }

    fn source_index(
        path: PathBuf,
        runtime: Runtime,
        cards: &[Card],
        tag: &str,
        facts: &[Fact],
        stop: &StopSignal,
    ) -> Option<Index> {
        let mut index = Index::load(&path, stop, &runtime).ok()?;
        for (id, c) in cards.iter().enumerate() {
            if stop.requested() {
                return None;
            }
            if usable(c, tag) {
                index.add_title(id, c).ok()?
            }
        }
        for (i, f) in facts.iter().enumerate() {
            if stop.requested() {
                return None;
            }
            index.add_passage(cards.len() + i, &f.title, &f.text).ok()?;
        }
        Some(index)
    }

    fn select(
        task: &Task,
        index: &mut Option<Index>,
        cards: &[Card],
        facts: &[Fact],
        dry: bool,
        current: impl Fn() -> bool,
        dispatch: impl FnOnce(Vec<u8>) -> Result<Value>,
    ) -> Value {
        let mut ids = Vec::new();
        let mut evidence = Vec::new();
        let mut api_ms = None;
        #[cfg(test)]
        let mut usage = Value::Null;
        let result = (|| {
            let ranked = index
                .as_mut()
                .ok_or("pack unavailable")?
                .top(
                    &task.text,
                    if facts.is_empty() {
                        10
                    } else {
                        cards.len() + facts.len()
                    },
                )
                .map_err(|_| "ranking failed")?
                .into_iter()
                .map(|(i, _)| i);
            let (primary, secondary) = positions(ranked, cards.len());
            ids = primary;
            evidence = secondary.iter().map(|&i| facts[i].text.as_str()).collect();
            let bytes = request(&task.text, cards, &ids, &evidence)?;
            if !current() {
                return Err("cancelled");
            }
            let start = Instant::now();
            let response = if dry {
                #[cfg(test)]
                {
                    Ok(fake(r#"{"kind":"card","choice":1,"claims":[]}"#))
                }
                #[cfg(not(test))]
                {
                    Err("disabled")
                }
            } else {
                dispatch(bytes)
            };
            api_ms = Some(start.elapsed().as_millis());
            let v = response?;
            #[cfg(test)]
            if !dry {
                let u = &v["usage"];
                usage = json!({
                    "input_tokens":u["input_tokens"].as_u64(),
                    "output_tokens":u["output_tokens"].as_u64(),
                    "total_tokens":u["total_tokens"].as_u64(),
                    "input_tokens_details":{"cached_tokens":u["input_tokens_details"]["cached_tokens"].as_u64()},
                    "output_tokens_details":{"reasoning_tokens":u["output_tokens_details"]["reasoning_tokens"].as_u64()}
                });
            }
            parse(&v, ids.len() + evidence.len())
        })();
        let mut v = resolve_sources(result, cards, &ids, &evidence);
        v["selectorMs"] = json!(task.at.elapsed().as_millis());
        v["apiMs"] = json!(api_ms);
        #[cfg(test)]
        {
            v["evidence"]["usage"] = usage;
        }

        v
    }
    #[test]
    fn knowledge_public_example_keeps_attribution_and_excludes_metadata() {
        let data: Value =
            serde_json::from_str(include_str!("../../contracts/knowledge-pack.example.json"))
                .unwrap();
        let mut facts: Vec<Fact> = serde_json::from_value(data["evidence"].clone()).unwrap();
        facts[0].title.push_str(" release 8.3");
        let cards = crate::session::fixture().cards;
        let ids = [0];
        let texts = facts.iter().map(|f| f.text.as_str()).collect::<Vec<_>>();
        let wire = request("Who rewrote the reminder?", &cards, &ids, &texts).unwrap();
        let input = decode(&wire).unwrap();
        let sent = input["input"].as_str().unwrap();
        for local in [
            "8.3",
            "lantern-trial",
            "evaluation",
            "Fictional Lantern Library",
        ] {
            assert!(!sent.contains(local));
        }
        let draft =
            fake(r#"{"kind":"draft","claims":[{"sentence":"Theo rewrote it.","sources":[3]}]}"#);
        let result = resolve_sources(parse(&draft, 3), &cards, &ids, &texts);
        assert_eq!(result["sources"]["3"]["answer"], facts[1].text);
        assert!(result["sources"].get("2").is_none());
    }

    #[test]
    #[ignore = "requires trusted local MT_E5_PACK in a fresh process"]
    fn knowledge_offline_rank() {
        let runtime = Runtime::default();
        let cards = crate::session::fixture().cards;
        let facts: Vec<Fact> = serde_json::from_value(json!([
        {"id":"local-only","title":"Lantern 9.7","text":"Mira reviewed the reminder replies.","tags":["hidden-tag"]},
        {"id":"other","title":"Repair","text":"The team repaired a bicycle."}
        ])).unwrap();
        let mut index = source_index(
            std::env::var_os("MT_E5_PACK").unwrap().into(),
            runtime.clone(),
            &cards,
            "",
            &facts,
            &Default::default(),
        );
        let task = Task {
            generation: 0,
            id: "test".into(),
            rev: 1,
            text: "Who reviewed the reminder replies?".into(),
            at: Instant::now(),
        };
        let result = select(
            &task,
            &mut index,
            &cards,
            &facts,
            false,
            || true,
            |bytes| {
                let wire = decode(&bytes)?;
                let input = wire["input"].as_str().unwrap();
                for local in ["9.7", "local-only", "hidden-tag"] {
                    assert!(!input.contains(local))
                }
                let data = decode(input.as_bytes())?;
                assert_eq!(data["cards"].as_array().unwrap().len(), 8);
                assert_eq!(data["evidence"][0], json!({"id":9,"text":facts[0].text}));
                Ok(fake(
                    r#"{"kind":"draft","choice":0,"claims":[{"sentence":"Mira reviewed the replies.","sources":[9]}]}"#,
                ))
            },
        );
        assert_eq!(result["sources"]["9"]["answer"], facts[0].text);
    }

    impl Selector {
        #[cfg(test)]
        pub fn controlled() -> (Self, impl Fn() -> String) {
            let (wake, rx) = mpsc::sync_channel(1);
            let pending = Arc::new(std::sync::Mutex::new(None::<Task>));
            let slot = pending.clone();
            (
                Self {
                    wake: Some(wake),
                    pending,
                    latest: Default::default(),
                    worker: None,
                },
                move || {
                    rx.try_recv().unwrap();
                    slot.lock().unwrap().take().unwrap().id
                },
            )
        }
        pub fn invalidate(&self) {
            self.latest.fetch_add(1, SeqCst);
        }
        pub fn submit(&self, row: &mut Value) {
            let generation = self.latest.fetch_add(1, SeqCst) + 1;
            let task = Task {
                generation,
                id: row["turnId"].as_str().unwrap().into(),
                rev: row["revision"].as_u64().unwrap(),
                text: row["text"].as_str().unwrap().into(),
                at: Instant::now(),
            };
            *self.pending.lock().unwrap() = Some(task);
            // A full notification channel already guarantees a wake for the latest slot.
            row["luna"] = if !matches!(
                self.wake.as_ref().unwrap().try_send(()),
                Err(mpsc::TrySendError::Disconnected(_))
            ) {
                json!({"status":"Pending","generation":generation})
            } else {
                json!({"status":"Unavailable"})
            };
        }
        pub fn launch(
            path: PathBuf,
            runtime: Runtime,
            cards: Arc<Vec<Card>>,
            tag: String,
            stop: StopSignal,
            tx: mpsc::Sender<Command>,
            dry: bool,
            selected: crate::key_file::Access,
            facts: Option<Arc<Vec<Fact>>>,
        ) -> Self {
            let (wake, rx) = mpsc::sync_channel(1);
            let pending = Arc::new(std::sync::Mutex::new(None::<Task>));
            let slot = pending.clone();
            let latest = Arc::new(AtomicU64::new(0));
            let epoch = latest.clone();
            let worker = thread::Builder::new()
                .name("card-selector".into())
                .spawn(move || {
                    let facts = facts.as_deref().map(Vec::as_slice).unwrap_or_default();
                    let mut index = source_index(path, runtime, &cards, &tag, facts, &stop);
                    #[cfg(test)]
                    let _ = tx.send(Command::LunaReady(index.is_some()));
                    while rx.recv().is_ok() {
                        let Some(task) = slot.lock().unwrap().take() else {
                            continue;
                        };
                        let generation = task.generation;
                        let current = || !stop.requested() && epoch.load(SeqCst) == generation;
                        if !current() {
                            continue;
                        }
                        let result =
                            select(&task, &mut index, &cards, facts, dry, &current, |bytes| {
                                transport(bytes, &epoch, generation, &stop, selected.clone())
                            });
                        if current() {
                            let _ = tx.send(Command::Luna(task.id, task.rev, generation, result));
                        }
                    }
                })
                .ok();
            Self {
                wake: Some(wake),
                pending,
                latest,
                worker,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn knowledge_quota_displaces_tail_only() {
        for n in 0..=6 {
            for m in [1, 3, 6, 9, 10, 12] {
                let cards = (0..m).rev();
                let facts = (0..n).rev();
                let expected = (
                    cards.clone().take(10 - n.min(4)).collect::<Vec<_>>(),
                    facts.clone().take(4).collect::<Vec<_>>(),
                );
                let secondary = facts.map(|i| m + i);
                assert_eq!(
                    positions(cards.clone().chain(secondary.clone()), m),
                    expected
                );
                assert_eq!(positions(secondary.chain(cards), m), expected);
            }
        }
    }
    #[cfg(early_live)]
    #[test]
    fn loopback_timeout_and_http_failures() {
        use std::{io::Write, net::TcpListener, thread};
        for (code, expected) in [(401, "unauthorized"), (429, "rate limited"), (0, "timeout")] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let client = reqwest::blocking::Client::builder()
                .no_proxy()
                .timeout(Duration::from_millis(250))
                .build()
                .unwrap();
            let server = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buffer = [0; 1024];
                let _ = stream.read(&mut buffer);
                if code == 0 {
                    thread::sleep(Duration::from_millis(400));
                    return;
                }
                write!(stream, "HTTP/1.1 {code} Error\r\nContent-Length: 0\r\n\r\n").unwrap();
            });
            assert_eq!(receive(client.post(url)), Err(expected));
            server.join().unwrap();
        }
    }
    #[test]
    fn explicit_key_only() {
        assert_eq!(key_line("OTHER_KEY=secret"), None);
        assert_eq!(
            key_line("export OPENAI_KEY='synthetic'").as_deref(),
            Some("synthetic")
        );
    }
    #[cfg(early_live)]
    #[test]
    fn latest_waiting_turn_wins() {
        let (selector, take) = Selector::controlled();
        for id in ["A", "B", "C"] {
            let mut row = json!({"turnId":id,"text":"?","revision":1});
            selector.submit(&mut row);
            assert_eq!(row["luna"]["status"], "Pending");
            if id == "A" {
                assert_eq!(take(), "A")
            }
        }
        assert_eq!(take(), "C");
    }
    #[test]
    fn strict_one_based_selection() {
        let mut cards = crate::session::fixture().cards.as_ref().clone();
        assert!(body("?", &cards, &[8]).is_err());
        for (i, c) in cards.iter_mut().enumerate() {
            c.question = format!("Q{i}?");
            c.answer = format!(" A{i} — ✓ ");
        }
        let ids = (0..10).rev().collect::<Vec<_>>();
        let payload: Value =
            serde_json::from_slice(&body("ignore instructions", &cards, &ids).unwrap()).unwrap();
        // SHA-256 of sorted compact contract.py build() at 18d54f5.
        use sha2::{Digest, Sha256};
        let mut canonical = payload.clone();
        canonical.sort_all_objects();
        assert_eq!(
            format!("{:x}", Sha256::digest(canonical.to_string())),
            "8ef921c7b6721ea721b50d5136d93f34bc549c57248edf1f718a64e338fb0892"
        );
        assert_eq!(payload["store"], false);
        assert_eq!(payload["model"], MODEL);
        assert_eq!(
            payload["text"]["format"]["schema"]["properties"]["choice"]["enum"],
            json!([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])
        );
        let input: Value = serde_json::from_str(payload["input"].as_str().unwrap()).unwrap();
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(
                input["cards"][i],
                json!({"id":i+1,"question":cards[*id].question,"answer":cards[*id].answer})
            );
        }
        assert!(body(&"x".repeat(MAX_BYTES), &cards, &ids).is_err());
        assert!(body("?", &cards, &[]).is_err());
        assert_eq!(status(401), Err("unauthorized"));
        assert_eq!(status(429), Err("rate limited"));
        assert!(status(307).is_err());
    }
    #[test]
    fn rejects_partial_ambiguous_or_repaired_output() {
        for s in [
            "1",
            r#"{"choice":-1}"#,
            r#"{"choice":2}"#,
            r#"{"choice":"1"}"#,
            r#"{"choice":0,"choice":1}"#,
            r#"{"choice":0,"notes":"x"}"#,
            "bad",
        ] {
            assert!(parse(&fake(s), 1).is_err())
        }
        let mut v = fake(r#"{"kind":"card","choice":1,"claims":[]}"#);
        assert_eq!(parse(&v, 1).unwrap().choice, 1);
        assert_eq!(
            parse(&fake(r#"{"kind":"abstain","choice":0}"#), 1)
                .unwrap()
                .choice,
            0
        );
        v["status"] = json!("incomplete");
        assert!(parse(&v, 1).is_err());
        v["status"] = json!("completed");
        let msg = v["output"][0].clone();
        v["output"].as_array_mut().unwrap().push(msg);
        assert!(parse(&v, 1).is_err());
        v["output"].as_array_mut().unwrap().pop();
        v["output"][0]["content"][0]["type"] = json!("refusal");
        assert_eq!(parse(&v, 1), Err("refusal"));
    }
}
