//! Optional, explicit smoke check against an isolated, local-only Ollama.
//! Only emits responses to the fixed synthetic inputs below.
use std::time::Instant;

fn main() -> Result<(), String> {
    let model = std::env::args()
        .nth(1)
        .ok_or("Pass a locally installed model tag")?;
    for (target, text) in [
        ("en", "Что такое кэш?"),
        ("ru", "A cache stores reusable results close to readers."),
        ("en", "А как вы измеряете latency?"),
        (
            "ru",
            "Retry transient failures with bounded exponential backoff and jitter.",
        ),
    ] {
        let start = Instant::now();
        let result = mt_translation::translate(&model, text, target)?;
        println!("{target} {:?} {result:?}", start.elapsed());
    }
    Ok(())
}
