// Only the session worker finalizes review. No live writes or callback logging.
use super::{Job, Options};
use crate::home;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

impl Options {
    pub(super) fn review_enabled(&self) -> bool {
        self.review
            && matches!(self.provider.as_str(), "folder" | "import")
            && matches!(self.mode.as_str(), "typed" | "device")
    }
}

impl Job {
    pub(super) fn finish_review(&mut self, id: &str) {
        if !self.opts.review_enabled() {
            return;
        }
        #[cfg(early_live)]
        let hidden = self
            .early
            .as_mut()
            .and_then(|e| e.review.take())
            .unwrap_or_default();
        #[cfg(not(early_live))]
        let hidden: Vec<Value> = Vec::new();
        // Lexical retries replace the original semantic request at equal revision.
        let records = {
            let state = self.state.lock().unwrap();
            collect(
                hidden
                    .iter()
                    .chain(state["turns"].as_array().into_iter().flatten()),
            )
        };
        let result = snapshot(&self.opts, id, records);
        self.update(|s| s["review"] = result);
    }
}

fn collect<'a>(rows: impl IntoIterator<Item = &'a Value>) -> Vec<Value> {
    let mut latest = HashMap::new();
    for row in rows {
        if row["channel"] != "Call" || row["prefix"] == true || row["partial"] == true {
            continue;
        }
        let (Some(key), Some(rev)) = (row["turnId"].as_str(), row["revision"].as_u64()) else {
            continue;
        };
        let entry = latest.entry(key).or_insert(row);
        if entry["revision"].as_u64() <= Some(rev) {
            *entry = row;
        }
    }
    latest.into_values().filter_map(project).collect()
}

fn snapshot(opts: &Options, id: &str, mut records: Vec<Value>) -> Value {
    if records.is_empty() {
        return json!({"status":"empty"});
    }
    records.sort_by_key(|row| row["startMs"].as_u64());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    for item in &mut records {
        item["sessionId"] = json!(id);
        item["savedAtUnixMs"] = json!(now);
        item["topic"] = json!(opts.tag);
        item["provider"] = json!(opts.provider);
    }
    match opts
        .review_home
        .as_deref()
        .ok_or(())
        .and_then(|home| save(home, id, &records))
    {
        Ok(()) => json!({"status":"saved","count":records.len()}),
        Err(()) => json!({"status":"failed"}),
    }
}

// Hash exactly the cited text. Background facts have no question. This also
// identifies a revision without retaining a file name or transient pack grant.
fn source(card: &Value) -> Value {
    let digest = Sha256::digest(json!([card["question"], card["answer"]]).to_string());
    json!({"kind":if card["background"]==true {"fact"} else {"card"},
        "sha256":format!("{digest:x}")})
}

fn matched(card: &Value) -> Value {
    json!({"status":"matched","answer":card["answer"].as_str(),"source":source(card)})
}

fn project(row: &Value) -> Option<Value> {
    let question = row["text"].as_str()?.trim();
    if question.is_empty() {
        return None;
    }
    let result = row["result"].as_str()?;
    let luna = &row["luna"];
    if result == "Library" && (luna.is_null() || luna["status"] == "Library") {
        return None;
    }
    let local = match result {
        "Skipped" | "Search off" => return None,
        "Library" => matched(&row["cards"][0]),
        "No match" | "GPT" | "Waiting for GPT…" => json!({"status":"miss"}),
        "Searching…" => json!({"status":"interrupted"}),
        "Superseded" | "Request expired" => json!({"status":"superseded"}),
        _ if row["fallback"] == true => json!({"status":"miss"}),
        _ => json!({"status":"failed"}),
    };
    let mut ai = match luna["status"].as_str() {
        Some("Library") => matched(&luna["card"]),
        Some("Generated") => {
            let claims: Vec<_> = luna["claims"]
                .as_array()?
                .iter()
                .map(|claim| {
                    let sources: Vec<_> = claim["sources"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_u64)
                        .filter_map(|pos| luna["sources"].get(pos.to_string()))
                        .map(source)
                        .collect();
                    json!({"sentence":claim["sentence"].as_str(),"sources":sources})
                })
                .collect();
            json!({"status":"draft","claims":claims})
        }
        Some("No match") => json!({"status":"abstained"}),
        Some("Refused") => json!({"status":"refused"}),
        Some("Pending") => json!({"status":"interrupted"}),
        Some("Superseded") => json!({"status":"superseded"}),
        Some(_) => json!({"status":"failed"}),
        None if result == "GPT" => {
            json!({"status":"draft","answer":row["suggestion"]["answer"].as_str(),
            "senior":row["suggestion"]["senior"].as_str(),"example":row["suggestion"]["example"].as_str()})
        }
        None if result == "Waiting for GPT…" => json!({"status":"interrupted"}),
        None if row["fallback"] == true => {
            json!({"status":if result=="No match" {"abstained"} else {"failed"}})
        }
        None => Value::Null,
    };
    copy_times(luna, &mut ai, &["resolvedMs", "apiMs", "selectorMs"]);
    let mut record = json!({"turnId":row["turnId"].as_str(),"revision":row["revision"].as_u64(),
        "input":if row["manual"]==true {"typed"} else {"Call"},
        "question":question,"local":local,"ai":ai});
    copy_times(
        row,
        &mut record,
        &[
            "startMs",
            "endMs",
            "finalMs",
            "resolvedMs",
            "localShownMs",
            "assistedShownMs",
        ],
    );
    Some(record)
}

fn copy_times(from: &Value, to: &mut Value, fields: &[&str]) {
    for &key in fields {
        if let Some(ms) = from[key].as_u64() {
            to[key] = json!(ms);
        }
    }
}

fn save(home_dir: &Path, id: &str, records: &[Value]) -> Result<(), ()> {
    let uuid = Uuid::parse_str(id).map_err(|_| ())?;
    let root = home::base(home_dir).map_err(|_| ())?.join("review");
    home::directory(&root, true).map_err(|_| ())?;
    let dir = root.join(uuid.to_string());
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).map_err(|_| ())?;
    let write = || -> Result<(), ()> {
        if !home::directory(&dir, false).map_err(|_| ())? {
            return Err(());
        }
        let mut file = NamedTempFile::new_in(&dir).map_err(|_| ())?;
        for record in records {
            writeln!(file, "{record}").map_err(|_| ())?;
        }
        file.as_file().sync_all().map_err(|_| ())?;
        file.persist_noclobber(dir.join("suggestions.jsonl"))
            .map_err(|_| ())?;
        Ok(())
    };
    write().inspect_err(|_| {
        let _ = fs::remove_dir(dir);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{fixture, Command, Hub};
    use std::time::{Duration, Instant};

    fn options(home: &Path) -> Options {
        Options {
            review: true,
            review_home: Some(home.into()),
            provider: "import".into(),
            mode: "typed".into(),
            library_id: "test".into(),
            language: "en".into(),
            ..Default::default()
        }
    }

    fn read(home: &Path, id: &str) -> Vec<Value> {
        let dir = home.join("MicroTrainer/review").join(id);
        let path = dir.join("suggestions.jsonl");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o700);
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        }
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[test]
    fn typed_stop_opt_out_repeat_deletion_and_failure() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path();
        let root = home.join("MicroTrainer/review");
        let mut hub = Hub {
            imported: Some(fixture()),
            import_id: "test".into(),
            ..Default::default()
        };
        let mut run = |enabled, broken| {
            let mut opts = options(home);
            opts.review = enabled;
            if broken {
                opts.review_home = None;
            }
            let id = hub.start(opts).unwrap();
            let h = hub.active.as_ref().unwrap();
            let wait = |ready: &dyn Fn(&Value) -> bool| {
                let now = Instant::now();
                loop {
                    let s = h.snapshot.lock().unwrap().clone();
                    if ready(&s) {
                        return s;
                    }
                    assert!(now.elapsed() < Duration::from_secs(5), "{s}");
                    std::thread::sleep(Duration::from_millis(10));
                }
            };
            for (i, q) in ["Zyxxylophone?", "What is a cache?", "Zyxxylophone?"]
                .iter()
                .enumerate()
            {
                h.commands.send(Command::Ask(q.to_string())).unwrap();
                wait(&|s| s["turns"][i]["result"] == if i == 1 { "Library" } else { "No match" });
            }
            assert!(!root.join(&id).exists());
            hub.stop();
            let state = wait(&|s| s["status"] == "Idle" && !hub.busy());
            assert_eq!(state["turns"], json!([]));
            if !enabled {
                assert!(state["review"].is_null());
            } else if broken {
                assert_eq!(state["review"]["status"], "failed");
            } else {
                assert_eq!(state["review"]["count"], 2);
            }
            id
        };
        run(false, false);
        assert!(!root.exists());
        let first = run(true, false);
        let second = run(true, false);
        run(false, false);
        run(true, true);
        assert_eq!(root.read_dir().unwrap().count(), 2);
        let records = read(home, &first);
        assert_eq!(records[0]["input"], "typed");
        assert_ne!(records[0]["turnId"], records[1]["turnId"]);
        assert_eq!(records[0]["sessionId"], first);
        fs::remove_dir_all(root.join(first)).unwrap();
        assert_eq!(read(home, &second).len(), 2);
        assert_eq!(
            hub.imported.unwrap().cards[0].answer,
            fixture().cards[0].answer
        );
    }

    fn row(id: &str) -> Value {
        json!({"channel":"Call","turnId":id,"revision":1,"startMs":4,"text":"How does this work?","result":"No match"})
    }

    #[test]
    fn exclusions_and_latest_revision() {
        let d = tempfile::tempdir().unwrap();
        let mut opts = options(d.path());
        assert!(!Options::default().review);
        for provider in ["direct", "fixture", "off", "browse", "connected"] {
            opts.provider = provider.into();
            assert!(!opts.review_enabled());
        }
        opts.provider = "folder".into();
        for mode in ["replay", "demo"] {
            opts.mode = mode.into();
            assert!(!opts.review_enabled());
        }
        opts.mode = "device".into();
        assert!(opts.review_enabled());
        for (key, value) in [
            ("prefix", json!(true)),
            ("partial", json!(true)),
            ("result", json!("Skipped")),
            ("result", json!("Search off")),
            ("result", json!("Library")),
            ("channel", json!("Mic")),
        ] {
            let mut t = row("negative");
            t[key] = value;
            assert_eq!(snapshot(&opts, "unused", collect(&[t]))["status"], "empty");
        }
        assert!(!d.path().join("MicroTrainer").exists());
        let id = Uuid::new_v4().to_string();
        let mut new = row("a");
        new["revision"] = json!(2);
        new["text"] = json!("Final?");
        new["luna"] = json!({"status":"Library","card":{"answer":"Rescued","question":"hidden"}});
        snapshot(&opts, &id, collect(&[new.clone(), row("a"), new]));
        let records = read(d.path(), &id);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["question"], "Final?");
        assert_eq!(records[0]["local"]["status"], "miss");
        assert_eq!(records[0]["ai"]["answer"], "Rescued");
    }

    #[test]
    fn lexical_retry_replaces_retired_ranking_at_same_revision() {
        let mut pending = row("same");
        pending["result"] = json!("Searching…");
        let mut retry = row("same");
        let records = collect([&pending, &retry]);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["local"]["status"], "miss");
        retry["result"] = json!("Library");
        assert!(collect([&pending, &retry]).is_empty());
    }

    #[test]
    fn outcomes_and_allowlisted_draft_with_local_comparison() {
        let mut t = row("a");
        t["result"] = json!("Library");
        t["cards"] = json!([{"answer":"Local","documentKey":"SECRET"},{"answer":"SECRET"}]);
        t["luna"] = json!({"status":"Generated","apiMs":30,"generation":123,"raw":"SECRET",
            "claims":[{"sentence":"Draft","sources":[2,4],"raw":"SECRET"}],
            "sources":{"2":{"answer":"SECRET","background":true},"4":{"question":"SECRET","answer":"SECRET"},"7":{"answer":"unused"}}});
        let v = project(&t).unwrap();
        assert!(!v.to_string().contains("SECRET"));
        assert!(!v.to_string().contains("generation"));
        assert_eq!(v["local"]["answer"], "Local");
        assert_eq!(v["ai"]["apiMs"], 30);
        let claim = &v["ai"]["claims"][0];
        assert_eq!(claim["sentence"], "Draft");
        assert_eq!(claim["sources"].as_array().unwrap().len(), 2);
        assert_eq!(claim["sources"][0]["kind"], "fact");
        assert_eq!(claim["sources"][1]["kind"], "card");
        assert_ne!(claim["sources"][0]["sha256"], claim["sources"][1]["sha256"]);
        for (status, expected) in [
            ("No match", "abstained"),
            ("Pending", "interrupted"),
            ("Superseded", "superseded"),
            ("Unavailable", "failed"),
            ("Refused", "refused"),
        ] {
            t["luna"] = json!({"status":status});
            assert_eq!(project(&t).unwrap()["ai"]["status"], expected);
        }
        t["luna"] = Value::Null;
        t["result"] = json!("SECRET");
        assert_eq!(project(&t).unwrap()["local"]["status"], "failed");
        t["fallback"] = json!(true);
        let v = project(&t).unwrap();
        assert_eq!(v["local"]["status"], "miss");
        assert_eq!(v["ai"]["status"], "failed");
        assert!(!v.to_string().contains("SECRET"));
        t["result"] = json!("GPT");
        t["suggestion"] = json!({"answer":"Fallback","extra":"SECRET"});
        assert_eq!(project(&t).unwrap()["ai"]["answer"], "Fallback");
    }

    #[test]
    fn fixed_destination_rejects_collisions_and_links() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path();
        let id = Uuid::new_v4().to_string();
        assert!(save(home, "../other", &[]).is_err());
        save(home, &id, &[json!(1)]).unwrap();
        assert!(save(home, &id, &[json!(2)]).is_err());
        assert_eq!(read(home, &id), vec![json!(1)]);
        #[cfg(unix)]
        {
            let root = home.join("MicroTrainer/review");
            fs::rename(&root, home.join("moved")).unwrap();
            std::os::unix::fs::symlink(home.join("moved"), &root).unwrap();
            assert!(save(home, &Uuid::new_v4().to_string(), &[]).is_err());
            assert_eq!(home.join("moved").read_dir().unwrap().count(), 1);
        }
    }

    #[cfg(early_live)]
    #[test]
    fn final_call_ranking_supersession_and_late_reply() {
        use crate::session::tests::early_job;
        use mt_archive::Archive;
        use mt_transcription::Turn;
        use std::sync::Arc;
        let d = tempfile::tempdir().unwrap();
        let mut archive = Archive::start(d.path(), "test", "", "replay").unwrap();
        let (mut job, rank) = early_job();
        job.opts = options(d.path());
        job.opts.mode = "device".into();
        job.early.as_mut().unwrap().review = Some(vec![]);
        let speech = |at: u64, channel: &str, query: bool| {
            Command::Speech(Ok(vec![Turn {
                channel: channel.into(),
                start_ms: at,
                segment_ms: at,
                end_ms: at + 10,
                revision: 1,
                text: if query {
                    "How do you deploy?"
                } else {
                    "Sounds good."
                }
                .into(),
                turn_id: format!("voice-{at}"),
                query,
            }]))
        };
        let send = |job: &mut Job, archive: &mut Archive, cmd| {
            job.tx.send(cmd).unwrap();
            job.commands(Some(archive), true).unwrap();
        };
        send(&mut job, &mut archive, speech(1, "Mic", true));
        send(&mut job, &mut archive, speech(2, "Call", false));
        send(&mut job, &mut archive, Command::Ranked(rank(None)));
        send(&mut job, &mut archive, speech(3, "Call", true));
        send(&mut job, &mut archive, Command::Ranked(rank(None)));
        assert_eq!(job.state.lock().unwrap()["turns"], json!([]));
        send(&mut job, &mut archive, speech(4, "Call", true));
        send(&mut job, &mut archive, Command::Ranked(rank(Some(0))));
        let (selector, take) = crate::luna::Selector::controlled();
        job.opts.selector = Some(Arc::new(selector));
        let reply = |job: &Job, i: usize| {
            let state = job.state.lock().unwrap();
            let t = &state["turns"][i];
            Command::Luna(
                t["turnId"].as_str().unwrap().into(),
                1,
                t["luna"]["generation"].as_u64().unwrap(),
                json!({"status":"Library","card":{"answer":"late"}}),
            )
        };
        send(&mut job, &mut archive, speech(5, "Call", true));
        assert_eq!(take(), "voice-5");
        let old = reply(&job, 1);
        let old_rank = rank(Some(0));
        send(&mut job, &mut archive, speech(6, "Call", true));
        assert_eq!(take(), "voice-6");
        let late = reply(&job, 2);
        send(&mut job, &mut archive, Command::Ranked(old_rank));
        send(&mut job, &mut archive, old);
        job.stop.request();
        send(&mut job, &mut archive, late);
        let id = Uuid::new_v4().to_string();
        job.finish_review(&id);
        let rows = read(d.path(), &id);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["turnId"], "voice-3");
        assert_eq!(rows[0]["local"]["status"], "miss");
        assert_eq!(rows[1]["ai"]["status"], "superseded");
        assert_eq!(rows[2]["ai"]["status"], "interrupted");
        assert_eq!(rows[2]["local"]["status"], "interrupted");
        assert!(!json!(rows).to_string().contains("late"));
    }
}
