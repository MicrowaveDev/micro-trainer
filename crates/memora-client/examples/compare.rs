use mt_memora_client::{local_search, Card, Client, Error};
use serde::Deserialize;
use std::{env, fs, io, time::Instant};

#[derive(Deserialize)]
struct Access {
    password: String,
    search: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    turn_id: String,
    channel: String,
    text: String,
    tag: String,
    queries: usize,
    keys: Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let origin = env::args().nth(1).unwrap();
    let dir = env::args().nth(2).unwrap();
    let access: Access = serde_json::from_reader(io::stdin())?;
    if origin.starts_with("http://127.0.0.1:") {
        assert!(matches!(
            Client::login(&origin, &access.password, ""),
            Err(Error::Origin)
        ));
        let http = reqwest::blocking::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        let r = http
            .post(format!("{origin}/login"))
            .header("Origin", &origin)
            .form(&[("password", &access.password)])
            .send()?;
        assert_eq!(r.status(), 303);
        assert!(r.headers()["set-cookie"].to_str()?.contains("Secure"));
        assert_eq!(
            http.get(format!("{origin}/api/library")).send()?.status(),
            401
        );
        println!("HTTP loopback login 303, Secure cookie withheld, library 401");
        return Ok(());
    }
    let started = Instant::now();
    let reader = Client::login_with_ca(
        &origin,
        &access.password,
        &access.search,
        &fs::read("ca.pem")?,
    )?;
    let cards = reader.library()?;
    println!(
        "HTTPS login and {} cards in {:?}",
        cards.len(),
        started.elapsed()
    );
    let mut expected: Vec<Card> = serde_json::from_slice(&fs::read(format!("{dir}/cards.json"))?)?;
    let prepared = env::var("MT_SEARCH_REPLAY").as_deref() == Ok("prepared");
    assert_eq!(reader.supports_preferred_tags(), prepared);
    if !prepared {
        for card in &mut expected {
            card.senior = None;
            card.example = None;
        }
    }
    assert_eq!(expected.len(), cards.len());
    assert!(expected.iter().all(|c| cards.contains(c)));
    assert_eq!(
        reader.search("denied", "", &cards, false),
        Err(Error::Disabled)
    );
    for consent in [false, true] {
        reader.search_with_company(&cards[0].question, "company:fern", &cards, true, consent)?;
    }
    let cases: Vec<Case> = serde_json::from_slice(&fs::read(format!("{dir}/cases.json"))?)?;
    println!("Reference text");
    measure(&reader, &cards, &cases)?;
    if std::path::Path::new("replay.json").exists() {
        println!("ASR replay");
        measure(
            &reader,
            &cards,
            &serde_json::from_slice::<Vec<Case>>(&fs::read("replay.json")?)?,
        )?;
    }
    Ok(())
}

fn measure(reader: &Client, cards: &[Card], cases: &[Case]) -> Result<(), Error> {
    for provider in ["Memora", "baseline"] {
        let (mut first, mut top3, mut false_hits, mut total) = (0, 0, 0, 0);
        let mut times = vec![];
        for c in cases {
            total += usize::from(!c.keys.is_empty());
            if c.queries == 0 {
                continue;
            }
            assert_eq!(c.channel, "Call");
            let start = Instant::now();
            let results = if provider == "Memora" {
                reader.search(&c.text, &c.tag, cards, true)?
            } else {
                local_search(&c.text, &c.tag, cards)
            };
            times.push(start.elapsed());
            if c.keys.is_empty() {
                false_hits += usize::from(!results.is_empty());
                continue;
            }

            let position = results.iter().position(|r| c.keys.contains(&r.block_key));
            if position != Some(0) {
                println!(
                    "{provider} {} rank {:?}",
                    c.turn_id,
                    position.map(|i| i + 1)
                );
            }
            first += usize::from(position == Some(0));
            top3 += usize::from(position.is_some());
        }
        if times.is_empty() {
            println!("{provider} no queries, 0/{total}");
            continue;
        }
        times.sort();
        println!("{provider} first {first}/{total}, top3 {top3}/{total}, false hits {false_hits}, n={}, p50 {:?}, p95 {:?}",times.len(),times[times.len()/2],times[(times.len()*95).div_ceil(100)-1]);
    }
    Ok(())
}
