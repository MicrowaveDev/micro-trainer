//! Synthetic proposals only. No transport, model, key or private recordings.
use super::*;

struct Scenario {
    id: &'static str,
    question: &'static str,
    expected: Value,
}

// Expected effects use stable library identities, never model positions.
fn scenarios() -> [Scenario; 3] {
    [
        Scenario {
            id: "retry-policy",
            question: "How should I retry a temporary failure?",
            expected: json!({"status":"Library","card":["guide","b1"]}),
        },
        Scenario {
            id: "cache-and-retry",
            question: "How do I limit stale cache reads and make write retries safe?",
            expected: json!({"status":"Generated","sources":[[["guide","b0"]],[["guide","b1"]]]}),
        },
        Scenario {
            id: "unknown-budget",
            question: "How much did your company spend on servers last year?",
            expected: json!({"status":"No match"}),
        },
    ]
}

fn effect(case: &Scenario, proposal: Value) -> Value {
    replay(case, proposal, ["b2", "b0", "b1"])
}

fn replay(case: &Scenario, proposal: Value, order: [&str; 3]) -> Value {
    let cards = crate::session::fixture().cards;
    let ids = order.map(|key| guide_index(&cards, key));
    check_effect(case, proposal, &cards, ids)
}

fn guide_index(cards: &[Card], key: &str) -> usize {
    cards
        .iter()
        .position(|c| c.document_key == "guide" && c.block_key == key)
        .unwrap()
}

fn check_effect(case: &Scenario, proposal: Value, cards: &[Card], ids: [usize; 3]) -> Value {
    let request = decode(&body(case.question, cards, &ids).unwrap()).unwrap();
    let input: Value = serde_json::from_str(request["input"].as_str().unwrap()).unwrap();
    assert_eq!(input["question"], case.question);
    for (pos, &id) in ids.iter().enumerate() {
        let c = &cards[id];
        assert_eq!(
            input["cards"][pos],
            json!({"id":pos+1,"question":c.question,"answer":c.answer})
        );
    }

    let bytes = serde_json::to_vec(&fake(&proposal.to_string())).unwrap();
    let result = resolve(
        decode(&bytes).and_then(|v| parse(&v, ids.len())),
        cards,
        &ids,
    );
    let mut actual = json!({"status":result["status"]});
    match result["status"].as_str() {
        Some("Library") => {
            let choice = proposal["choice"].as_u64().unwrap() as usize;
            let card = &cards[ids[choice - 1]];
            assert_eq!(result["card"], json!(card));
            actual["card"] = json!([card.document_key, card.block_key]);
        }
        Some("Generated") => {
            assert_eq!(result["claims"], proposal["claims"]);
            let mut rows = Vec::new();
            for claim in result["claims"].as_array().unwrap() {
                let mut keys = Vec::new();
                for pos in claim["sources"].as_array().unwrap() {
                    let source = &result["sources"][pos.to_string()];
                    let index = pos.as_u64().unwrap() as usize - 1;
                    let card = &cards[ids[index]];
                    assert_eq!(
                        source,
                        &json!({"question":card.question,"answer":card.answer})
                    );
                    keys.push((&card.document_key, &card.block_key));
                }
                rows.push(keys);
            }
            actual["sources"] = json!(rows);
        }
        _ => {}
    }
    actual
}

#[test]
fn synthetic_effects() {
    let proposals = [
        json!({"kind":"card","choice":3,"claims":[]}),
        json!({"kind":"draft","choice":0,"claims":[
            {"sentence":"Set an expiry policy.","sources":[2]},
            {"sentence":"Make writes idempotent before retrying.","sources":[3]}
        ]}),
        json!({"kind":"abstain","choice":0,"claims":[]}),
    ];
    for (case, proposal) in scenarios().iter().zip(proposals) {
        assert_eq!(effect(case, proposal), case.expected, "{}", case.id);
    }
}

#[test]
fn valid_abstentions_can_fail_the_scenario() {
    let failed: Vec<_> = scenarios()
        .iter()
        .filter(|case| {
            let actual = effect(case, json!({"result":{"kind":"abstain"}}));
            assert_eq!(actual["status"], "No match");
            actual != case.expected
        })
        .map(|case| case.id)
        .collect();
    assert_eq!(failed, ["retry-policy", "cache-and-retry"]);
}

#[test]
fn reject_wrong_effects_even_when_positions_are_valid() {
    let [single, pair, negative] = scenarios();
    let wrong = json!({"kind":"card","choice":1,"claims":[]});
    assert_ne!(effect(&single, wrong.clone()), single.expected);
    assert_ne!(effect(&negative, wrong), negative.expected);
    for sources in [json!([2]), json!([1])] {
        let draft = json!({"kind":"draft","choice":0,"claims":[
            {"sentence":"Set an expiry policy.","sources":[2]},
            {"sentence":"Make writes idempotent before retrying.","sources":sources}
        ]});
        let actual = effect(&pair, draft);
        assert_eq!(actual["status"], "Generated");
        assert_ne!(actual, pair.expected);
    }
}

#[test]
fn reordered_sources_keep_the_same_effect() {
    let [single, pair, _] = scenarios();
    let order = ["b1", "b0", "b2"];
    let select = json!({"kind":"card","choice":1,"claims":[]});
    assert_eq!(replay(&single, select, order), single.expected);
    let mut draft = json!({"kind":"draft","choice":0,"claims":[
        {"sentence":"Set an expiry policy.","sources":[2]},
        {"sentence":"Make writes idempotent before retrying.","sources":[1]}
    ]});
    assert_eq!(replay(&pair, draft.clone(), order), pair.expected);
    draft["claims"][1]["sources"] = json!([4]);
    assert_eq!(replay(&pair, draft, order)["status"], "Invalid response");
}

#[test]
fn identical_text_and_block_keys_still_distinguish_documents() {
    let [single, pair, _] = scenarios();
    let mut cards = crate::session::fixture().cards.to_vec();
    let cache = guide_index(&cards, "b0");
    let retry = guide_index(&cards, "b1");
    let copy = cards.len();
    cards.push(Card {
        document_key: "copy".into(),
        ..cards[retry].clone()
    });
    let order = [copy, cache, retry];

    for choice in [3, 1] {
        let select = json!({"kind":"card","choice":choice,"claims":[]});
        let draft = json!({"kind":"draft","choice":0,"claims":[
            {"sentence":"Set an expiry policy.","sources":[2]},
            {"sentence":"Make writes idempotent before retrying.","sources":[choice]}
        ]});
        let selected = check_effect(&single, select, &cards, order);
        let cited = check_effect(&pair, draft, &cards, order);
        if choice == 3 {
            assert_eq!(selected, single.expected);
            assert_eq!(cited, pair.expected);
        } else {
            assert_eq!(selected["card"], json!(["copy", "b1"]));
            assert_eq!(cited["sources"][1], json!([["copy", "b1"]]));
            assert_ne!(selected, single.expected);
            assert_ne!(cited, pair.expected);
        }
    }
}
