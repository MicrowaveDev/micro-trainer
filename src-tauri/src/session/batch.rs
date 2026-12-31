use super::*;
use std::{env, fs, io::Write, os::unix::fs::OpenOptionsExt};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    cards: Vec<Card>,
    queries: Vec<Query>,
    #[serde(default)]
    tag: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    id: Value,
    text: String,
}

fn path(key: &str) -> PathBuf {
    let p = PathBuf::from(env::var_os(key).expect("missing test path"));
    assert!(p.is_absolute());
    p
}

#[test]
#[ignore = "explicit offline E5 batch or separately authorized metered evaluation"]
fn luna_batch() {
    let batch: Batch = serde_json::from_slice(&fs::read(path("MT_LUNA_INPUT")).expect("input"))
        .expect("invalid batch");
    let lib = crate::local_library(&serde_json::to_string(&batch.cards).unwrap()).unwrap();
    let mut ids = std::collections::HashSet::new();
    assert!(
        !batch.queries.is_empty()
            && batch
                .queries
                .iter()
                .all(|q| (q.id.is_string() || q.id.is_number())
                    && ids.insert(q.id.clone())
                    && !q.text.trim().is_empty()
                    && q.text.trim() == q.text
                    && q.text.chars().count() <= 2000)
    );
    assert!(
        batch.queries.windows(2).all(|p| p[0].text != p[1].text),
        "adjacent duplicate would be deduplicated"
    );
    let paid = env::var("MT_LUNA_PAID").as_deref() == Ok("YES");
    if paid {
        assert_eq!(
            env::var("MT_LUNA_LIMIT")
                .ok()
                .and_then(|v| v.parse::<usize>().ok()),
            Some(batch.queries.len())
        );
        assert!(crate::luna::runtime_key().is_some());
    }
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path("MT_LUNA_OUTPUT"))
        .expect("new output required");
    let mut hub = Hub {
        keys: crate::key_file::Credentials::batch(paid),
        imported: Some(lib),
        import_id: "batch".into(),
        ..Default::default()
    };
    hub.start(Options {
        mode: "typed".into(),
        provider: "import".into(),
        library_id: "batch".into(),
        tag: batch.tag.clone(),
        language: "en".into(),
        early_pack: path("MT_LUNA_RUNTIME"),
        luna: Some(Grant {
            mode: "typed".into(),
            provider: "import".into(),
            revision: "batch".into(),
            tag: batch.tag,
        }),
        paid,
        ..Default::default()
    })
    .unwrap();
    let h = hub.active.as_ref().unwrap();
    let warmup = Instant::now();
    loop {
        let ready = h.snapshot.lock().unwrap()["indexReady"].as_bool();
        if let Some(ok) = ready {
            assert!(ok, "E5 unavailable");
            break;
        }
        assert!(warmup.elapsed() < Duration::from_secs(180));
        thread::sleep(Duration::from_millis(10))
    }
    let mut failed = false;
    for (i, q) in batch.queries.into_iter().enumerate() {
        let start = Instant::now();
        h.commands.send(Command::Ask(q.text)).unwrap();
        let row = loop {
            let row = h.snapshot.lock().unwrap()["turns"][i].clone();
            if !row.is_null() && row["result"] != "Searching…" && row["luna"]["status"] != "Pending"
            {
                break row;
            }
            if start.elapsed() > Duration::from_secs(25) {
                break Value::Null;
            }
            thread::sleep(Duration::from_millis(1));
        };
        let app_ms = start.elapsed().as_millis();
        let luna = &row["luna"];
        let evidence = &luna["evidence"];
        let mut error = evidence["error"].clone();
        if evidence.is_null() {
            error = json!("unknown outcome")
        }
        if paid && error.is_null() && !evidence["usage"]["total_tokens"].is_u64() {
            error = json!("missing usage")
        }
        let local: Vec<_> = row["cards"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| {
                1 + batch
                    .cards
                    .iter()
                    .position(|v| {
                        v.document_key == c["documentKey"] && v.block_key == c["blockKey"]
                    })
                    .unwrap()
            })
            .collect();
        let choice = &evidence["choice"];
        if let Some(code) = choice.as_u64().filter(|n| *n > 0) {
            let id = evidence["candidates"][code as usize - 1].as_u64().unwrap() as usize;
            if luna["card"] != json!(batch.cards[id - 1]) {
                error = json!("mapping mismatch")
            }
        }
        failed = !error.is_null();
        writeln!(out,"{}",json!({"id":q.id,"paid":paid,"candidates":evidence["candidates"],"local":local,"localResult":row["result"],
            "kind":evidence["kind"],"rule":evidence["rule"],"citations":evidence["citations"],"choice":choice,"error":error,"usage":evidence["usage"],"apiMs":luna["apiMs"],"selectorMs":luna["selectorMs"],"appMs":app_ms})).unwrap();
        out.sync_data().unwrap();
        if failed {
            break;
        }
    }
    hub.stop();
    while hub.busy() {
        thread::sleep(Duration::from_millis(5))
    }
    assert!(!failed, "batch stopped on technical failure");
}
