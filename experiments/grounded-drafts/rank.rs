// Appended only to an isolated copy of the desktop E5 module.
#[test]
#[ignore = "requires a trusted local E5 pack and isolated fixtures"]
fn grounded_rank() -> Result<()> {
    use serde::Deserialize;
    use serde_json::json;
    use std::{env, time::Instant};

    #[derive(Deserialize)]
    struct Input {
        id: usize,
        question: String,
        answer: String,
    }
    #[derive(Deserialize)]
    struct Query {
        id: String,
        question: String,
    }

    let study = std::path::PathBuf::from(env::var("MT_STUDY")?);
    let cards: Vec<Input> = serde_json::from_slice(&fs::read(study.join("cards.json"))?)?;
    let queries: Vec<Query> = serde_json::from_slice(&fs::read(study.join("cases.json"))?)?;
    let runtime = Runtime::default();
    let start = Instant::now();
    let mut index = Index::load(
        Path::new(&env::var("MT_E5_PACK")?),
        &Default::default(),
        &runtime,
    )?;
    let mut timing = json!({"load_us": start.elapsed().as_micros()});
    let mut rows: Vec<_> = queries.iter().map(|q| json!({"id": q.id})).collect();

    for stage in ["title", "full"] {
        index.docs.clear();
        let start = Instant::now();
        for c in &cards {
            let card = Card {
                document_key: String::new(),
                block_key: c.id.to_string(),
                question: c.question.clone(),
                answer: c.answer.clone(),
                senior: None,
                example: None,
                tags: vec![],
            };
            if stage == "title" {
                index.add_title(c.id, &card)?;
            } else {
                index.add(c.id, &card)?;
            }
        }
        let build = start.elapsed().as_micros();
        let mut times = Vec::new();
        for (row, q) in rows.iter_mut().zip(&queries) {
            let start = Instant::now();
            let hits = index.top(&q.question, 10)?;
            times.push(start.elapsed().as_micros());
            row[stage] = json!(hits.iter().map(|h| h.0).collect::<Vec<_>>());
        }
        timing[stage] = json!({"build_us":build,"query_us":times});
    }
    fs::write(study.join("timing.json"), serde_json::to_vec(&timing)?)?;
    fs::write(study.join("ranks.json"), serde_json::to_vec(&rows)?)?;
    Ok(())
}
