use mt_gpt_fallback::Formulations;
use mt_memora_client::Card;

#[derive(Debug, PartialEq)]
pub enum Reply {
    Library(Vec<Card>),
    Generated(Formulations),
}

pub fn direct(
    key: Option<&str>,
    current: impl Fn() -> bool,
    generate: impl FnOnce(&str) -> Result<Option<Formulations>, String>,
) -> Result<Reply, String> {
    let key = key
        .filter(|s| !s.trim().is_empty())
        .ok_or("OpenAI API key required")?;
    if !current() {
        return Err("Request expired".into());
    }
    let answer = generate(key)?;
    if !current() {
        return Err("Request expired".into());
    }
    answer
        .map(Reply::Generated)
        .ok_or_else(|| "No general GPT answer".into())
}

// Keep an empty library result, a failed lookup and a generated answer distinct.
// The callback is injected so tests cannot contact a paid service.
pub fn resolve(
    lookup: Result<Vec<Card>, String>,
    key: Option<&str>,
    current: impl Fn() -> bool,
    waiting: impl FnOnce(),
    generate: impl FnOnce(&str) -> Result<Option<Formulations>, String>,
) -> Result<Reply, String> {
    let cards = lookup?;
    let Some(key) = key.filter(|k| !k.trim().is_empty() && cards.is_empty()) else {
        return Ok(Reply::Library(cards));
    };
    if !current() {
        return Err("Request expired".into());
    }
    waiting();
    if !current() {
        return Err("Request expired".into());
    }
    let result = generate(key)?;
    if !current() {
        return Err("Request expired".into());
    }
    Ok(match result {
        Some(answer) => Reply::Generated(answer),
        None => Reply::Library(cards),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn errors_hits_disabled_and_expired_never_generate() {
        for (result, key, active) in [
            (Err("Search offline".into()), Some("test"), true),
            (Ok(vec![]), None, true),
            (Ok(vec![]), Some("test"), false),
            (
                Ok(crate::session::fixture().cards.as_ref().clone()),
                Some("test"),
                true,
            ),
        ] {
            assert!(!matches!(
                resolve(result, key, || active, || panic!(), |_| panic!()),
                Ok(Reply::Generated(_))
            ));
        }
    }
    #[test]
    fn direct_is_single_shot_and_discards_late_results() {
        let live = Cell::new(true);
        assert!(direct(None, || true, |_| panic!()).is_err());
        assert_eq!(
            direct(Some("test"), || true, |_| Err("GPT timed out".into())),
            Err("GPT timed out".into())
        );
        assert_eq!(
            direct(Some("test"), || true, |_| Ok(Some(sample()))),
            Ok(Reply::Generated(sample()))
        );
        assert!(direct(
            Some("test"),
            || live.get(),
            |_| {
                live.set(false);
                Ok(Some(sample()))
            }
        )
        .is_err());
        assert!(direct(Some("test"), || false, |_| panic!()).is_err());
    }
    fn sample() -> Formulations {
        Formulations {
            simple: "A cache reuses results.".into(),
            senior: "Caching reduces latency but risks stale reads.".into(),
            example: "Suppose a catalog caches prices for one minute.".into(),
        }
    }
    #[test]
    fn delayed_response_abstention_and_styles() {
        let live = Cell::new(true);
        let pending = Cell::new(false);
        let outcome = resolve(
            Ok(vec![]),
            Some("test"),
            || live.get(),
            || pending.set(true),
            |_| {
                assert!(pending.get());
                live.set(false);
                Ok(Some(sample()))
            },
        );
        assert!(outcome.is_err());
        assert_eq!(
            resolve(Ok(vec![]), Some("test"), || true, || {}, |_| Ok(None)),
            Ok(Reply::Library(vec![]))
        );
        assert_eq!(
            resolve(
                Ok(vec![]),
                Some("test"),
                || true,
                || {},
                |_| Ok(Some(sample()))
            ),
            Ok(Reply::Generated(sample()))
        );
    }
}
