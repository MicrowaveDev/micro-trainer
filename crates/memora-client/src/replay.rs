// Fixed synthetic responses. Each document deliberately reuses the same block key.
use super::*;
use serde_json::json;

fn library() -> Vec<Card> {
    [
        (
            "orbit",
            "How do you monitor latency?",
            "Track p99 by route.",
        ),
        (
            "fern",
            "How do you monitor latency?",
            "Graph request duration.",
        ),
        (
            "queue",
            "Why use a queue?",
            "Buffer work during traffic spikes.",
        ),
        ("pending", "How much does storage cost?", "  "),
    ]
    .into_iter()
    .map(|(doc, question, answer)| Card {
        document_key: doc.into(),
        block_key: "k".into(),
        question: question.into(),
        answer: answer.into(),
        tags: vec![doc.into()],
        senior: None,
        example: None,
    })
    .collect()
}

fn response(docs: &[&str]) -> Search {
    let snippets: Vec<_> = docs
        .iter()
        .map(|doc| {
            json!({
                "type": if *doc == "project" { "project" } else { "questions_answers" },
                "documentKey": doc, "blockKey": "k", "text": "cut", "truncated": true
            })
        })
        .collect();
    serde_json::from_value(json!({"snippets":snippets})).unwrap()
}

fn keys(cards: &[Card]) -> Vec<&str> {
    cards.iter().map(|c| c.document_key.as_str()).collect()
}

#[test]
fn compare_order_and_threshold() {
    // query, preferred tag, server order, acceptable documents, ranked order
    let cases: &[(&str, &str, &[&str], &[&str], &[&str])] = &[
        (
            "How do you monitor latency?",
            "fern",
            &["orbit", "fern"],
            &["fern", "orbit"],
            &["fern", "orbit"],
        ),
        (
            "How do you monitor latency?",
            "orbit",
            &["orbit", "fern"],
            &["fern", "orbit"],
            &["orbit", "fern"],
        ),
        (
            "How do you track slow requests?",
            "fern",
            &["orbit"],
            &["orbit"],
            &[],
        ),
        (
            "How do you absorb bursts of incoming work?",
            "",
            &["queue"],
            &["queue"],
            &[],
        ),
        (
            "How much does a queue cost per million messages?",
            "queue",
            &["queue"],
            &[],
            &[],
        ),
        (
            "Which latency target is guaranteed in the contract?",
            "orbit",
            &["orbit"],
            &[],
            &[],
        ),
        (
            "How do you monitor latency during outages?",
            "",
            &["fern"],
            &["fern"],
            &["fern"],
        ),
        // Short near-negative still fools the lexical baseline.
        (
            "What is queue pricing?",
            "queue",
            &["queue"],
            &[],
            &["queue"],
        ),
        (
            "How do you monitor latency?",
            "queue",
            &["queue", "fern"],
            &["fern"],
            &["fern"],
        ),
        ("How do you rotate keys?", "", &[], &[], &[]),
    ];
    // top-1, top-3, false suggestions on negatives, potential GPT
    let mut scores = [[0; 4]; 2];
    let cards = library();
    for &(query, tag, docs, correct, ranked) in cases {
        let result = response(docs);
        let (server, stale) = candidates(&cards, &result);
        assert!(!stale);
        let server: Vec<_> = server.into_iter().take(3).cloned().collect();
        let production = resolve(query, tag, &cards, result).unwrap();
        assert_eq!(keys(&production), ranked, "{query}");
        assert_eq!(keys(&server), docs);
        for (score, hits) in scores.iter_mut().zip([keys(&production), keys(&server)]) {
            score[0] += hits.first().is_some_and(|k| correct.contains(k)) as usize;
            score[1] += hits.iter().any(|k| correct.contains(k)) as usize;
            score[2] += (correct.is_empty() && !hits.is_empty()) as usize;
            score[3] += hits.is_empty() as usize;
        }
    }
    assert_eq!(scores, [[4, 4, 1, 5], [5, 6, 3, 1]]);
}

#[test]
fn compare_legacy_fallback_on_incomplete_results() {
    let cards = library();
    let mut potential = [0, 0];
    for docs in [
        &["missing"][..],
        &["project"],
        &["pending"],
        &["missing", "queue"],
        &["project", "pending", "missing"],
        &["missing", "orbit", "orbit"],
        &["project", "pending", "orbit"],
        &[],
    ] {
        let query = "How do you monitor latency?";
        let result = response(docs);
        // Original join silently discarded unknown keys and ranked the remainder.
        let legacy = rank(query, "", candidates(&cards, &result).0.into_iter());
        let current = resolve(query, "", &cards, result);
        potential[0] += legacy.is_empty() as usize;
        potential[1] += current.as_ref().is_ok_and(Vec::is_empty) as usize;
        if docs.contains(&"orbit") {
            assert_eq!(current.unwrap(), cards[..1]);
        } else if docs.is_empty() {
            assert_eq!(current, Ok(vec![]));
        } else {
            assert_eq!(current, Err(Error::Unresolved));
        }
    }
    assert_eq!(potential, [6, 1]);
}

#[test]
fn rejects_oversized_response_even_if_fourth_hit_is_valid() {
    let hits = response(&["project", "pending", "missing", "orbit"]);
    assert_eq!(
        resolve("How do you monitor latency?", "", &library(), hits),
        Err(Error::Invalid)
    );
}
