use mt_memora_client::{local_search, Card};
use std::{io, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cards: Vec<Card> = serde_json::from_str(include_str!("../../../contracts/cards.json"))?;
    let queries: Vec<String> = serde_json::from_reader(io::stdin())?;
    for query in queries {
        let start = Instant::now();
        let hits = local_search(&query, "", &cards);
        println!(
            "{}",
            serde_json::to_string(&(start.elapsed().as_nanos(), hits))?
        );
    }
    Ok(())
}
