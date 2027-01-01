//! D4. Ranking owns its own thread. The session owns visibility and confirmation.
use crate::{e5::Index, session::Command};
use mt_audio::StopSignal;
use mt_memora_client::Card;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};

fn signals(text: &str) -> (bool, bool) {
    static REQUEST: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
        r"^(?:(?:can|could|will|would) you |(?:i'd|i would) like you to )?(?:please )?(?:tell|give|show|describe|explain|discuss|outline|share|list|compare|summarize|elaborate|(?:walk|talk) (?:me |us )?through)\b").unwrap()
    });
    static CONTINUATION: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^(and|or|but|so|it|that|this|they|those|these)\b").unwrap()
    });
    let text = text.to_lowercase().replace('’', "'");
    let words: Vec<_> = text
        .split(|c: char| !c.is_ascii_lowercase() && c != '\'')
        .filter(|w| !w.is_empty())
        .skip_while(|w| {
            matches!(
                *w,
                "please" | "well" | "okay" | "ok" | "now" | "um" | "uh" | "yeah"
            )
        })
        .collect();
    // Retain apostrophes for "I'd", but treat them as word boundaries in "it's".
    let stem = words.join(" ");
    (REQUEST.is_match(&stem), CONTINUATION.is_match(&stem))
}

pub fn request(row: &Value) -> bool {
    signals(row["text"].as_str().unwrap_or_default()).0
}

fn terms(text: &str) -> HashSet<String> {
    const STOP:&str="the and you for with from that this what how where why when who which would could can does did are was were have has had about your their our they them there here any some tell give describe explain please like more then than into just well yes yeah okay also one example know think say let want would should";
    text.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 3 && !STOP.split_whitespace().any(|s| s == *w))
        .map(str::to_owned)
        .collect()
}
fn leader(cards: &[Card], hits: &[(usize, f64)], text: &str) -> Option<usize> {
    let &(id, score) = hits.first()?;
    let top = &cards[id];
    if score < 0.78 || top.answer.trim().is_empty() {
        return None;
    }
    let (_, other) = hits.iter().take(5).skip(1).find(|(i, _)| {
        let c = &cards[*i];
        c.document_key != top.document_key || c.answer != top.answer
    })?;
    let words = terms(text);
    let mut support = terms(&top.question);
    let question = !support.is_disjoint(&words);
    support.extend(terms(&top.answer));
    let count = support.intersection(&words).count();
    let gap = if question && count >= 2 { 0.004 } else { 0.010 };
    (count > 0 && score - other >= gap).then_some(id)
}

struct Request {
    serial: u64,
    at: Instant,
    row: Value,
    query: bool,
    prefix: bool,
    segment: u64,
}
#[derive(Default)]
struct Policy {
    previous: Option<(u64, u64, u64, usize)>,
}
impl Policy {
    fn choose(&mut self, req: &Request, cards: &[Card], hits: &[(usize, f64)]) -> Option<usize> {
        let best = || leader(cards, hits, req.row["text"].as_str()?);
        if !req.prefix {
            return if req.query { best() } else { None };
        }
        // P: a neutral prefix can establish stability, but only a query can publish.
        let old = self.previous.take();
        let id = best()?;
        let rev = req.row["revision"].as_u64()?;
        let end = req.row["endMs"].as_u64()?;
        self.previous = Some((req.segment, rev, end, id));
        old.filter(|&(s, r, e, i)| {
            req.query && s == req.segment && r + 1 == rev && e < end && i == id
        })
        .map(|_| id)
    }
}

pub struct Decision(Request, Result<Option<usize>, ()>);
#[cfg(test)]
impl Decision {
    pub fn failed(mut self) -> Self {
        self.1 = Err(());
        self
    }
}

enum Pending {
    Prefix,
    Final(Option<Value>),
}

pub struct Live {
    // Local-only ranking publishes hits to Live. Keep other final requests
    // private to the session until Stop, and only with review enabled.
    pub review: Option<Vec<Value>>,
    pub prefixes: Arc<AtomicBool>,
    // At most the newest unsent final waits for capacity. Prefix snapshots
    // are disposable. A disconnected worker is a route change instead.
    waiting: Option<Request>,
    pending: Option<Pending>,
    // The ranker is FIFO. Only its completions advance this clock, including
    // results superseded before delivery. New audio never extends the deadline.
    last_sent: u64,
    outstanding_since: Option<Instant>,
    send: Option<mpsc::SyncSender<Request>>,
    workers: Vec<thread::JoinHandle<()>>,
    serial: u64,
    latest_call: Option<u64>,
    closed: Option<u64>,
    boundary: Option<u64>,
    active: Option<u64>,
    awaiting: Option<String>,
    held: Option<u64>,
}

impl Drop for Live {
    fn drop(&mut self) {
        // Drop only after archive finalization or cancelled setup. No native
        // sessions may still be destroying themselves at process teardown.
        self.prefixes.store(false, Ordering::Release);
        self.send.take();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

impl Live {
    #[cfg(test)]
    pub fn controlled() -> (Self, impl Fn(Option<usize>) -> Decision) {
        let (send, recv) = mpsc::sync_channel(1);
        (Self::new(send), move |id| {
            Decision(recv.try_recv().unwrap(), Ok(id))
        })
    }
    pub fn track(&mut self, worker: thread::JoinHandle<()>) {
        self.workers.push(worker)
    }
    pub fn prepare(
        root: PathBuf,
        runtime: crate::e5::Runtime,
        cards: Arc<Vec<Card>>,
        tag: String,
        stop: StopSignal,
        tx: mpsc::Sender<Command>,
    ) -> Result<Option<Self>, String> {
        if stop.requested() {
            return Ok(None);
        }
        let (send, recv) = mpsc::sync_channel::<Request>(1);
        let (ready, wait) = mpsc::channel();
        let cancel = stop.clone();
        let mut live = Self::new(send);
        live.workers.push(thread::spawn(move || {
            if cancel.requested() {
                return;
            }
            let Ok(mut index) = Index::load(&root, &cancel, &runtime) else {
                return;
            };
            for (i, c) in cards.iter().enumerate() {
                if cancel.requested() {
                    return;
                }
                if crate::session::usable(c, &tag) && index.add(i, c).is_err() {
                    return;
                }
            }
            if ready.send(()).is_err() {
                return;
            }
            let mut policy = Policy::default();
            for req in recv {
                if cancel.requested() {
                    break;
                }
                let choice = index
                    .search(req.row["text"].as_str().unwrap_or_default())
                    .map(|hits| policy.choose(&req, &cards, &hits))
                    .map_err(|_| ());
                if tx.send(Command::Ranked(Decision(req, choice))).is_err() {
                    break;
                }
            }
        }));
        while !stop.requested() {
            match wait.recv_timeout(Duration::from_millis(40)) {
                Ok(()) => return Ok(Some(live)),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    if stop.requested() {
                        return Ok(None);
                    }
                    return Err(
                        "Showing answers after speech. Check the offline pack before restarting."
                            .into(),
                    );
                }
                _ => {}
            }
        }
        Ok(None)
    }
    fn new(send: mpsc::SyncSender<Request>) -> Self {
        Self {
            review: None,
            prefixes: Arc::new(AtomicBool::new(true)),
            waiting: None,
            pending: None,
            last_sent: 0,
            outstanding_since: None,
            send: Some(send),
            workers: vec![],
            serial: 0,
            latest_call: None,
            closed: None,
            boundary: None,
            active: None,
            awaiting: None,
            held: None,
        }
    }
    fn clear(&mut self, state: &mut Value) {
        self.active = None;
        self.held = None;
        self.awaiting = None;
        state["liveId"] = Value::Null;
    }

    pub fn semantic(&self) -> bool {
        self.send.is_some()
    }

    pub fn lose_prefix(&mut self, state: &mut Value) {
        if !self.semantic() {
            return;
        }
        self.prefixes.store(false, Ordering::Release);
        state["earlyWarning"] = Value::Null;
        if matches!(self.pending, Some(Pending::Prefix)) {
            self.serial += 1;
            self.pending = None;
            self.waiting = None;
        }
        if state["turns"]
            .as_array()
            .and_then(|rows| rows.last())
            .is_some_and(|row| row["prefix"] == true)
        {
            // Keep the hold watermark. An acknowledged segment stays closed.
            self.awaiting = None;
            state["liveId"] = Value::Null;
        }
        state["timingNotice"] = json!("Showing answers after speech. Live previews stopped.");
    }

    fn retire(&mut self, state: &mut Value) -> Option<Value> {
        self.prefixes.store(false, Ordering::Release);
        self.send.take();
        self.waiting = None;
        self.awaiting = None;
        self.serial += 1;
        state.as_object_mut().unwrap().remove("liveId");
        state["earlyWarning"] = Value::Null;
        state["timingNotice"] = json!(
            "Showing answers after speech. Offline pack unavailable. Using local text search."
        );
        self.outstanding_since = None;
        match self.pending.take() {
            Some(Pending::Final(row)) => row,
            _ => None,
        }
    }

    fn expired(&self) -> bool {
        self.outstanding_since
            .is_some_and(|at| at.elapsed() >= Duration::from_secs(2))
    }

    pub fn needs_poll(&self) -> bool {
        self.waiting.is_some() || self.expired()
    }

    pub fn poll(&mut self, state: &mut Value) -> Option<Value> {
        if self.expired() {
            return self.retire(state);
        }
        if let Some(req) = self.waiting.take() {
            return self.offer(req, state);
        }
        None
    }

    fn offer(&mut self, req: Request, state: &mut Value) -> Option<Value> {
        let serial = req.serial;
        match self.send.as_ref()?.try_send(req) {
            Ok(()) => {
                self.last_sent = serial;
                self.outstanding_since.get_or_insert_with(Instant::now);
            }
            Err(mpsc::TrySendError::Full(req)) => {
                if req.prefix {
                    self.pending = None;
                    state["earlyWarning"] = json!("Search busy. Skipped one preview.");
                } else {
                    self.waiting = Some(req);
                    state["earlyWarning"] = json!("Search busy. Waiting for capacity.");
                }
            }
            Err(mpsc::TrySendError::Disconnected(_)) => return self.retire(state),
        }
        None
    }

    pub fn accepts_final(&self, row: &Value) -> bool {
        let segment = row["segmentMs"]
            .as_u64()
            .or_else(|| row["startMs"].as_u64())
            .unwrap_or_default();
        row["manual"] == true
            || !(self.latest_call.is_some_and(|s| segment < s)
                || self.closed.is_some_and(|s| segment <= s))
    }

    fn supersede_review(&mut self) {
        if let Some(row) = self.review.as_mut().and_then(|rows| rows.last_mut()) {
            if row["result"] == "Searching…" {
                row["result"] = json!("Superseded");
            }
        }
    }

    pub fn skip_stale(
        &mut self,
        row: &Value,
        segment: u64,
        prefix: bool,
        state: &mut Value,
    ) -> bool {
        if !self.accepts_final(row) || (prefix && self.latest_call == Some(segment)) {
            return false;
        }
        self.latest_call = Some(segment);
        if !prefix {
            self.closed = Some(segment);
        }
        self.supersede_review();
        self.serial += 1;
        self.pending = None;
        self.waiting = None;
        self.clear(state);
        state["earlyWarning"] = Value::Null;
        true
    }

    pub fn submit(
        &mut self,
        row: Value,
        query: bool,
        prefix: bool,
        state: &mut Value,
    ) -> Option<Value> {
        if !self.semantic() || (prefix && !self.prefixes.load(Ordering::Acquire)) {
            return None;
        }
        let segment = row["segmentMs"]
            .as_u64()
            .unwrap_or_else(|| row["startMs"].as_u64().unwrap());
        if row["manual"] != true {
            // Final decoding can trail the next prefix. An older segment must
            // not invalidate that prefix's ranking or pending acknowledgement.
            if !self.accepts_final(&row) {
                return None;
            }
            self.latest_call = Some(segment);
            if !prefix {
                self.closed = Some(segment);
            }
            if self.active.is_some_and(|s| segment > s) {
                self.clear(state);
            }
        }
        self.supersede_review();
        self.serial += 1;
        self.waiting = None;
        self.pending = None;
        self.awaiting = None;
        let (request, continuation) = signals(row["text"].as_str().unwrap_or_default());
        let query = query || request;
        if query && !continuation && self.boundary != Some(segment) {
            self.boundary = Some(segment);
            if self.active != Some(segment) {
                self.clear(state);
            }
        }
        // Final corrections supersede earlier misses even when a held
        // preview answers the question or the new text is no longer a request.
        if !prefix {
            if let Some(rows) = &mut self.review {
                rows.retain(|old| old["turnId"] != row["turnId"]);
                if !query
                    && state["turns"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|old| old["turnId"] == row["turnId"] && old["luna"].is_object())
                {
                    let mut skipped = row.clone();
                    skipped["result"] = json!("Skipped");
                    rows.push(skipped);
                }
            }
        }
        // An acknowledged preview remains Local for this segment. Keep its
        // immutable history entry and bind the final text to its real turn.
        if !prefix && row["luna"].is_object() {
            let mut final_row = row.clone();
            final_row["semantic"] = json!(true);
            final_row["cards"] = json!([]);
            final_row["result"] = json!("Searching…");
            if self.active == Some(segment) && row["manual"] != true {
                // Prefix failure clears liveId but leaves the acknowledgement
                // watermark. Recover only the last preview of this segment.
                if let Some(old) = state["turns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .rev()
                    .find(|t| t["segmentMs"] == segment && t["prefix"] == true)
                {
                    final_row["previewId"] = old["turnId"].clone();
                    if self.held == Some(segment) {
                        final_row["cards"] = old["cards"].clone();
                        final_row["result"] = json!("Library");
                    }
                }
            }
            if final_row["result"] == "Searching…" {
                self.held = None;
            }
            state["liveId"] = row["turnId"].clone();
            self.active = Some(segment);
            let list = state["turns"].as_array_mut().unwrap();
            if let Some(old) = list.iter_mut().find(|v| v["turnId"] == row["turnId"]) {
                *old = final_row
            } else {
                list.push(final_row)
            }
        }
        if self.held == Some(segment) {
            return None;
        }
        if !prefix && query && !row["luna"].is_object() {
            if let Some(rows) = &mut self.review {
                let mut pending = row.clone();
                pending["result"] = json!("Searching…");
                rows.push(pending);
            }
        }
        let req = Request {
            serial: self.serial,
            at: Instant::now(),
            row,
            query,
            prefix,
            segment,
        };
        self.pending = Some(if prefix {
            Pending::Prefix
        } else {
            Pending::Final(query.then(|| req.row.clone()))
        });
        self.offer(req, state)
    }
    pub fn apply(
        &mut self,
        decision: Decision,
        cards: &[Card],
        state: &mut Value,
    ) -> Option<Value> {
        let Decision(req, choice) = decision;
        if !self.semantic() {
            return None;
        }
        self.outstanding_since = (req.serial < self.last_sent).then(Instant::now);
        state["earlyWarning"] = Value::Null;
        if self.pending.is_none() || req.serial != self.serial || self.held == Some(req.segment) {
            return None;
        }
        if req.at.elapsed() >= Duration::from_secs(2) || choice.is_err() {
            return self.retire(state);
        }
        self.pending = None;
        if req.row["luna"].is_object() {
            if let Some(row) =
                state["turns"].as_array_mut().unwrap().iter_mut().find(|r| {
                    r["turnId"] == req.row["turnId"] && r["revision"] == req.row["revision"]
                })
            {
                if let Ok(Some(i)) = choice {
                    row["result"] = json!("Library");
                    row["cards"] = json!([cards[i]]);
                    self.awaiting = row["turnId"].as_str().map(str::to_owned);
                } else {
                    row["result"] = json!("No match")
                }
            }
            return None;
        }
        if !req.prefix && req.query {
            if let Some(rows) = &mut self.review {
                if choice == Ok(None) {
                    if let Some(row) = rows.last_mut() {
                        row["result"] = json!("No match");
                    }
                } else {
                    rows.pop();
                }
            }
        }
        let i = choice.ok().flatten()?;
        // Every publication is immutable, including corrections to the same turn.
        let id = format!("early-{}", req.serial);
        let mut row = req.row;
        row["turnId"] = json!(id);
        row["result"] = json!("Library");
        row["cards"] = json!([cards[i]]);
        row["prefix"] = json!(req.prefix);
        state["turns"].as_array_mut().unwrap().push(row);
        state["liveId"] = json!(id);
        self.active = Some(req.segment);
        self.awaiting = Some(id);
        None
    }
    #[cfg(test)]
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    pub fn painted(
        &mut self,
        display: crate::display::Display,
        data: &Value,
        state: &mut Value,
        archive: Option<&mut mt_archive::Archive>,
        live: bool,
        ms: u64,
    ) {
        if data["visible"] != true || data["firstLine"] != true {
            return;
        }
        if data["following"] == true && state["liveId"] != data["turnId"] {
            return;
        }
        if live && data["assisted"] != true {
            self.paint(data, state);
        }
        display.shown(state, archive, false, false, ms);
    }
    fn paint(&mut self, data: &Value, state: &Value) {
        let Some(id) = self.awaiting.as_ref() else {
            return;
        };
        if data["turnId"] != *id || state["liveId"] != *id {
            return;
        }
        let row = state["turns"].as_array().unwrap().last().unwrap();
        let card = &row["cards"][0];
        if data["field"] == "answer"
            && data["translated"] == false
            && data.get("rewrite").is_none()
            && data["following"] == true
            && data["visible"] == true
            && data["firstLine"] == true
            && data["revision"] == row["revision"]
            && data["documentKey"] == card["documentKey"]
            && data["blockKey"] == card["blockKey"]
            && data["index"] == 0
        {
            self.awaiting = None;
            self.held = self.active;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::fixture;
    fn row(segment: u64, rev: u64) -> Value {
        json!({"segmentMs":segment,"revision":rev,"endMs":segment+rev*100,"text":"Could you please describe cache stores?"})
    }
    #[test]
    fn review_final_corrections_replace_misses_even_without_a_new_publication() {
        let cards = fixture().cards;
        for outcome in ["hit", "held", "miss", "neutral", "failure"] {
            let (mut live, rank) = Live::controlled();
            live.review = Some(vec![]);
            let mut state = json!({"turns":[]});
            let mut first = row(10, 1);
            first["turnId"] = json!("same");
            live.submit(first, true, false, &mut state);
            live.apply(rank(None), &cards, &mut state);
            let mut next = row(20, 2);
            next["turnId"] = json!("same");
            if outcome == "held" {
                live.submit(row(20, 1), true, true, &mut state);
                live.apply(rank(Some(0)), &cards, &mut state);
                live.paint(
                    &json!({"turnId":"early-2","revision":1,"index":0,"documentKey":"guide",
                    "blockKey":"b0","visible":true,"firstLine":true,"field":"answer",
                    "translated":false,"following":true}),
                    &state,
                );
                assert!(live.is_held());
            }
            if outcome == "neutral" {
                next["text"] = json!("Sounds good.");
            }
            live.submit(next.clone(), outcome != "neutral", false, &mut state);
            if outcome == "failure" {
                let Decision(req, _) = rank(None);
                assert_eq!(
                    live.apply(Decision(req, Err(())), &cards, &mut state),
                    Some(next)
                );
            } else if outcome != "held" {
                live.apply(rank((outcome == "hit").then_some(0)), &cards, &mut state);
            }
            let rows = live.review.as_ref().unwrap();
            if matches!(outcome, "miss" | "failure") {
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0]["revision"], 2);
                assert_eq!(
                    rows[0]["result"],
                    if outcome == "miss" {
                        "No match"
                    } else {
                        "Searching…"
                    }
                );
            } else {
                assert!(rows.is_empty(), "{outcome}");
            }
        }
    }

    #[test]
    fn continuous_submissions_cannot_extend_a_stalled_ranker_deadline() {
        for final_last in [false, true] {
            let (mut live, _no_drain) = Live::controlled();
            let mut s = json!({"turns":[],"liveId":null});
            live.submit(row(10, 1), true, true, &mut s);
            let start = Instant::now() - Duration::from_secs(3);
            live.outstanding_since = Some(start);
            for n in 2..80 {
                live.submit(row(n * 10, 1), true, n % 2 == 0, &mut s);
                assert_eq!(live.outstanding_since, Some(start));
            }
            let newest = row(800, 1);
            live.submit(newest.clone(), true, !final_last, &mut s);
            assert!(live.needs_poll());
            assert_eq!(live.poll(&mut s), final_last.then_some(newest));
            assert!(!live.semantic() && s.get("liveId").is_none());
            assert!(live.poll(&mut s).is_none());
        }
    }

    #[test]
    fn superseded_completion_is_progress_but_cannot_publish() {
        let (mut live, rank) = Live::controlled();
        let mut s = json!({"turns":[],"liveId":null});
        live.submit(row(10, 1), true, true, &mut s);
        let stale = rank(Some(0));
        live.submit(row(20, 1), true, true, &mut s);
        live.submit(row(30, 1), true, false, &mut s);
        assert!(s["earlyWarning"].is_string());
        live.outstanding_since = Some(Instant::now() - Duration::from_secs(3));
        live.apply(stale, &fixture().cards, &mut s);
        assert!(!live.expired() && live.outstanding_since.is_some());
        assert!(s["earlyWarning"].is_null() && s["liveId"].is_null());
        live.apply(rank(None), &fixture().cards, &mut s);
        assert!(live.outstanding_since.is_none());
        live.poll(&mut s);
        live.apply(rank(Some(0)), &fixture().cards, &mut s);
        assert_eq!(s["liveId"], "early-3");
    }

    #[test]
    fn d4_contractions_follow_word_boundaries() {
        for apostrophe in ["'", "’"] {
            for word in ["it", "that", "they"] {
                let suffix = if word == "they" { "re" } else { "s" };
                assert_eq!(
                    signals(&format!("Well, {word}{apostrophe}{suffix} related?")),
                    (false, true)
                );
            }
            assert_eq!(
                signals(&format!("I{apostrophe}d like you to describe it.")),
                (true, false)
            );
        }
        for word in ["items", "otherwise", "something", "theyre"] {
            assert!(!signals(word).1);
        }
    }
    #[test]
    fn d4_refusals_and_requests() {
        assert_eq!(
            signals("Well, I'd like you to walk me through this."),
            (true, false)
        );
        assert_eq!(signals("And what about that?"), (false, true));
        assert!(!signals("Please don't list them").0);
        let mut cards = fixture().cards.as_ref().clone();
        let hits = [(0, 0.9), (1, 0.899), (2, 0.894)];
        let choose = |cards: &[Card], text| leader(cards, &hits, text);
        assert_eq!(choose(&cards, "cache stores"), None);
        cards[1].answer = cards[0].answer.clone();
        assert_eq!(choose(&cards, "cache stores"), Some(0));
        assert_eq!(choose(&cards, "cache"), None);
        assert_eq!(choose(&cards, "solar power"), None);
        assert_eq!(leader(&cards, &hits[..2], "cache stores"), None);
        assert_eq!(leader(&cards, &[(0, 0.77), (2, 0.7)], "cache stores"), None);
        cards[1].document_key = "other".into();
        assert_eq!(choose(&cards, "cache stores"), None);
    }
    fn prefix(segment: u64, rev: u64, query: bool) -> Request {
        Request {
            at: Instant::now(),
            serial: rev,
            segment,
            query,
            prefix: true,
            row: row(segment, rev),
        }
    }

    #[test]
    fn consecutive_growing_prefixes_only() {
        let cards = fixture().cards;
        let mut policy = Policy::default();
        let mut req = prefix(20, 1, true);
        let hits = [(0, 0.9), (1, 0.8)];
        for (r, expected) in [(1, None), (3, None), (4, Some(0)), (4, None)] {
            req.row = row(20, r);
            assert_eq!(policy.choose(&req, &cards, &hits), expected);
        }
        req.row = row(20, 5);
        req.row["endMs"] = json!(420);
        assert_eq!(policy.choose(&req, &cards, &hits), None);
        // A neutral sixth revision now supports the seventh (1 → 0 → 1).
        assert_eq!(policy.choose(&prefix(20, 6, false), &cards, &hits), None);
        assert_eq!(policy.choose(&prefix(20, 7, true), &cards, &hits), Some(0));
    }

    #[test]
    fn only_current_prefix_needs_a_query() {
        let cards = fixture().cards;
        let hits = [(0, 0.9), (1, 0.8)];
        for first in [false, true] {
            for current in [false, true] {
                let mut policy = Policy::default();
                assert_eq!(policy.choose(&prefix(20, 1, first), &cards, &hits), None);
                assert_eq!(
                    policy.choose(&prefix(20, 2, current), &cards, &hits),
                    current.then_some(0),
                    "query {first} → {current}"
                );
            }
        }
    }

    #[test]
    fn weak_leader_changed_index_or_new_segment_breaks_stability() {
        let cards = fixture().cards;
        let mut policy = Policy::default();
        let hits = [(0, 0.9), (1, 0.8)];
        let weak = [(0, 0.77), (1, 0.7)];
        assert_eq!(policy.choose(&prefix(20, 1, true), &cards, &hits), None);
        assert_eq!(policy.choose(&prefix(20, 2, false), &cards, &weak), None);
        assert_eq!(policy.previous, None);
        assert_eq!(policy.choose(&prefix(20, 3, true), &cards, &hits), None);
        assert_eq!(policy.choose(&prefix(500, 4, true), &cards, &hits), None);

        let retries = [(1, 0.9), (0, 0.8)];
        for (rev, expected) in [(5, None), (6, Some(1))] {
            let mut req = prefix(500, rev, true);
            req.row["text"] = json!("How do you handle retries?");
            assert_eq!(policy.choose(&req, &cards, &retries), expected);
        }
    }

    #[test]
    fn finals_require_their_own_query_and_leader_and_leave_prefixes_alone() {
        let cards = fixture().cards;
        let mut policy = Policy::default();
        let hits = [(0, 0.9), (1, 0.8)];
        assert_eq!(policy.choose(&prefix(20, 1, false), &cards, &hits), None);
        let mut final_req = prefix(20, 2, false);
        final_req.prefix = false;
        assert_eq!(policy.choose(&final_req, &cards, &hits), None);
        final_req.query = true;
        assert_eq!(policy.choose(&final_req, &cards, &hits[..1]), None);
        final_req.row["text"] = json!("How do you handle retries?");
        assert_eq!(
            policy.choose(&final_req, &cards, &[(1, 0.9), (0, 0.8)]),
            Some(1)
        );
        assert_eq!(policy.choose(&prefix(20, 2, true), &cards, &hits), Some(0));
    }

    #[test]
    fn live_neutral_prefix_then_request_publishes_until_confirmed() {
        let cards = fixture().cards;
        let hits = [(0, 0.9), (1, 0.8)];
        let mut policy = Policy::default();
        let (send, recv) = mpsc::sync_channel(1);
        let mut live = Live::new(send);
        let mut state = json!({"turns":[]});
        let mut neutral = row(10, 1);
        neutral["text"] = json!("Cache stores");
        live.submit(neutral, false, true, &mut state);
        let first = recv.try_recv().unwrap();
        assert!(!first.query);
        let choice = policy.choose(&first, &cards, &hits);
        assert_eq!(choice, None);
        live.apply(Decision(first, Ok(choice)), &cards, &mut state);
        assert_eq!(state["turns"], json!([]));

        live.submit(row(10, 2), false, true, &mut state);
        let second = recv.try_recv().unwrap();
        assert!(second.query);
        let choice = policy.choose(&second, &cards, &hits);
        assert_eq!(choice, Some(0));
        live.apply(Decision(second, Ok(choice)), &cards, &mut state);
        assert_eq!(state["liveId"], "early-2");
        assert_eq!(state["turns"][0]["cards"][0]["blockKey"], "b0");
        assert_eq!(live.held, None);

        live.paint(
            &json!({"turnId":"early-2","revision":2,"index":0,"documentKey":"guide",
            "blockKey":"b0","visible":true,"firstLine":true,"field":"answer",
            "translated":false,"following":true}),
            &state,
        );
        assert_eq!(live.held, Some(10));
        live.submit(row(10, 3), true, true, &mut state);
        assert!(matches!(recv.try_recv(), Err(mpsc::TryRecvError::Empty)));

        live.submit(row(500, 1), false, true, &mut state);
        assert!(state["liveId"].is_null());
        let next = recv.try_recv().unwrap();
        assert_eq!(policy.choose(&next, &cards, &hits), None);
        live.submit(row(500, 2), false, true, &mut state);
        let late = recv.try_recv().unwrap();
        let choice = policy.choose(&late, &cards, &hits);
        assert_eq!(choice, Some(0));
        live.submit(row(500, 3), false, true, &mut state);
        live.apply(Decision(late, Ok(choice)), &cards, &mut state);
        assert!(state["liveId"].is_null());
        assert_eq!(state["turns"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn neutral_call_clears_and_late_work_cannot_displace_the_next_card() {
        let cards = fixture().cards;
        let (send, recv) = mpsc::sync_channel(2);
        let mut live = Live::new(send);
        let mut state = json!({"turns":[]});
        let neutral = |segment| json!({"segmentMs":segment,"revision":1,"text":"Well"});
        live.submit(row(10, 1), true, true, &mut state);
        live.apply(
            Decision(recv.recv().unwrap(), Ok(Some(0))),
            &cards,
            &mut state,
        );
        live.submit(neutral(10), false, true, &mut state);
        let stale = recv.recv().unwrap();
        assert_eq!(state["liveId"], "early-1");
        live.submit(neutral(20), false, true, &mut state);
        assert!(state["liveId"].is_null());
        live.apply(Decision(stale, Ok(Some(0))), &cards, &mut state);
        live.apply(Decision(recv.recv().unwrap(), Ok(None)), &cards, &mut state);
        assert!(state["liveId"].is_null());
        live.submit(row(20, 2), true, true, &mut state);
        live.submit(row(10, 3), true, false, &mut state);
        live.submit(row(10, 4), true, true, &mut state);
        live.apply(
            Decision(recv.recv().unwrap(), Ok(Some(1))),
            &cards,
            &mut state,
        );
        assert_eq!(state["liveId"], "early-4");
        live.submit(row(10, 5), true, false, &mut state);
        assert_eq!(live.awaiting.as_deref(), Some("early-4"));
        live.paint(
            &json!({"turnId":"early-1","revision":1,"index":0,"documentKey":"guide",
            "blockKey":"b0","visible":true,"firstLine":true,"field":"answer",
            "translated":false,"following":true}),
            &state,
        );
        assert_eq!(live.held, None);
        let mut manual = neutral(100);
        manual["manual"] = json!(true);
        live.submit(manual, false, false, &mut state);
        assert_eq!(state["liveId"], "early-4");
        assert!(recv.recv().unwrap().row["manual"] == true);
        live.submit(neutral(30), false, false, &mut state);
        assert!(state["liveId"].is_null());
        assert_eq!(recv.recv().unwrap().segment, 30);
        live.submit(row(30, 2), true, true, &mut state);
        assert!(recv.try_recv().is_err());
        assert_eq!(state["turns"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn publication_is_not_confirmation() {
        let cards = fixture().cards;
        let (send, recv) = mpsc::sync_channel(1);
        let mut live = Live::new(send);
        let mut state = json!({"turns":[]});
        let mut ack = json!({"turnId":"early-1","revision":2,"index":0,"documentKey":"guide","blockKey":"b0","visible":true,"firstLine":true,"field":"answer","translated":false,"following":false});
        live.submit(row(10, 2), false, true, &mut state);
        let first = recv.recv().unwrap();
        assert!(first.query);
        live.apply(Decision(first, Ok(Some(0))), &cards, &mut state);
        live.paint(&ack, &state);
        assert_eq!(live.held, None);
        live.submit(row(10, 3), true, true, &mut state);
        ack["following"] = json!(true);
        live.paint(&ack, &state);
        assert_eq!(live.held, None);
        live.apply(
            Decision(recv.recv().unwrap(), Ok(Some(0))),
            &cards,
            &mut state,
        );
        ack["turnId"] = json!("early-2");
        ack["revision"] = json!(3);
        for (field, bad) in [
            ("index", json!(1)),
            ("visible", json!(false)),
            ("firstLine", json!(false)),
            ("field", json!("example")),
            ("rewrite", json!("x")),
            ("translated", json!(true)),
            ("revision", json!(1)),
            ("blockKey", json!("wrong")),
        ] {
            let mut invalid = ack.clone();
            invalid[field] = bad;
            live.paint(&invalid, &state);
            assert_eq!(live.held, None);
        }
        live.paint(&ack, &state);
        assert_eq!(live.held, Some(10));
        live.submit(row(10, 1), true, false, &mut state);
        live.submit(row(10, 4), true, true, &mut state);
        assert!(recv.try_recv().is_err());
        let mut continuation = row(20, 1);
        continuation["text"] = json!("And what about this?");
        live.submit(continuation, true, true, &mut state);
        let late = recv.recv().unwrap();
        assert!(state["liveId"].is_null());
        live.submit(row(20, 2), true, true, &mut state);
        live.apply(Decision(late, Ok(Some(1))), &cards, &mut state);
        assert!(state["liveId"].is_null());
        let mut timeout = recv.recv().unwrap();
        timeout.at -= Duration::from_secs(2);
        live.apply(Decision(timeout, Ok(Some(1))), &cards, &mut state);
        assert!(state["liveId"].is_null());
        assert_eq!(state["turns"].as_array().unwrap().len(), 2);
        assert!(state.get("liveId").is_none());
        assert!(state["timingNotice"].is_string());
    }
}

/// Probe the same ggml device registry that Whisper uses. A successful
/// backend init does not prove that Whisper will offload any given layer.
pub fn backend() -> mt_transcription::SpeechBackend {
    use mt_transcription::SpeechBackend;
    #[cfg(not(feature = "whisper"))]
    return SpeechBackend::Cpu;

    #[cfg(feature = "whisper")]
    {
        use whisper_rs::whisper_rs_sys as sys;
        // SAFETY: registry devices are borrowed for process lifetime. Use
        // default parameters and release only the temporary owned backend.
        unsafe {
            for i in 0..sys::ggml_backend_dev_count() {
                let dev = sys::ggml_backend_dev_get(i);
                if dev.is_null()
                    || !matches!(
                        sys::ggml_backend_dev_type(dev),
                        sys::ggml_backend_dev_type_GGML_BACKEND_DEVICE_TYPE_GPU
                            | sys::ggml_backend_dev_type_GGML_BACKEND_DEVICE_TYPE_IGPU
                    )
                {
                    continue;
                }
                let backend = sys::ggml_backend_dev_init(dev, std::ptr::null());
                if backend.is_null() {
                    return SpeechBackend::CpuAfterSetup;
                }
                sys::ggml_backend_free(backend);
                return SpeechBackend::Auto;
            }
        }
        SpeechBackend::CpuNoDevice
    }
}
