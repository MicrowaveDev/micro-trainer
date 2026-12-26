//! Build as an example in a disposable copy of micro-memora.
use micro_memora::{E5, Index};
use serde_json::Value;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    let model = E5::load(Path::new(&args[1]), Path::new(&args[2]))?;
    let cards: Vec<Value> = serde_json::from_slice(&std::fs::read(&args[3])?)?;
    let docs: Vec<_> = cards
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let q = c["question"].as_str().expect("question");
            let a = c["answer"].as_str().expect("answer");
            (i.to_string(), format!("{q} {a}"))
        })
        .collect();
    let refs: Vec<_> = docs.iter().map(|(i, t)| (i.as_str(), t.as_str())).collect();
    let mut index = Index::build(model, &refs)?;
    println!("ready");
    for line in std::io::stdin().lines() {
        let query: String = serde_json::from_str(&line?)?;
        let ids: Vec<_> = index
            .search(&query, 5)?
            .into_iter()
            .map(|hit| hit.id.parse::<usize>())
            .collect::<Result<_, _>>()?;
        println!("{}", serde_json::to_string(&ids)?);
    }
    Ok(())
}
