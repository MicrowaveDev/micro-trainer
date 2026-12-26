//! Blocking Memora reader. Run on a worker thread, never the audio callback.
//! An authenticated reader has one immutable HTTPS origin, with no redirects.
use reqwest::{
    blocking::{Client as Http, RequestBuilder, Response},
    header::{HeaderValue, COOKIE, LOCATION, ORIGIN, SET_COOKIE},
    redirect, retry, Certificate, Url,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io::Read,
    time::{Duration, Instant},
};

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum Error {
    #[error("Use a canonical HTTPS origin without a path")]
    Origin,
    #[error("Memora unavailable")]
    Unavailable,
    #[error("Memora returned HTTP {0}")]
    Status(u16),
    #[error("Invalid Memora response")]
    Invalid,
    #[error("Viewer session expired")]
    Expired,
    #[error("Library changed during loading")]
    Changed,
    #[error("Memora results have no usable match in the loaded library")]
    Unresolved,
    #[error("Question processing is disabled")]
    Disabled,
    #[error("Question must be 1–2000 characters")]
    Query,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub document_key: String,
    pub block_key: String,
    #[serde(alias = "title")]
    pub question: String,
    #[serde(alias = "body")]
    pub answer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub senior: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    #[serde(alias = "keywords")]
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(rename = "type")]
    kind: String,
    #[serde(flatten)]
    card: Card,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    items: Vec<Item>,
    total: usize,
    page: usize,
    page_size: usize,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Hit {
    #[serde(rename = "type")]
    kind: String,
    document_key: String,
    block_key: String,
}
#[derive(Deserialize)]
struct Search {
    snippets: Vec<Hit>,
}

#[derive(Clone)]
pub struct Client {
    http: Http,
    origin: String,
    cookie: HeaderValue,
    created: Instant,
    token: String,
    answered_only: bool,
    preferred_tags: bool,
}

fn request(builder: RequestBuilder, expected: u16) -> Result<Response, Error> {
    let r = builder.send().map_err(|_| Error::Unavailable)?;
    if r.status().as_u16() != expected {
        return Err(Error::Status(r.status().as_u16()));
    }
    Ok(r)
}

fn json<T: serde::de::DeserializeOwned>(builder: RequestBuilder) -> Result<T, Error> {
    let mut bytes = Vec::new();
    const LIMIT: u64 = 4 * 1024 * 1024;
    request(builder, 200)?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Unavailable)?;
    if bytes.len() as u64 > LIMIT {
        return Err(Error::Invalid);
    }
    serde_json::from_slice(&bytes).map_err(|_| Error::Invalid)
}

fn viewer_cookie(raw: &str) -> Result<HeaderValue, Error> {
    let mut parts = raw.split(';').map(str::trim);
    let pair = parts.next().ok_or(Error::Invalid)?;
    let value = pair
        .strip_prefix("__Host-memora-viewer=")
        .ok_or(Error::Invalid)?;
    let attrs: HashSet<_> = parts.map(str::to_ascii_lowercase).collect();
    if value.is_empty()
        || value.contains([',', ' '])
        || attrs.iter().any(|a| {
            a.starts_with("domain=")
                || (a.starts_with("path=") && a != "path=/")
                || (a.starts_with("max-age=") && a != "max-age=28800")
        })
        || ![
            "secure",
            "httponly",
            "path=/",
            "max-age=28800",
            "samesite=strict",
        ]
        .iter()
        .all(|key| attrs.contains(*key))
    {
        return Err(Error::Invalid);
    }
    let mut header = HeaderValue::from_str(pair).map_err(|_| Error::Invalid)?;
    header.set_sensitive(true);
    Ok(header)
}

impl Client {
    pub fn login(origin: &str, password: &str, search_token: &str) -> Result<Self, Error> {
        Self::connect(origin, password, search_token, None)
    }

    /// A private CA is scoped to this reader. TLS hostname verification stays on.
    pub fn login_with_ca(
        origin: &str,
        password: &str,
        search_token: &str,
        ca_pem: &[u8],
    ) -> Result<Self, Error> {
        let cert = Certificate::from_pem(ca_pem).map_err(|_| Error::Invalid)?;
        Self::connect(origin, password, search_token, Some(cert))
    }

    fn connect(
        origin: &str,
        password: &str,
        search_token: &str,
        ca: Option<Certificate>,
    ) -> Result<Self, Error> {
        let url = Url::parse(origin).map_err(|_| Error::Origin)?;
        if url.scheme() != "https" || url.origin().ascii_serialization() != origin {
            return Err(Error::Origin);
        }
        let mut builder = Http::builder()
            .https_only(true)
            .no_proxy()
            .redirect(redirect::Policy::none())
            .retry(retry::never())
            .timeout(Duration::from_secs(5));
        if let Some(cert) = ca {
            builder = builder.add_root_certificate(cert);
        }
        let http = builder.build().map_err(|_| Error::Unavailable)?;
        let created = Instant::now();
        let response = request(
            http.post(format!("{origin}/login"))
                .header(ORIGIN, origin)
                .form(&[("password", password)]),
            303,
        )?;
        let headers = response.headers();
        if headers.get(LOCATION).and_then(|v| v.to_str().ok()) != Some("/") {
            return Err(Error::Origin);
        }
        let raw = headers
            .get(SET_COOKIE)
            .and_then(|v| v.to_str().ok())
            .ok_or(Error::Invalid)?;
        Ok(Self {
            http,
            origin: origin.into(),
            cookie: viewer_cookie(raw)?,
            created,
            token: search_token.into(),
            preferred_tags: headers
                .get("memora-search-features")
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| {
                    v.split(',')
                        .any(|feature| feature.trim() == "preferredTags")
                }),
            answered_only: std::env::var("MT_MEMORA_ANSWERED_ORIGIN").as_deref() == Ok(origin),
        })
    }

    pub fn supports_preferred_tags(&self) -> bool {
        self.preferred_tags
    }

    pub fn library(&self) -> Result<Vec<Card>, Error> {
        load_library(|page| {
            if self.created.elapsed() >= Duration::from_secs(28800) {
                return Err(Error::Expired);
            }
            json(
                self.http
                    .get(format!(
                        "{}/api/library?type=questions_answers&page={page}",
                        self.origin
                    ))
                    .header(COOKIE, self.cookie.clone()),
            )
        })
    }

    pub fn search(
        &self,
        query: &str,
        tag: &str,
        cards: &[Card],
        allow_processing: bool,
    ) -> Result<Vec<Card>, Error> {
        self.search_with_company(query, tag, cards, allow_processing, false)
    }

    pub fn search_with_company(
        &self,
        query: &str,
        tag: &str,
        cards: &[Card],
        allow_processing: bool,
        share_company: bool,
    ) -> Result<Vec<Card>, Error> {
        if !allow_processing || self.token.trim().is_empty() {
            return Err(Error::Disabled);
        }
        let query = query.trim();
        if query.is_empty() || query.encode_utf16().count() > 2000 || query.contains('\0') {
            return Err(Error::Query);
        }
        let body = search_body(
            query,
            tag,
            self.answered_only,
            self.preferred_tags,
            share_company,
        );
        let result: Search = json(
            self.http
                .post(format!("{}/v1/materials/search", self.origin))
                .timeout(Duration::from_millis(1500))
                .bearer_auth(&self.token)
                .json(&body),
        )?;
        resolve(query, tag, cards, result)
    }
}

fn search_body(
    query: &str,
    tag: &str,
    answered_only: bool,
    supported: bool,
    consent: bool,
) -> serde_json::Value {
    let mut body = serde_json::json!({"query":query});
    if answered_only {
        body["type"] = "questions_answers".into();
        body["answeredOnly"] = true.into();
    }
    if supported
        && consent
        && tag
            .strip_prefix("company:")
            .is_some_and(|name| !name.trim().is_empty())
    {
        body["preferredTags"] = serde_json::json!([tag]);
    }
    body
}

fn load_library(mut read: impl FnMut(usize) -> Result<Page, Error>) -> Result<Vec<Card>, Error> {
    for _ in 0..2 {
        let mut cards = Vec::new();
        let mut seen = HashSet::new();
        let mut shape = None;
        for number in 1.. {
            let p = read(number)?;
            if p.page_size == 0 || p.total > 100_000 {
                return Err(Error::Invalid);
            }
            if p.page != number
                || *shape.get_or_insert((p.total, p.page_size)) != (p.total, p.page_size)
                || p.items.len() != p.page_size.min(p.total.saturating_sub(cards.len()))
            {
                break;
            }
            for Item { kind, mut card } in p.items {
                if kind != "questions_answers"
                    || card.question.trim().is_empty()
                    || card.document_key.trim().is_empty()
                    || card.block_key.trim().is_empty()
                {
                    return Err(Error::Invalid);
                }
                if !seen.insert((card.document_key.clone(), card.block_key.clone())) {
                    break;
                }
                // Memora requires a nonempty body even for unanswered questions.
                if card.answer.trim() == card.question.trim()
                    || card.answer.trim().eq_ignore_ascii_case("question-only")
                    || card.tags.iter().any(|t| t == "question-only")
                {
                    card.answer.clear();
                }
                cards.push(card);
            }
            if cards.len() != p.total.min(number.saturating_mul(p.page_size)) {
                break;
            }
            if cards.len() == p.total {
                return Ok(cards);
            }
        }
    }
    Err(Error::Changed)
}

// Simple English lexical baseline for fixtures and for ranking the server's
// candidates. A tag breaks ties only after relevance is established.
fn terms(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| {
            !matches!(
                *s,
                "" | "a"
                    | "an"
                    | "the"
                    | "is"
                    | "do"
                    | "does"
                    | "how"
                    | "what"
                    | "you"
                    | "would"
                    | "to"
                    | "me"
                    | "in"
                    | "on"
                    | "of"
                    | "and"
                    | "through"
                    | "walk"
                    | "for"
                    | "did"
                    | "why"
                    | "can"
                    | "i"
                    | "are"
                    | "with"
                    | "please"
                    | "explain"
                    | "describe"
            )
        })
        .map(|w| w.chars().take(4).collect())
        .collect()
}
fn rank<'a>(query: &str, tag: &str, candidates: impl Iterator<Item = &'a Card>) -> Vec<Card> {
    let words = terms(query);
    let mut scored = Vec::new();
    for card in candidates.filter(|c| !c.answer.trim().is_empty()) {
        let title = terms(&card.question);
        let matches = words.intersection(&title).count();
        let exact = query.trim().eq_ignore_ascii_case(card.question.trim());
        let overlap = 200 * matches / (words.len() + title.len()).max(1);
        if exact || overlap >= 36 {
            scored.push((
                (
                    exact,
                    overlap,
                    card.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)),
                ),
                card,
            ));
        }
    }
    scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    scored
        .into_iter()
        .take(3)
        .map(|(_, card)| card.clone())
        .collect()
}
fn candidates<'a>(cards: &'a [Card], result: &Search) -> (Vec<&'a Card>, bool) {
    let mut keys = HashSet::new();
    let mut stale = false;
    let mut matches = Vec::new();
    for hit in &result.snippets {
        if hit.kind != "questions_answers" || !keys.insert((&hit.document_key, &hit.block_key)) {
            continue;
        }
        match cards
            .iter()
            .find(|c| c.document_key == hit.document_key && c.block_key == hit.block_key)
        {
            Some(card) if !card.answer.trim().is_empty() => matches.push(card),
            Some(_) => (),
            None => stale = true,
        }
    }
    (matches, stale)
}

fn resolve(query: &str, tag: &str, cards: &[Card], result: Search) -> Result<Vec<Card>, Error> {
    if result.snippets.len() > 3 {
        return Err(Error::Invalid);
    }
    if result.snippets.is_empty() {
        return Ok(Vec::new());
    }
    let (matches, stale) = candidates(cards, &result);
    if matches.is_empty() {
        return Err(Error::Unresolved);
    }
    let accepted = rank(query, tag, matches.into_iter());
    // A missing pair might have been the only relevant answer. Never
    // authorize automatic fallback on an incomplete miss.
    if stale && accepted.is_empty() {
        return Err(Error::Unresolved);
    }
    Ok(accepted)
}

#[cfg(test)]
mod replay;

/// Explicit offline baseline. Never called as a fallback by Client.
pub fn local_search(query: &str, tag: &str, cards: &[Card]) -> Vec<Card> {
    rank(query, tag, cards.iter())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(doc: &str, key: &str) -> Item {
        serde_json::from_value(json!({"documentKey":doc,"blockKey":key,"type":"questions_answers","title":"What is a cache?", "body":"full answer","keywords":["fern"]})).unwrap()
    }
    fn page(number: usize, doc: &str, total: usize) -> Page {
        Page {
            items: vec![item(doc, "k")],
            total,
            page: number,
            page_size: 1,
        }
    }

    #[test]
    fn rejects_other_origins_before_network() {
        for value in [
            "http://localhost",
            "http://127.0.0.1:8080",
            "https://user@host",
            "https://host/path",
            "https://host?x",
            "https://host#fragment",
            "ftp://host",
        ] {
            assert!(matches!(Client::login(value, "", ""), Err(Error::Origin)));
        }
    }

    #[test]
    fn only_accepts_host_bound_viewer_cookie() {
        let cookie =
            "__Host-memora-viewer=opaque; Path=/; Max-Age=28800; HttpOnly; Secure; SameSite=Strict";
        let result = viewer_cookie(cookie).unwrap();
        assert_eq!(result, "__Host-memora-viewer=opaque");
        assert!(result.is_sensitive());
        for attr in [
            "Secure",
            "HttpOnly",
            "Path=/",
            "Max-Age=28800",
            "SameSite=Strict",
            "__Host-",
        ] {
            assert_eq!(
                viewer_cookie(&cookie.replace(attr, "")),
                Err(Error::Invalid)
            );
        }
        assert_eq!(
            viewer_cookie(&format!("{cookie}; Domain=test")),
            Err(Error::Invalid)
        );
    }

    #[test]
    fn changed_total_restarts_whole_snapshot_once() {
        let mut pages = vec![];
        let cards = load_library(|n| {
            pages.push(n);
            Ok(match pages.len() {
                1 => page(n, "stale", 2),
                2 => page(n, "changed", 3),
                _ => page(n, &n.to_string(), 2),
            })
        })
        .unwrap();
        assert_eq!(pages, [1, 2, 1, 2]);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].document_key, "1");
        assert_eq!(cards[1].document_key, "2");
    }

    #[test]
    fn duplicate_or_missing_data_never_yields_partial_library() {
        let mut count = 0;
        assert_eq!(
            load_library(|n| {
                count += 1;
                Ok(page(n, "duplicate", 2))
            }),
            Err(Error::Changed)
        );
        assert_eq!(count, 4);
        for failure in [
            Error::Unavailable,
            Error::Status(401),
            Error::Status(403),
            Error::Status(429),
            Error::Expired,
        ] {
            let mut count = 0;
            let mut fail = Some(failure);
            let result = load_library(|n| {
                count += 1;
                if n == 2 {
                    return Err(fail.take().unwrap());
                }
                Ok(page(n, "first", 2))
            });
            assert!(result.is_err());
            assert_eq!(count, 2);
        }
    }

    #[test]
    fn unanswered_cards_stay_in_library_only() {
        let empty = load_library(|n| {
            Ok(Page {
                items: vec![],
                ..page(n, "", 0)
            })
        })
        .unwrap();
        assert!(empty.is_empty());
        let cards = load_library(|n| {
            let mut p = page(n, "doc", 1);
            p.items[0].card.answer = p.items[0].card.question.clone();
            Ok(p)
        })
        .unwrap();
        assert!(cards[0].answer.is_empty());
        assert!(local_search("What is a cache?", "", &cards).is_empty());
    }

    #[test]
    fn joins_both_keys_and_ignores_truncated_text_unknown_blocks_and_projects() {
        let cards = vec![item("doc", "k").card, item("other", "k").card];
        let result=serde_json::from_value(json!({"snippets":[
            {"type":"questions_answers","documentKey":"other","blockKey":"k","truncated":true,"text":"cut"},
            {"type":"project","documentKey":"doc","blockKey":"k"},
            {"type":"questions_answers","documentKey":"missing","blockKey":"k"}
        ]})).unwrap();
        assert_eq!(
            resolve("What is a cache?", "", &cards, result).unwrap(),
            cards[1..]
        );
    }

    #[test]
    fn company_requires_server_support_and_separate_consent() {
        for (supported, consent, tag) in [
            (false, true, "company:fern"),
            (true, false, "company:fern"),
            (true, true, "role:dev"),
            (true, true, ""),
        ] {
            assert_eq!(
                search_body("q", tag, false, supported, consent),
                json!({"query":"q"})
            );
        }
        assert_eq!(
            search_body("q", "company:fern", true, true, true),
            json!({"query":"q","type":"questions_answers","answeredOnly":true,"preferredTags":["company:fern"]})
        );
    }

    #[test]
    fn library_preserves_optional_styles_and_breaks_ties_locally() {
        let cards = load_library(|_| {
            let mut items = Vec::new();
            for i in 0..4 {
                let mut value = json!({
                    "documentKey": "doc", "blockKey": i.to_string(),
                    "type": "questions_answers", "title": "Cache?",
                    "body": "Simple", "keywords": []
                });
                if i % 2 == 1 {
                    value["senior"] = json!("Details");
                }
                if i >= 2 {
                    value["example"] = json!("Suppose");
                }
                if i == 3 {
                    value["keywords"] = json!(["company:fern"]);
                }
                items.push(serde_json::from_value(value).unwrap());
            }
            Ok(Page {
                items,
                total: 4,
                page: 1,
                page_size: 50,
            })
        })
        .unwrap();
        for (i, c) in cards.iter().enumerate() {
            assert_eq!(c.answer, "Simple");
            assert_eq!(c.senior.as_deref(), (i % 2 == 1).then_some("Details"));
            assert_eq!(c.example.as_deref(), (i >= 2).then_some("Suppose"));
        }
        assert_eq!(local_search("Cache?", "company:fern", &cards)[0], cards[3]);
    }

    #[test]
    fn tag_cannot_override_relevance() {
        let mut alternate = item("a", "k").card;
        alternate.question = "What is a cache timeout?".into();
        alternate.tags = vec!["orbit".into()];
        let original = item("b", "k").card;
        let cards = [alternate, original];
        assert_eq!(
            local_search("What is a cache?", "orbit", &cards)[0],
            cards[1]
        );
        assert!(local_search("How does encryption work?", "orbit", &cards).is_empty());
    }
}
