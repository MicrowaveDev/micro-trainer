use crate::display::Display;
use crate::fallback::{resolve, Reply};
use mt_archive::Archive;
use mt_audio::{tone, Capture, Channel, Frame, StopSignal};
use mt_memora_client::{local_search, Card, Client};
use mt_transcription::{should_query, Speech, Turn};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use uuid::Uuid;

// Omitted timing preserves the replay protocol: only explicit early=true
// requests semantic search, and incompatible legacy requests must fail closed.
#[derive(Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Timing {
    #[default]
    #[serde(skip)]
    Legacy,
    Automatic,
    AfterSpeech,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub revision: String,
    pub tag: String,
    pub mode: String,
    pub provider: String,
}

#[derive(Clone, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(skip)]
    lifecycle: Arc<repair::Lifecycle>,
    pub root: PathBuf,
    pub review: bool,
    #[serde(skip)]
    pub review_home: Option<PathBuf>,
    pub language: String,
    luna: Option<Grant>,
    knowledge: Option<String>,
    automatic_knowledge: bool,
    #[serde(skip)]
    used_knowledge: bool,
    #[cfg(early_live)]
    #[serde(skip)]
    facts: Option<Arc<Vec<crate::knowledge::Fact>>>,
    #[cfg(early_live)]
    #[serde(skip)]
    selector: Option<Arc<crate::luna::Selector>>,
    #[cfg(early_live)]
    #[serde(skip)]
    key_source: crate::key_file::Access,
    #[cfg(all(test, early_live))]
    #[serde(skip)]
    paid: bool,
    gpt: bool,
    direct_consent: bool,
    key: String,
    pub translator: String,
    mode: String,
    tag: String,
    consent: bool,
    mic: Option<String>,
    model: String,
    managed_speech: bool,
    timing: Timing,
    assistance: bool,
    early: bool,
    early_pack: PathBuf,
    #[cfg(early_live)]
    managed_pack: bool,
    #[cfg(early_live)]
    #[serde(skip)]
    runtime: crate::e5::Runtime,
    silero: String,
    replay: PathBuf,
    provider: String,
    revision: String,
    library_id: String,
    stale: bool,
    allow: bool,
    #[serde(skip)]
    pub measure: bool,
    #[cfg(debug_assertions)]
    #[serde(skip)]
    pub probe: Option<crate::context::Probe>,
}
#[derive(Clone)]
pub struct Library {
    pub cards: Arc<Vec<Card>>,
    pub client: Option<Client>,
}
pub fn fixture() -> Library {
    Library {
        cards: Arc::new(serde_json::from_str(include_str!("../../contracts/cards.json")).unwrap()),
        client: None,
    }
}
#[derive(Default)]
pub struct Hub {
    #[cfg(early_live)]
    pub knowledge: crate::knowledge::Knowledge,
    #[cfg(early_live)]
    pub keys: crate::key_file::Credentials,
    pub folder: crate::connection::Connection,
    pub imported: Option<Library>,
    pub import_id: String,
    pub memora: Option<Library>,
    pub memora_id: String,
    pub search_enabled: bool,
    pub active: Option<Handle>,
}
pub struct Handle {
    lifecycle: Arc<repair::Lifecycle>,
    #[cfg(all(test, early_live))]
    pub access: crate::key_file::Access,
    #[cfg(early_live)]
    pub runtime: crate::e5::Runtime,
    pub id: String,
    pub snapshot: Arc<Mutex<Value>>,
    pub stop: StopSignal,
    pub commands: Sender<Command>,
    pub done: Arc<AtomicBool>,
}
pub enum Command {
    Ask(String),
    #[cfg(early_live)]
    Luna(String, u64, u64, Value),
    #[cfg(all(test, early_live))]
    LunaReady(bool),
    Shown(Display, Value),
    GeneratedShown(crate::display::GeneratedDisplay),
    #[cfg(debug_assertions)]
    Decision(Value),
    #[cfg(early_live)]
    Prefix(Value),
    #[cfg(early_live)]
    PrefixFailed,
    #[cfg(early_live)]
    Ranked(crate::early::Decision),
    RetryTranslation(Display, u64),
    Translation(Display, Option<String>),
    Pending(String, u32),
    Answer(String, u32, Result<Reply, String>),
    Speech(Result<Vec<Turn>, String>),
}
impl Command {
    pub fn shown(data: Value) -> Result<Self, String> {
        let display = serde_json::from_value(data.clone()).map_err(|_| "Invalid display event")?;
        Ok(Self::Shown(display, data))
    }
}
pub(crate) fn usable(card: &Card, tag: &str) -> bool {
    !card.answer.trim().is_empty() && (tag.is_empty() || card.tags.iter().any(|t| t == tag))
}
impl Options {
    #[cfg(early_live)]
    fn attach_knowledge(
        &mut self,
        knowledge: &mut crate::knowledge::Knowledge,
    ) -> Result<(), String> {
        self.facts = knowledge.session_facts(
            self.automatic_knowledge,
            self.knowledge.as_deref(),
            self.luna.as_ref(),
        )?;
        // Selector::launch takes the Arc before recording finalization.
        self.used_knowledge = self.facts.is_some();
        Ok(())
    }

    fn clear_knowledge(&self, state: &mut Value) {
        if self.used_knowledge {
            state["turns"] = json!([]);
        }
    }
    fn authorized(&self, supported: bool, cards: &[Card]) -> bool {
        let Some(g) = &self.luna else { return false };
        let revision = match self.provider.as_str() {
            "import" => &self.library_id,
            "folder" if !self.stale => &self.revision,
            _ => return false,
        };
        supported
            && matches!(self.mode.as_str(), "typed" | "device")
            && !revision.is_empty()
            && *revision == g.revision
            && self.provider == g.provider
            && self.mode == g.mode
            && self.tag == g.tag
            && cards.iter().any(|c| usable(c, &self.tag))
            && !self.allow
            && !self.direct_consent
            && !self.gpt
            && !self.assistance
            && self.key.is_empty()
            && self.translator.is_empty()
            && self.early_pack.is_absolute()
    }
    fn partials(&self, supported: bool, cards: &[Card]) -> Result<bool, String> {
        if self.early && self.timing != Timing::Legacy {
            return Err("Conflicting suggestion settings".into());
        }
        let eligible = (self.early || self.timing == Timing::Automatic)
            && supported
            && matches!(self.language.as_str(), "auto" | "en")
            && matches!(self.provider.as_str(), "import" | "folder")
            && matches!(self.mode.as_str(), "device" | "replay")
            && !self.model.trim().is_empty()
            && !self.silero.trim().is_empty()
            && self.early_pack.is_absolute()
            && !self.gpt
            && !self.allow
            && !self.direct_consent
            && !self.assistance
            && self.key.is_empty()
            && self.translator.is_empty()
            && cards
                .iter()
                .filter(|c| usable(c, &self.tag))
                .nth(1)
                .is_some();
        if self.early && !eligible {
            return Err("Incompatible offline replay settings".into());
        }
        Ok(eligible)
    }
}
impl Hub {
    pub fn start(&mut self, mut opts: Options) -> Result<String, String> {
        let occupied = self
            .active
            .as_ref()
            .map(|h| h.lifecycle.occupied.clone())
            .unwrap_or_default();
        if matches!(opts.mode.as_str(), "device" | "replay")
            && occupied.load(SeqCst)
            && !self.busy()
        {
            return Err("Speech recognition is still stopping. Use typing or restart the app if this persists.".into());
        }
        opts.lifecycle = Arc::new(repair::Lifecycle {
            occupied,
            ..Default::default()
        });
        let direct = opts.provider == "direct";
        if direct != opts.direct_consent || (direct && opts.gpt) {
            return Err("Confirm direct GPT for this session".into());
        }
        if opts.mode == "typed" && opts.provider == "off" {
            return Err("Choose an answer source".into());
        }
        if (direct || opts.gpt) && opts.key.trim().is_empty() {
            return Err("OpenAI API key required for GPT".into());
        }
        if self.busy() {
            return Err("Already running".into());
        }
        if opts.mode != "typed" && !opts.root.is_absolute() {
            return Err("Choose an absolute archive folder".into());
        }
        if opts.mode == "device" && !opts.consent {
            return Err("Confirm recording consent first".into());
        }
        if opts.mode != "typed" {
            self.folder.separate(&opts.root)?
        }
        if self.folder.active != (opts.provider == "folder")
            || (!self.folder.active && (!opts.revision.is_empty() || opts.stale))
        {
            return Err("Reload the selected provider".into());
        }
        let lib = match opts.provider.as_str() {
            "folder" => {
                let lib = self.folder.library.clone().ok_or("Select an interview")?;
                if opts.revision != self.folder.revision
                    || opts.revision.is_empty()
                    || opts.allow
                    || opts.gpt
                    || opts.direct_consent
                    || !opts.key.is_empty()
                    || opts.assistance
                    || !opts.translator.is_empty()
                    || !lib.cards.iter().any(|c| usable(c, &opts.tag))
                {
                    return Err("Review the local interview and topic before starting.".into());
                }
                self.folder.validate(&lib, opts.stale)?;
                lib
            }
            "fixture" => fixture(),
            "off" | "direct" => Library {
                client: None,
                cards: Arc::new(vec![]),
            },
            "import" if self.import_id == opts.library_id => {
                self.imported.clone().ok_or("Import cards first")?
            }
            "connected" | "browse"
                if self.memora_id == opts.library_id
                    && (opts.provider == "browse" || self.search_enabled) =>
            {
                self.memora.clone().ok_or("Reload the selected provider")?
            }
            "import" | "connected" | "browse" => return Err("Reload the selected provider".into()),
            _ => return Err("Choose a library".into()),
        };
        if (opts.provider == "import" && lib.client.is_some())
            || (matches!(opts.provider.as_str(), "browse" | "connected") && lib.client.is_none())
        {
            return Err("Reload the selected provider".into());
        }
        if opts.provider == "connected"
            && !opts.tag.is_empty()
            && !lib.cards.iter().any(|c| c.tags.contains(&opts.tag))
        {
            return Err("Review the selected Memora topic".into());
        }
        if opts.provider == "connected" && !opts.allow {
            return Err("Question processing needs consent".into());
        }
        if opts.luna.is_some() && !opts.authorized(cfg!(early_live), &lib.cards) {
            return Err("Review the interview, topic and AI-assisted permission.".into());
        }
        #[cfg(not(early_live))]
        if opts.knowledge.is_some() || opts.automatic_knowledge {
            return Err("Knowledge unsupported".into());
        }
        let partials = opts.partials(cfg!(early_live), &lib.cards)?;
        #[cfg(early_live)]
        {
            if opts.luna.is_some() {
                opts.key_source = self
                    .keys
                    .authorize()
                    .ok_or("AI-assisted key unavailable. Retry or choose Local.")?;
            }
            if let Some(previous) = &self.active {
                opts.runtime = previous.runtime.clone()
            }
        }
        #[cfg(early_live)]
        if opts.managed_pack {
            crate::suggestions::selected(&opts.early_pack)
                .map_err(|_| "Search setup changed. Check files in Suggestions or choose Local.")?;
        }
        if opts.mode != "typed" {
            crate::home::records(&opts.root, true)?;
        }
        #[cfg(early_live)]
        opts.attach_knowledge(&mut self.knowledge)?;
        self.folder.generation += 1;
        if opts.stale {
            self.folder.revision.clear();
        }
        let id = Uuid::new_v4().to_string();
        let (tx, rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(
            json!({"sessionId":id,"sequence":0,"elapsedMs":0,"status":"Preparing","turns":[],"levels":[0,0]}),
        ));
        let stop = StopSignal::default();
        let done = Arc::new(AtomicBool::new(false));
        self.active = Some(Handle {
            lifecycle: opts.lifecycle.clone(),
            #[cfg(all(test, early_live))]
            access: opts.key_source.clone(),
            #[cfg(early_live)]
            runtime: opts.runtime.clone(),
            id: id.clone(),
            snapshot: state.clone(),
            stop: stop.clone(),
            commands: tx.clone(),
            done: done.clone(),
        });
        let sid = id.clone();
        thread::spawn(move || {
            let mut job = Job {
                #[cfg(early_live)]
                early: None,
                opts,
                lib,
                state,
                stop,
                tx,
                rx,
                start: Instant::now(),
                cursor: [0; 2],
                interview: Default::default(),
                reason: None,
                network_down: Arc::new(AtomicBool::new(false)),
            };
            if let Err(e) = job.run(&sid, partials) {
                job.update(|s| {
                    job.opts.clear_knowledge(s);
                    s["status"] = json!("Failed");
                    s["error"] = json!(e);
                });
            }
            job.stop.request();
            drop(job);
            done.store(true, SeqCst);
        });
        Ok(id)
    }
    pub fn busy(&self) -> bool {
        self.active.as_ref().is_some_and(|h| !h.done.load(SeqCst))
    }
    pub fn cancel_repair(&self) {
        if let Some(h) = &self.active {
            h.lifecycle.cancel.store(true, SeqCst);
        }
    }
    pub fn stop(&self) {
        if let Some(h) = &self.active {
            h.stop.request()
        }
    }
}
struct Job {
    #[cfg(early_live)]
    early: Option<crate::early::Live>,
    opts: Options,
    lib: Library,
    state: Arc<Mutex<Value>>,
    stop: StopSignal,
    tx: Sender<Command>,
    rx: Receiver<Command>,
    start: Instant,
    cursor: [u64; 2],
    interview: crate::language::Interview,
    reason: Option<String>,
    network_down: Arc<AtomicBool>,
}
#[cfg(not(test))]
use mt_gpt_fallback::answer as generate;
#[cfg(test)]
fn generate(
    question: &str,
    language: &str,
    key: &str,
) -> Result<Option<mt_gpt_fallback::Formulations>, String> {
    if (question, language, key) == ("What is a cache?", "en", "synthetic") {
        return Ok(Some(mt_gpt_fallback::Formulations {
            simple: "A cache reuses results.".into(),
            senior: "Reusing results trades freshness for speed.".into(),
            example: "Suppose a shop caches prices for one minute.".into(),
        }));
    }
    assert_eq!(
        (question, language, key),
        ("Расскажите о себе", "ru", "synthetic")
    );
    Ok(None)
}
fn search_error(down: &AtomicBool, error: mt_memora_client::Error) -> String {
    if error != mt_memora_client::Error::Unresolved {
        down.store(true, SeqCst);
    }
    err(error)
}

fn err(e: impl ToString) -> String {
    e.to_string()
}
fn name(ch: Channel) -> &'static str {
    if ch == Channel::Call {
        "Call"
    } else {
        "Mic"
    }
}
type Wav = hound::WavReader<std::io::BufReader<std::fs::File>>;
fn wav(path: PathBuf) -> Result<Wav, String> {
    let r = hound::WavReader::open(path).map_err(err)?;
    let s = r.spec();
    if s.channels != 1
        || s.sample_rate != 16000
        || s.bits_per_sample != 16
        || s.sample_format != hound::SampleFormat::Int
    {
        return Err("Expected mono PCM16 16 kHz".into());
    }
    Ok(r)
}
#[cfg(test)]
mod load;
mod queue;
mod repair;
mod review;

struct Decoder {
    input: queue::Input,
    done: Receiver<()>,
}
fn decoder(
    lease: repair::Lease,
    model: Speech,
    tx: Sender<Command>,
    #[cfg(early_live)] mut prefixes: Option<
        crate::call_feed::CallFeed<impl crate::call_feed::Source<Model = Speech> + Send + 'static>,
    >,
) -> Decoder {
    let (input, mut worker) = queue::pair();
    let (end, done) = mpsc::channel();
    thread::spawn(move || {
        let _lease = lease;
        let mut model = model;
        while let Some(f) = worker.next() {
            let out = model.push(name(f.channel), f.at_ms, &f.samples);
            #[cfg(early_live)]
            if out.is_ok() && f.channel == Channel::Call {
                if let Some(feed) = prefixes.as_mut() {
                    if feed.push(&model, f.at_ms, &f.samples).is_err() {
                        let _ = tx.send(Command::PrefixFailed);
                    }
                }
            }
            let failed = out.is_err();
            if failed {
                worker.metrics.fail_model();
            }
            if !matches!(&out,Ok(x) if x.is_empty()) && tx.send(Command::Speech(out)).is_err() {
                return;
            }
            if failed {
                return;
            }
        }
        if worker.metrics.timeout.load(SeqCst) {
            return;
        }
        let result = model.finish();
        if result.is_err() {
            worker.metrics.fail_model();
        }
        let _ = tx.send(Command::Speech(result));
        #[cfg(early_live)]
        if let Some(feed) = prefixes {
            if feed.finish().is_err() {
                let _ = tx.send(Command::PrefixFailed);
            }
        }
        drop(model);
        drop(_lease);
        let _ = end.send(());
    });
    Decoder { input, done }
}
impl Job {
    fn stale_call(&mut self, row: &Value, prefix: bool) {
        let segment = row["segmentMs"].as_u64().unwrap_or_default();
        let mut state = self.state.lock().unwrap();
        if state["turns"]
            .as_array()
            .and_then(|v| v.last())
            .is_some_and(|t| {
                t["segmentMs"]
                    .as_u64()
                    .or_else(|| t["startMs"].as_u64())
                    .is_some_and(|at| at > segment)
            })
        {
            return;
        }
        #[cfg(early_live)]
        {
            if let Some(early) = self.early.as_mut() {
                if !early.skip_stale(row, segment, prefix, &mut state) {
                    return;
                }
            }
            if let Some(selector) = &self.opts.selector {
                selector.invalidate();
            }
            Self::mark_superseded(&mut state);
        }
        #[cfg(not(early_live))]
        let _ = prefix;
        #[cfg(debug_assertions)]
        if let Some(p) = &mut self.opts.probe {
            p.expire(self.start.elapsed().as_millis() as u64, "stale");
        }
        // Keep history for pinned readers. Follow live has no current card.
        state["liveId"] = Value::Null;
        state["sequence"] = json!(state["sequence"].as_u64().unwrap() + 1);
    }
    fn fresh(&self, end: u64) -> bool {
        self.cursor[0] / 16 <= end.saturating_add(2000)
    }
    fn ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
    fn update(&self, f: impl FnOnce(&mut Value)) {
        let mut s = self.state.lock().unwrap();
        f(&mut s);
        s["sequence"] = json!(s["sequence"].as_u64().unwrap() + 1);
        s["elapsedMs"] = json!(self.ms())
    }
    fn stopped(&self) -> bool {
        self.stop.requested()
    }
    fn run(&mut self, id: &str, _partials: bool) -> Result<(), String> {
        #[cfg(early_live)]
        if self.opts.authorized(cfg!(early_live), &self.lib.cards) {
            #[cfg(test)]
            let dry = !self.opts.paid;
            #[cfg(not(test))]
            let dry = false;
            self.opts.selector = Some(Arc::new(crate::luna::Selector::launch(
                self.opts.early_pack.clone(),
                self.opts.runtime.clone(),
                self.lib.cards.clone(),
                self.opts.tag.clone(),
                self.stop.clone(),
                self.tx.clone(),
                dry,
                self.opts.key_source.clone(),
                self.opts.facts.take(),
            )));
        }
        if self.opts.mode == "typed" {
            self.update(|s| s["status"] = json!("Typing"));
            while !self.stopped() {
                self.commands(None, true)?;
                thread::sleep(Duration::from_millis(15));
            }
            self.finish_review(id);
            self.update(|s| {
                s["turns"] = json!([]);
                s["status"] = json!("Idle");
            });
            return Ok(());
        }
        let mut files = match self.opts.mode.as_str() {
            "replay" => Some([
                wav(self.opts.replay.join("Call.wav"))?,
                wav(self.opts.replay.join("Mic.wav"))?,
            ]),
            "demo" | "device" => None,
            _ => return Err("Unknown input".into()),
        };
        #[cfg(early_live)]
        if _partials {
            self.early = match crate::early::Live::prepare(
                self.opts.early_pack.clone(),
                self.opts.runtime.clone(),
                self.lib.cards.clone(),
                self.opts.tag.clone(),
                self.stop.clone(),
                self.tx.clone(),
            ) {
                Ok(live) => live,
                Err(message) => {
                    self.update(|s| s["timingNotice"] = json!(message));
                    None
                }
            };
            if self.stopped() {
                self.update(|s| s["status"] = json!("Idle"));
                return Ok(());
            }
            if self.opts.review_enabled() {
                if let Some(early) = &mut self.early {
                    early.review = Some(Vec::new());
                }
            }
            if self.early.is_some() {
                self.update(|s| s["liveId"] = Value::Null);
            }
        }
        let decoder = if self.opts.mode != "demo" && !self.opts.model.is_empty() {
            if self.opts.managed_speech {
                crate::models::verify_selection(&self.opts.model, &self.opts.silero)?;
            }
            let standard =
                || Speech::load_language(&self.opts.model, &self.opts.silero, &self.opts.language);
            #[cfg(not(early_live))]
            let main = standard()?;
            #[cfg(early_live)]
            let (main, prefix) = if self.early.is_some() {
                let state = self.state.clone();
                let managed = self
                    .opts
                    .managed_speech
                    .then(|| (self.opts.model.clone(), self.opts.silero.clone()));
                let pair = Speech::early_pair(
                    &self.opts.model,
                    &self.opts.silero,
                    &self.opts.language,
                    crate::early::backend,
                    || self.stopped(),
                    move || match &managed {
                        Some((model, silero)) => crate::models::verify_selection(model, silero),
                        None => Ok(()),
                    },
                    move |backend| {
                        use mt_transcription::SpeechBackend::*;
                        let mut s = state.lock().unwrap();
                        s["speechBackend"] = json!(match backend {
                            Auto => "Auto",
                            Cpu => "CPU",
                            CpuNoDevice => "CPU · No GPU",
                            CpuAfterSetup => "CPU · GPU setup failed",
                            CpuAfterDecode => "CPU · Auto decode failed",
                        });
                        s["sequence"] = json!(s["sequence"].as_u64().unwrap() + 1);
                    },
                );
                if self.stopped() {
                    self.update(|s| s["status"] = json!("Idle"));
                    return Ok(());
                }
                match pair {
                    Ok(Some([main, prefix])) => (main, Some(prefix)),
                    Ok(None) => {
                        self.update(|s| s["status"] = json!("Idle"));
                        return Ok(());
                    }
                    Err(_) => {
                        // Only degrade if the required model passes independently.
                        if self.opts.managed_speech {
                            crate::models::verify_selection(&self.opts.model, &self.opts.silero)?;
                        }
                        let main = standard()?;
                        self.lose_prefix();
                        self.update(|s| s["speechBackend"] = json!("CPU"));
                        (main, None)
                    }
                }
            } else {
                (standard()?, None)
            };
            Some(decoder(
                self.opts.lifecycle.acquire().ok_or("Speech worker busy")?,
                main,
                self.tx.clone(),
                #[cfg(early_live)]
                prefix
                    .zip(self.early.as_mut())
                    .map(|(speech, live)| crate::prefix::worker(speech, self.tx.clone(), live)),
            ))
        } else {
            None
        };
        if self.stopped() {
            self.update(|s| s["status"] = json!("Idle"));
            return Ok(());
        }
        crate::home::records(&self.opts.root, false)?;
        let mut a =
            Archive::start(&self.opts.root, id, &self.opts.tag, &self.opts.mode).map_err(err)?;
        let dir = a.dir.clone();
        a.meta["language"] = json!(self.opts.language);
        a.meta["transcription"] = json!(decoder.is_some());
        if let Some(d) = &decoder {
            a.recognition(d.input.report(false));
        }
        let (tx, frames) = mpsc::sync_channel(256);
        let lost = Arc::new(Mutex::new([queue::Loss::default(), queue::Loss::default()]));
        let flag = lost.clone();
        let mut capture = None;
        if self.opts.mode == "device" {
            match Capture::with_stop(self.opts.mic.clone(), self.stop.clone(), move |f| {
                if let Err(e) = tx.try_send(f) {
                    let full = matches!(e, mpsc::TrySendError::Full(_));
                    let f = match e {
                        mpsc::TrySendError::Full(f) | mpsc::TrySendError::Disconnected(f) => f,
                    };
                    flag.lock().unwrap()[usize::from(f.channel == Channel::Mic)].reject(&f, full);
                }
            }) {
                Ok(c) => capture = Some(c),
                Err(e) => {
                    drop(a);
                    let _ = std::fs::remove_dir_all(dir);
                    if self.stopped() {
                        self.update(|s| s["status"] = json!("Idle"));
                        return Ok(());
                    }
                    return Err(e);
                }
            }
        } else {
            drop(tx);
        }
        if self.stopped() {
            drop(capture);
            drop(a);
            let _ = std::fs::remove_dir_all(dir);
            self.update(|s| s["status"] = json!("Idle"));
            return Ok(());
        }
        a.checkpoint("Recording").map_err(err)?;
        if self.stopped() {
            drop(capture);
            drop(a);
            let _ = std::fs::remove_dir_all(dir);
            self.update(|s| s["status"] = json!("Idle"));
            return Ok(());
        }
        self.start = Instant::now();
        #[cfg(debug_assertions)]
        if let Some(p) = &self.opts.probe {
            let _ = p.start.set(self.start);
        }
        self.update(|s| {
            s["status"] = json!("Recording");
            s["path"] = json!(dir)
        });
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../../contracts/cases.json")).unwrap();
        let mut next = 0;
        let mut index = 0;
        let mut sync = 2000;
        let mut levels = [0.; 2];
        let mut meter = 0;
        let result = (|| -> Result<(), String> {
            while !self.stopped() {
                let now = self.ms();
                if capture.is_some() {
                    for f in frames.try_iter().take(64) {
                        self.frame(&mut a, f, &decoder, &mut levels)?
                    }
                } else if now >= next {
                    let mut empty = true;
                    for (i, ch) in [Channel::Call, Channel::Mic].into_iter().enumerate() {
                        let mut f = tone(ch, next, 40);
                        if let Some(readers) = &mut files {
                            f.samples = readers[i]
                                .samples::<i16>()
                                .take(640)
                                .collect::<Result<_, _>>()
                                .map_err(err)?;
                        } else if cases.get(index).is_none_or(|t| {
                            t["channel"] != name(ch)
                                || next < t["startMs"].as_u64().unwrap()
                                || next >= t["endMs"].as_u64().unwrap()
                        }) {
                            f.samples.fill(0)
                        }
                        if !f.samples.is_empty() {
                            empty = false;
                            self.frame(&mut a, f, &decoder, &mut levels)?
                        }
                    }
                    if empty {
                        break;
                    }
                    next += 40;
                    if files.is_none()
                        && index < cases.len()
                        && next >= cases[index]["endMs"].as_u64().unwrap() + 720
                    {
                        let mut v = cases[index].clone();
                        let text = v["text"].as_str().unwrap();
                        let query = should_query(v["channel"].as_str().unwrap(), text);
                        v["revision"] = json!(1);
                        self.turn(Some(&mut a), v, query, true)?;
                        index += 1;
                    }
                }
                self.commands(Some(&mut a), true)?;
                if now >= sync {
                    if let Some(d) = &decoder {
                        a.recognition(d.input.report(false));
                    }
                    a.meta["captureDrops"] = json!(*lost.lock().unwrap());
                    a.checkpoint("Recording").map_err(err)?;
                    sync = now + 2000
                }
                if now >= meter {
                    self.update(|s| s["levels"] = json!(levels));
                    levels = [0.; 2];
                    meter = now + 100
                }
                thread::sleep(Duration::from_millis(5));
            }
            Ok(())
        })();
        self.stop.request();
        let duration = self.stop.limit_ms().unwrap_or_else(|| self.ms());
        self.update(|s| s["status"] = json!("Finalizing"));
        // The worker observes StopSignal independently. Drain until its sender
        // disconnects, before joining it, so the final burst can fit.
        let mut writable = result.is_ok();
        if let Err(e) = result {
            self.reason = Some(e)
        } else {
            for f in frames.iter() {
                if let Err(e) = self.frame(&mut a, f, &decoder, &mut levels) {
                    writable = false;
                    self.reason = Some(e);
                    break;
                }
            }
        }
        drop(capture);
        if let Some(end) = self.stop.limit_ms() {
            if writable {
                for ch in [Channel::Call, Channel::Mic] {
                    if let Err(e) = self.pad(&mut a, ch, end, &decoder, &mut levels) {
                        self.reason = Some(e);
                        break;
                    }
                }
            }
        }
        a.meta["captureDrops"] = json!(*lost.lock().unwrap());
        if lost.lock().unwrap().iter().any(queue::Loss::lost) {
            self.reason.get_or_insert("Capture queue overflow".into());
            a.meta["gaps"]
                .as_array_mut()
                .unwrap()
                .push(json!({"endMs":self.ms(),"cause":"overflow"}))
        }
        let recognition = decoder.map(|d| d.finish(Duration::from_secs(3)));
        if let Some(report) = &recognition {
            a.recognition(report.clone());
        }
        if let Err(e) = self.commands(Some(&mut a), false) {
            self.reason.get_or_insert(e);
        }
        let outcome = a.finish_report(self.reason.clone());
        self.finish_review(id);
        let repair = outcome
            .as_ref()
            .is_ok_and(repair::eligible)
            .then(|| repair::Destination::new(&dir, id));
        let recognition = outcome
            .as_ref()
            .map(|meta| meta["recognition"].clone())
            .unwrap_or_else(|_| json!(recognition));
        let (status, error) = match outcome {
            Ok(meta) => (
                meta["status"].as_str().unwrap().to_owned(),
                meta["reason"].as_str().map(str::to_owned),
            ),
            Err(e) => {
                let useful = ["call.wav", "mic.wav"]
                    .iter()
                    .any(|p| dir.join(p).metadata().is_ok_and(|m| m.len() > 44));
                (
                    (if useful { "Partial" } else { "Failed" }).into(),
                    Some(e.to_string()),
                )
            }
        };
        {
            let mut s = self.state.lock().unwrap();
            s["sequence"] = json!(s["sequence"].as_u64().unwrap() + 1);
            s["elapsedMs"] = json!(duration);
            if repair.is_some() {
                s["repair"] = json!("Running");
            }
            self.opts.clear_knowledge(&mut s);
            s["status"] = json!(status);
            s["recognition"] = json!(recognition);
            s["error"] =
                json!(error
                    .or_else(|| (status == "Partial")
                        .then(|| "Track gaps or length mismatch".to_string())));
            s["levels"] = json!([0, 0])
        }
        if let Some(destination) = repair {
            #[cfg(early_live)]
            drop(self.early.take());
            let result = match destination {
                Ok(dest) => repair::run(&self.opts, &dest, self.cursor),
                Err(e) => e,
            };
            let mut s = self.state.lock().unwrap();
            s["repair"] = json!(result);
            s["sequence"] = json!(s["sequence"].as_u64().unwrap() + 1);
        }
        Ok(())
    }
    fn pad(
        &mut self,
        a: &mut Archive,
        channel: Channel,
        until: u64,
        decoder: &Option<Decoder>,
        levels: &mut [f32; 2],
    ) -> Result<(), String> {
        let i = usize::from(channel == Channel::Mic);
        while self.cursor[i] < until * 16 {
            let at = self.cursor[i];
            let n = (until * 16 - at).min(1600) as usize;
            self.append(
                a,
                Frame {
                    channel,
                    at_ms: at / 16,
                    samples: vec![0; n],
                    gap: true,
                },
                decoder,
                levels,
            )?;
        }
        Ok(())
    }
    fn frame(
        &mut self,
        a: &mut Archive,
        mut f: Frame,
        decoder: &Option<Decoder>,
        levels: &mut [f32; 2],
    ) -> Result<(), String> {
        let i = usize::from(f.channel == Channel::Mic);
        if let Some(end) = self.stop.limit_ms() {
            f.samples
                .truncate((end.saturating_sub(f.at_ms) * 16) as usize)
        }
        if f.samples.is_empty() {
            return Ok(());
        }
        self.pad(a, f.channel, f.at_ms, decoder, levels)?;
        let overlap = (self.cursor[i] - f.at_ms * 16) as usize;
        if overlap >= f.samples.len() {
            return Ok(());
        }
        f.samples.drain(..overlap);
        f.at_ms = self.cursor[i] / 16;
        self.append(a, f, decoder, levels)
    }
    fn append(
        &mut self,
        a: &mut Archive,
        f: Frame,
        decoder: &Option<Decoder>,
        levels: &mut [f32; 2],
    ) -> Result<(), String> {
        let i = usize::from(f.channel == Channel::Mic);
        a.audio(i, &f.samples).map_err(err)?;
        self.cursor[i] += f.samples.len() as u64;
        if f.gap {
            a.meta["gaps"].as_array_mut().unwrap().push(
                json!({"channel":name(f.channel),"startMs":f.at_ms,"samples":f.samples.len()}),
            )
        }
        let peak = f
            .samples
            .iter()
            .map(|x| x.unsigned_abs())
            .max()
            .unwrap_or(0);
        levels[i] = levels[i].max(peak as f32 / 32768.);
        if let Some(d) = decoder {
            if !d.input.offer(f) {
                if a.meta["recognition"]["cause"].is_null() {
                    a.recognition(d.input.report(false));
                }
                #[cfg(early_live)]
                if i == 0 && self.early.as_ref().is_some_and(|e| e.prefixes.load(SeqCst)) {
                    self.lose_prefix();
                }
            }
        }
        Ok(())
    }
    fn translate(&self, display: Display, input: String) {
        let model = self.opts.translator.clone();
        let stop = self.stop.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            if !stop.requested() {
                let result = mt_translation::translate(&model, &input, "ru").ok();
                if !stop.requested() {
                    let _ = tx.send(Command::Translation(display, result));
                }
            }
        });
    }
    fn commands(&mut self, mut a: Option<&mut Archive>, live: bool) -> Result<(), String> {
        #[cfg(debug_assertions)]
        if let Some(p) = &mut self.opts.probe {
            let ms = self.start.elapsed().as_millis() as u64;
            if !live
                || p.pending
                    .as_ref()
                    .is_some_and(|t| ms.saturating_sub(t["finalMs"].as_u64().unwrap()) >= 2000)
            {
                p.expire(ms, if live { "timeout" } else { "stop" });
            }
        }
        while let Ok(cmd) = self.rx.try_recv() {
            match cmd {
                Command::Speech(Err(_)) => {
                    self.update(|s| s["error"] = json!("Transcription failed. Recording continues."));
                }
                Command::Speech(Ok(turns)) => {
                    for t in turns {
                        let row = json!({
                            "turnId":t.turn_id,"revision":t.revision,"channel":t.channel,
                            "startMs":t.start_ms,"segmentMs":t.segment_ms,"endMs":t.end_ms,"text":t.text
                        });
                        if live && t.channel=="Call" && !self.fresh(t.end_ms){
                            if let Some(archive)=a.as_deref_mut(){archive.record_turn(&row);}
                            self.stale_call(&row,false);
                            continue;
                        }
                        self.turn(a.as_deref_mut(), row, t.query, live)?;
                    }
                }
                Command::Ask(text) if live => {
                    let state=self.state.lock().unwrap();
                    let previous = state["turns"]
                        .as_array()
                        .unwrap()
                        .last()
                        .filter(|t|state.get("liveId").map_or(t.get("prefix").is_none(), |id| id==&t["turnId"]))
                        .cloned();
                    drop(state);
                    if let Some(mut t) = previous.filter(|t| text.is_empty() || t["text"] == text) {
                        if t["result"] != "Skipped" { continue; }
                        if self.opts.provider == "direct" {
                            if text.is_empty() { continue; }
                            t["manual"] = json!(true);
                        }
                        self.turn(a.as_deref_mut(), t, true, true)?;
                    } else if !text.is_empty() {
                        let submitted = json!({
                            "turnId":Uuid::new_v4().to_string(),"revision":1,
                            "channel":"Call","manual":true,"text":text,
                            "startMs":self.ms(),"endMs":self.ms()
                        });
                        self.turn(a.as_deref_mut(), submitted, true, true)?;
                    }
                }
                #[cfg(all(test,early_live))]
                Command::LunaReady(ok)=>self.update(|s|s["indexReady"]=json!(ok)),
                #[cfg(early_live)]
                Command::Luna(id,rev,generation,mut result) if live && !self.stopped()=>self.update(|s|{
                    if let Some(t)=s["turns"].as_array_mut().unwrap().iter_mut()
                        .find(|t|t["turnId"]==id && t["revision"]==rev && t["luna"]["generation"]==generation){
                        result["resolvedMs"]=json!(self.ms());
                        t["luna"]=result;
                    }
                }),
                Command::Pending(id, rev) if live && !self.stopped() => self.update(|s| {
                    if let Some(t) = s["turns"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|t| t["turnId"] == id && t["revision"] == rev)
                    {
                        t["fallback"] = json!(true);
                        t["result"] = json!("Waiting for GPT…")
                    }
                }),
                Command::Answer(id, rev, result) if live && !self.stopped() => self.update(|s| {
                    if let Some(t) = s["turns"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|t| t["turnId"] == id && t["revision"] == rev)
                    {
                        t["resolvedMs"] = json!(self.ms());
                        #[cfg(debug_assertions)]
                        if let Some(p)=&self.opts.probe {
                            let keys=match &result { Ok(Reply::Library(cards)) => Some(cards.iter().map(|c|&c.block_key).collect::<Vec<_>>()), _=>None };
                            p.emit(json!({"event":"baseline","turnId":id,"revision":rev,"keys":keys}));
                        }
                        match result {
                            Ok(Reply::Generated(answer)) => {
                                t["result"] = json!("GPT");
                                t["suggestion"] = json!({"answer":answer.simple,"senior":answer.senior,"example":answer.example})
                            }
                            Ok(Reply::Library(cards)) => {
                                t["result"] = json!(if cards.is_empty() {
                                    "No match"
                                } else {
                                    "Library"
                                });
                                t["cards"] = json!(cards)
                            }
                            Err(e) => t["result"] = json!(e),
                        }
                    }
                }),
                #[cfg(debug_assertions)]
                Command::Decision(v) => {
                    let ms = self.ms();
                    if let Some(p) = self.opts.probe.as_mut().filter(|p| p.select) {
                        let status = match p.pending.as_mut() {
                            Some(row) if live && !self.stop.requested() => crate::context::decide(row, &v, &self.lib.cards, ms),
                            _ => "stale",
                        };
                        p.emit(json!({"event":"decision","reply":v,"status":status}));
                        if status != "stale" {
                            let row = p.pending.take().unwrap();
                            if status == "show" {
                                self.publish(row);
                            }
                        }
                    }
                }
                #[cfg(early_live)]
                Command::Ranked(decision) if live && !self.stopped() => {
                    let cards = self.lib.cards.clone();
                    self.route(|early,state| early.apply(decision,&cards,state));
                }
                #[cfg(early_live)]
                Command::PrefixFailed if live && !self.stopped() => self.lose_prefix(),
                #[cfg(early_live)]
                Command::Prefix(t) if live && !self.stopped() => {
                    if !t["error"].is_null() {
                        self.lose_prefix();
                    } else if self.fresh(t["endMs"].as_u64().unwrap_or_default()) {
                        let query = should_query("Call", t["text"].as_str().unwrap());
                        self.route(|early,state| early.submit(t, query, true,state));
                    }else{self.stale_call(&t,true);}
                }
                Command::GeneratedShown(event) => {
                    event.record(&mut self.state.lock().unwrap(), self.ms());
                }
                Command::Shown(display, _data) => {
                    #[cfg(early_live)]
                    let ms=self.ms();
                    #[cfg(early_live)]
                    if let Some(early) = &mut self.early {
                        if early.semantic() {
                            early.painted(display, &_data, &mut self.state.lock().unwrap(), a.as_deref_mut(), live && !self.stop.requested(),ms);
                            continue;
                        }
                        // A frame scheduled before retirement cannot acknowledge a local result.
                        if _data["turnId"].as_str().is_some_and(|id| id.starts_with("early-")) {
                            continue;
                        }
                    }
                    let input = display.shown(
                        &mut self.state.lock().unwrap(),
                        a.as_deref_mut(),
                        live && !self.stopped(),
                        self.opts.measure,
                        self.ms(),
                    );
                    if let Some(input) = input {
                        self.translate(display, input);
                    }
                }
                Command::RetryTranslation(display, attempt) if live && !self.stopped() => {
                    let mut input = None;
                    self.update(|s| input = display.retry(s, attempt));
                    if let Some(input) = input {
                        self.translate(display, input);
                    }
                }
                Command::Translation(display, result) if live && !self.stopped() => {
                    self.update(|s| display.complete(s, result));
                }
                _ => (),
            }
        }
        #[cfg(early_live)]
        if live && !self.stopped() && self.early.as_ref().is_some_and(|e| e.needs_poll()) {
            self.route(crate::early::Live::poll);
        }
        Ok(())
    }
    #[cfg(early_live)]
    fn lose_prefix(&mut self) {
        self.route(|early, state| {
            early.lose_prefix(state);
            None
        });
    }
    #[cfg(early_live)]
    fn route(&mut self, action: impl FnOnce(&mut crate::early::Live, &mut Value) -> Option<Value>) {
        let Some(early) = self.early.as_mut().filter(|e| e.semantic()) else {
            return;
        };
        let retry = {
            let mut state = self.state.lock().unwrap();
            let previous = state["liveId"].clone();
            let retry = action(early, &mut state);
            // Only a real Live clear can retire the active final without a
            // replacement. Retirement into lexical search keeps its request.
            if !previous.is_null() && state.get("liveId") == Some(&Value::Null) {
                if let Some(selector) = &self.opts.selector {
                    selector.invalidate();
                    Self::mark_superseded(&mut state);
                }
            }
            state["sequence"] = json!(state["sequence"].as_u64().unwrap() + 1);
            retry
        };
        // Already archived. Only a current final can leave the semantic route.
        if let Some(row) = retry.filter(|_| !self.stopped()) {
            self.final_lookup(row, true, true);
        }
    }
    fn publish(&self, t: Value) {
        self.update(|s| {
            if t["result"] != "Skipped" {
                s.as_object_mut().unwrap().remove("liveId");
            }
            let list = s["turns"].as_array_mut().unwrap();
            if let Some(item) = list.iter_mut().find(|x| x["turnId"] == t["turnId"]) {
                *item = t
            } else {
                list.push(t)
            }
        });
    }
    #[cfg(early_live)]
    fn supersede(&self) {
        if let Some(selector) = &self.opts.selector {
            selector.invalidate();
            self.update(Self::mark_superseded);
        }
    }
    #[cfg(early_live)]
    fn mark_superseded(s: &mut Value) {
        for t in s["turns"].as_array_mut().unwrap() {
            if t["luna"]["status"] == "Pending" {
                t["luna"] = json!({"status":"Superseded"})
            }
            if t["luna"].is_object() && t["result"] == "Searching…" && t["semantic"] == true {
                t["result"] = json!("Superseded")
            }
        }
    }
    fn turn(
        &mut self,
        a: Option<&mut Archive>,
        t: Value,
        query: bool,
        live: bool,
    ) -> Result<(), String> {
        let duplicate = t["channel"] == "Call"
            && self.state.lock().unwrap()["turns"]
                .as_array()
                .unwrap()
                .iter()
                .any(|old| {
                    old["turnId"] == t["turnId"]
                        && (old["revision"].as_u64() > t["revision"].as_u64()
                            || (old["revision"] == t["revision"]
                                && !(old["result"] == "Skipped"
                                    && t["result"] == "Skipped"
                                    && query)))
                });
        if duplicate {
            return Ok(());
        }
        if t.get("result").is_none() && t["manual"] != true {
            a.ok_or("Unexpected speech")?.record_turn(&json!({"turnId":t["turnId"],"revision":t["revision"],"channel":t["channel"],"startMs":t["startMs"],"endMs":t["endMs"],"text":t["text"]}));
        }
        #[cfg(debug_assertions)]
        if let Some(p) = &self.opts.probe {
            p.emit(json!({"event":"speech","turn":t,"query":query,"live":live}));
        }
        #[cfg(debug_assertions)]
        let query = query || self.opts.probe.as_ref().is_some_and(|p| p.select);
        if t["channel"] != "Call" {
            return Ok(());
        }
        #[cfg(early_live)]
        let t = {
            let mut t = t;
            let early = self.early.as_ref();
            if early.is_some_and(|e| !e.accepts_final(&t)) {
                return Ok(());
            }
            let semantic = early.is_some_and(|e| e.semantic());
            if live && !self.stopped() {
                if let Some(selector) = &self.opts.selector {
                    if query || (semantic && crate::early::request(&t)) {
                        self.supersede();
                        if t.get("result").is_none() {
                            t["finalMs"] = json!(self.ms());
                            selector.submit(&mut t);
                        }
                    }
                }
                if semantic {
                    self.route(|early, state| early.submit(t, query, false, state));
                    return Ok(());
                }
            }
            if semantic {
                return Ok(());
            }
            t
        };
        self.final_lookup(t, query, live);
        Ok(())
    }
    fn final_lookup(&mut self, mut t: Value, query: bool, live: bool) {
        let id = t["turnId"].as_str().unwrap().to_string();
        let rev = t["revision"].as_u64().unwrap() as u32;
        let text = t["text"].as_str().unwrap().to_string();
        let target = if query {
            self.interview.target(&self.opts.language, &text)
        } else {
            "en"
        };
        let direct = self.opts.provider == "direct";
        let eligible = t["manual"] == true
            || (self.opts.mode != "demo" && (!direct || should_query("Call", &text)));
        let gpt_key = ((self.opts.gpt || direct) && eligible).then(|| self.opts.key.clone());
        t["language"] = json!(target);
        t["translateAnswers"] =
            json!(!direct && target == "ru" && !self.opts.translator.is_empty());
        let search = live
            && query
            && matches!(
                self.opts.provider.as_str(),
                "connected" | "fixture" | "import" | "folder"
            );
        let ask_direct = direct && live && query && eligible;
        t["result"] = json!(if ask_direct {
            "Waiting for GPT…"
        } else if search {
            "Searching…"
        } else if !query {
            "Skipped"
        } else {
            "Search off"
        });
        t["cards"] = json!([]);
        if t["finalMs"].is_null() {
            t["finalMs"] = json!(self.ms());
        }
        #[cfg(early_live)]
        if t["luna"].is_object() {
            // The semantic worker may have retired after the selector answered.
            if let Some(old) = self.state.lock().unwrap()["turns"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["turnId"] == t["turnId"] && r["revision"] == t["revision"])
            {
                t["luna"] = old["luna"].clone();
                if let Some(shown) = old.get("assistedShownMs") {
                    t["assistedShownMs"] = shown.clone();
                }
            }
            t["semantic"] = json!(false);
        }
        #[cfg(debug_assertions)]
        if let Some(p) = self.opts.probe.as_mut().filter(|p| p.select) {
            if live {
                p.expire(t["finalMs"].as_u64().unwrap(), "superseded");
                p.pending = Some(t);
            }
            return;
        }
        self.publish(t);
        if search || ask_direct {
            let lib = self.lib.clone();
            let tag = self.opts.tag.clone();
            let tx = self.tx.clone();
            let stop = self.stop.clone();
            let down = self.network_down.clone();
            let state = self.state.clone();
            let translator = self.opts.translator.clone();
            thread::spawn(move || {
                let current = || {
                    if stop.requested() {
                        return false;
                    }
                    let snapshot = state.lock().unwrap();
                    snapshot.get("liveId") != Some(&Value::Null)
                        && snapshot["turns"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|v| v["turnId"] == id && v["revision"] == rev)
                };
                if ask_direct {
                    let result = crate::fallback::direct(gpt_key.as_deref(), current, |key| {
                        generate(&text, target, key)
                    });
                    if current() {
                        let _ = tx.send(Command::Answer(id, rev, result));
                    }
                    return;
                }
                let search = |query: &str| {
                    if down.load(SeqCst) {
                        return Err("Search offline".into());
                    }
                    if let Some(client) = &lib.client {
                        client
                            .search(query, &tag, &lib.cards, true)
                            .map_err(|e| search_error(&down, e))
                    } else {
                        Ok(local_search(query, &tag, &lib.cards))
                    }
                };
                let result = crate::language::answers(
                    &text,
                    search,
                    |t, lang| {
                        if translator.is_empty() {
                            return Err("Local translation unavailable · select an Ollama model in Settings".into());
                        }
                        mt_translation::translate(&translator, t, lang)
                    },
                    current,
                );
                let result = resolve(
                    result,
                    gpt_key.as_deref(),
                    current,
                    || {
                        let _ = tx.send(Command::Pending(id.clone(), rev));
                    },
                    |key| generate(&text, target, key),
                );
                if current() {
                    let _ = tx.send(Command::Answer(id, rev, result));
                }
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn luna_grant_binds_mode_topic_and_revision() {
        let lib = fixture();
        let base = Options {
            provider: "import".into(),
            mode: "typed".into(),
            library_id: "v1".into(),
            early_pack: std::env::temp_dir(),
            luna: Some(Grant {
                provider: "import".into(),
                revision: "v1".into(),
                mode: "typed".into(),
                tag: String::new(),
            }),
            ..Default::default()
        };
        assert!(base.authorized(true, &lib.cards));
        assert!(!base.authorized(false, &lib.cards));
        for opts in [
            Options {
                luna: None,
                ..base.clone()
            },
            Options {
                library_id: "v2".into(),
                ..base.clone()
            },
            Options {
                tag: "other".into(),
                ..base.clone()
            },
            Options {
                mode: "device".into(),
                ..base.clone()
            },
            Options {
                provider: "connected".into(),
                ..base.clone()
            },
            Options {
                gpt: true,
                ..base.clone()
            },
            Options {
                direct_consent: true,
                ..base.clone()
            },
            Options {
                allow: true,
                ..base.clone()
            },
            Options {
                translator: "model".into(),
                ..base.clone()
            },
        ] {
            assert!(!opts.authorized(true, &lib.cards))
        }
        for mode in ["demo", "replay"] {
            let mut opts = base.clone();
            opts.mode = mode.into();
            opts.luna.as_mut().unwrap().mode = mode.into();
            assert!(!opts.authorized(true, &lib.cards))
        }
        let mut folder = base;
        folder.provider = "folder".into();
        folder.revision = "v1".into();
        folder.luna.as_mut().unwrap().provider = "folder".into();
        assert!(folder.authorized(true, &lib.cards));
        folder.stale = true;
        assert!(!folder.authorized(true, &lib.cards));
    }

    #[cfg(early_live)]
    #[test]
    fn skipped_speech_cannot_cancel_or_resubmit_a_pending_final() {
        let (mut job, _rank) = early_job();
        job.early = None;
        let (selector, take) = crate::luna::Selector::controlled();
        job.opts.selector = Some(Arc::new(selector));
        let row = |id: &str| json!({"channel":"Call","turnId":id,"revision":1,"manual":true,"text":"Question?"});
        job.turn(None, row("q"), true, true).unwrap();
        assert_eq!(take(), "q");
        job.turn(None, row("neutral"), false, true).unwrap();
        let state = job.state.lock().unwrap();
        assert_eq!(state["turns"][0]["luna"]["status"], "Pending");
        assert!(state["turns"][1]["luna"].is_null());
    }

    #[cfg(early_live)]
    #[test]
    fn generated_visibility_survives_local_rank_failure() {
        let (mut job, rank) = early_job();
        let (selector, take) = crate::luna::Selector::controlled();
        job.opts.selector = Some(Arc::new(selector));
        let state = job.state.clone();
        let mut send = |cmd| {
            job.tx.send(cmd).unwrap();
            job.commands(None, true).unwrap();
        };
        send(Command::Ask("What is a cache?".into()));
        let id = take();
        let row = state.lock().unwrap()["turns"][0].clone();
        let rev = row["revision"].as_u64().unwrap();
        send(Command::Luna(
            id.clone(),
            rev,
            row["luna"]["generation"].as_u64().unwrap(),
            json!({"status":"Generated","claims":[{"sentence":"Private","sources":[1]}]}),
        ));
        let paint = || {
            Command::GeneratedShown(
                serde_json::from_value(json!({
                    "turnId":id,"revision":rev,"visible":true,"firstLine":true,"following":true
                }))
                .unwrap(),
            )
        };
        send(paint());
        let shown = state.lock().unwrap()["turns"][0]["assistedShownMs"].clone();
        assert!(shown.is_u64());
        send(Command::Ranked(rank(None).failed()));
        let row = state.lock().unwrap()["turns"][0].clone();
        assert_eq!(row["luna"]["status"], "Generated");
        assert_eq!(row["assistedShownMs"], shown);
    }

    #[cfg(early_live)]
    #[test]
    fn generated_visibility_is_revision_bound_and_never_archived() {
        let dir = tempfile::tempdir().unwrap();
        let mut archive = Archive::start(dir.path(), "test", "", "replay").unwrap();
        let before = archive.meta.clone();
        let (mut job, _) = early_job();
        let state = job.state.clone();
        state.lock().unwrap()["turns"] =
            json!([{"turnId":"t","revision":2,"luna":{"generation":4,"status":"Pending"}}]);
        let mut send = |cmd| {
            job.tx.send(cmd).unwrap();
            job.commands(Some(&mut archive), true).unwrap();
        };
        let result = |rev, generation| {
            Command::Luna(
                "t".into(),
                rev,
                generation,
                json!({"status":"Generated","claims":[{"sentence":"Private","sources":[1]}]}),
            )
        };
        let paint = |revision, visible, first_line| {
            Command::GeneratedShown(serde_json::from_value(json!({"turnId":"t","revision":revision,"visible":visible,"firstLine":first_line,"following":false})).unwrap())
        };
        send(result(1, 4));
        send(result(2, 3));
        send(paint(2, true, true));
        assert_eq!(
            state.lock().unwrap()["turns"][0]["luna"]["status"],
            "Pending"
        );
        send(result(2, 4));
        send(paint(1, true, true));
        send(paint(2, false, true));
        send(paint(2, true, false));
        assert!(state.lock().unwrap()["turns"][0]["assistedShownMs"].is_null());
        send(paint(2, true, true));
        let row = state.lock().unwrap()["turns"][0].clone();
        assert!(row["assistedShownMs"].is_u64());
        assert!(row["localShownMs"].is_null());
        assert_eq!(before, archive.meta);
    }
    #[cfg(early_live)]
    #[test]
    fn luna_call_never_sends_mic_prefix_duplicate_or_stale_result() {
        let dir = tempfile::tempdir().unwrap();
        let mut archive = Archive::start(dir.path(), "test", "", "replay").unwrap();
        let (mut job, rank) = early_job();
        let (selector, take) = crate::luna::Selector::controlled();
        job.opts.selector = Some(Arc::new(selector));
        let state = job.state.clone();
        let tx = job.tx.clone();
        let stop = job.stop.clone();
        let mut send = |cmd| {
            tx.send(cmd).unwrap();
            job.commands(Some(&mut archive), true).unwrap();
        };
        let speech = |at: u64, channel: &str| {
            Command::Speech(Ok(vec![Turn {
                channel: channel.into(),
                start_ms: at,
                segment_ms: at,
                end_ms: at + 10,
                text: "What is a cache?".into(),
                turn_id: format!("voice-{at}"),
                revision: 1,
                query: true,
            }]))
        };
        send(speech(1, "Mic"));
        send(Command::Prefix(
            json!({"segmentMs":10,"text":"What is a cache","revision":2,"endMs":20}),
        ));
        send(Command::Ranked(rank(Some(0))));
        assert!(state.lock().unwrap()["turns"][0]["luna"].is_null());
        send(Command::shown(json!({"turnId":"early-1","revision":2,"documentKey":"guide","blockKey":"b0","index":0,"field":"answer","translated":false,"visible":true,"firstLine":true,"following":true})).unwrap());
        send(Command::PrefixFailed);
        send(speech(10, "Call"));
        assert_eq!(take(), "voice-10");
        let first = state.lock().unwrap()["turns"][1].clone();
        assert_eq!(first["previewId"], "early-1");
        assert_eq!(first["cards"][0]["blockKey"], "b0");
        send(speech(10, "Call"));
        assert_eq!(state.lock().unwrap()["turns"].as_array().unwrap().len(), 2);
        send(Command::Prefix(
            json!({"segmentMs":20,"text":"The weather","revision":2,"endMs":30}),
        ));
        assert_eq!(
            state.lock().unwrap()["turns"][1]["luna"]["status"],
            "Pending"
        );
        send(speech(20, "Call"));
        assert_eq!(take(), "voice-20");
        send(Command::Ranked(rank(None)));
        let generation = |row: &Value| row["luna"]["generation"].as_u64().unwrap();
        let reply = |row: &Value| {
            Command::Luna(
                row["turnId"].as_str().unwrap().into(),
                1,
                generation(row),
                json!({"status":"No match"}),
            )
        };
        send(reply(&first));
        assert_eq!(
            state.lock().unwrap()["turns"][1]["luna"]["status"],
            "Superseded"
        );
        let second = state.lock().unwrap()["turns"][2].clone();
        assert_eq!(second["result"], "No match");
        assert_eq!(second["turnId"], "voice-20");
        send(reply(&second));
        assert_eq!(
            state.lock().unwrap()["turns"][2]["luna"]["status"],
            "No match"
        );
        send(Command::Ask("Describe DNS".into()));
        let third = state.lock().unwrap()["turns"][3].clone();
        assert_eq!(take(), third["turnId"]);
        send(Command::Ranked(rank(Some(1))));
        assert_eq!(
            state.lock().unwrap()["turns"][3]["cards"][0]["blockKey"],
            "b1"
        );
        stop.request();
        send(reply(&third));
        assert_eq!(
            state.lock().unwrap()["turns"][3]["luna"]["status"],
            "Pending"
        );
    }

    #[test]
    fn unresolved_hits_block_fallback_without_disabling_future_searches() {
        use mt_memora_client::Error;
        let down = AtomicBool::new(false);
        let lookup = Err(search_error(&down, Error::Unresolved));
        assert!(resolve(lookup, Some("test"), || true, || panic!(), |_| panic!()).is_err());
        assert!(!down.load(SeqCst));
        search_error(&down, Error::Unavailable);
        assert!(down.load(SeqCst));
        search_error(&down, Error::Unresolved);
        assert!(down.load(SeqCst));
    }

    fn wait(h: &Hub, status: &str) -> Value {
        let start = Instant::now();
        loop {
            let a = h.active.as_ref().unwrap();
            let s = a.snapshot.lock().unwrap().clone();
            if s["status"] == status && (matches!(status, "Recording" | "Typing") || !h.busy()) {
                return s;
            }
            assert!(start.elapsed().as_secs() < 10, "{s}");
            thread::sleep(Duration::from_millis(10))
        }
    }
    #[test]
    fn missing_queue_frame_preserves_next_timestamp() {
        let d = tempfile::tempdir().unwrap();
        let mut a = Archive::start(d.path(), "test", "", "demo").unwrap();
        let (tx, rx) = mpsc::channel();
        let mut job = Job {
            #[cfg(early_live)]
            early: None,
            opts: Options::default(),
            lib: fixture(),
            state: Default::default(),
            stop: StopSignal::default(),
            tx,
            rx,
            start: Instant::now(),
            cursor: [0; 2],
            interview: Default::default(),
            reason: None,
            network_down: Default::default(),
        };
        let mut levels = [0.; 2];
        for at in [0, 80] {
            job.frame(&mut a, tone(Channel::Call, at, 40), &None, &mut levels)
                .unwrap()
        }
        job.frame(&mut a, tone(Channel::Mic, 0, 120), &None, &mut levels)
            .unwrap();
        assert_eq!(job.cursor, [1920, 1920]);
        assert_eq!(a.meta["gaps"][0]["startMs"], 40);
        let path = a.dir.join("call.wav");
        assert_eq!(a.finish(None).unwrap(), "Partial");
        let pcm: Vec<_> = hound::WavReader::open(path)
            .unwrap()
            .into_samples::<i16>()
            .map(Result::unwrap)
            .collect();
        assert!(pcm[640..1280].iter().all(|s| *s == 0));
        assert_eq!(pcm[1280..], tone(Channel::Call, 80, 40).samples);
    }
    #[test]
    fn stop_discards_queued_translation_even_before_finalization() {
        let (tx, rx) = mpsc::channel();
        let initial = json!({"sequence":0,"turns":[{"turnId":"t","revision":1,
            "language":"ru","translateAnswers":true,"cards":[{"documentKey":"d",
            "blockKey":"b","answer":"Original","translations":{"answer":{"pending":1}}}]}]});
        let mut job = Job {
            #[cfg(early_live)]
            early: None,
            opts: Options::default(),
            lib: fixture(),
            state: Arc::new(Mutex::new(initial.clone())),
            stop: StopSignal::default(),
            tx,
            rx,
            start: Instant::now(),
            cursor: [0; 2],
            interview: Default::default(),
            reason: None,
            network_down: Default::default(),
        };
        let display: Display = serde_json::from_value(json!({"turnId":"t","revision":1,
            "documentKey":"d","blockKey":"b","index":0,"field":"answer"}))
        .unwrap();
        job.tx
            .send(Command::RetryTranslation(display.clone(), 1))
            .unwrap();
        job.tx
            .send(Command::Translation(display, Some("Поздний ответ".into())))
            .unwrap();
        job.stop.request();
        job.commands(None, true).unwrap();
        assert_eq!(*job.state.lock().unwrap(), initial);
    }

    #[test]
    fn speech_lease_survives_typed_session_without_blocking_it() {
        let mut hub = Hub::default();
        let typed = Options {
            mode: "typed".into(),
            provider: "fixture".into(),
            ..Default::default()
        };
        hub.start(typed.clone()).unwrap();
        wait(&hub, "Typing");
        hub.stop();
        wait(&hub, "Idle");
        let lease = hub.active.as_ref().unwrap().lifecycle.acquire().unwrap();
        hub.start(typed).unwrap();
        wait(&hub, "Typing");
        hub.stop();
        wait(&hub, "Idle");
        let replay = Options {
            mode: "replay".into(),
            ..Default::default()
        };
        assert!(hub
            .start(replay.clone())
            .unwrap_err()
            .contains("still stopping"));
        drop(lease);
        assert!(hub.start(replay).unwrap_err().contains("absolute"));
    }
    #[cfg(early_live)]
    #[test]
    fn automatic_knowledge_start_fallback_and_stop_cleanup() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().canonicalize().unwrap();
        let folder = root.join("knowledge");
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join("pack.json");
        std::fs::write(
            &file,
            include_str!("../../contracts/knowledge-pack.example.json"),
        )
        .unwrap();
        let mut hub = Hub {
            imported: Some(fixture()),
            import_id: "v1".into(),
            keys: crate::key_file::Credentials::batch(false),
            ..Default::default()
        };
        hub.knowledge.standard = Some(folder);
        hub.restore_knowledge(Some(root.join("saved.json")));
        hub.manage_knowledge(crate::knowledge::Request::Adopt {})
            .unwrap();
        let mut opts = Options {
            provider: "import".into(),
            library_id: "v1".into(),
            mode: "typed".into(),
            early_pack: root.clone(),
            automatic_knowledge: true,
            luna: Some(Grant {
                provider: "import".into(),
                revision: "v1".into(),
                tag: String::new(),
                mode: "typed".into(),
            }),
            ..Default::default()
        };
        opts.attach_knowledge(&mut hub.knowledge).unwrap();
        let facts = opts.facts.take().unwrap();
        let draft = json!({"turns":[{"luna":{"status":"Generated","sources":{"1":{"background":true,"answer":facts[0].text}}}}]});
        let mut completed = draft.clone();
        opts.clear_knowledge(&mut completed);
        assert_eq!(completed["turns"], json!([]));
        assert!(opts.knowledge.is_none());
        let mut stale = opts.clone();
        stale.luna.as_mut().unwrap().revision = "expired".into();
        assert!(hub.start(stale).is_err());
        hub.start(opts.clone()).unwrap();
        wait(&hub, "Typing");
        hub.active.as_ref().unwrap().snapshot.lock().unwrap()["turns"] = draft["turns"].clone();
        hub.stop();
        assert_eq!(wait(&hub, "Idle")["turns"], json!([]));
        while hub.busy() {
            thread::sleep(Duration::from_millis(5));
        }
        std::fs::write(file, "{").unwrap();
        hub.start(opts.clone()).unwrap();
        wait(&hub, "Typing");
        let status = hub
            .manage_knowledge(crate::knowledge::Request::Status {})
            .unwrap();
        assert_eq!(status["count"], 0);
        assert!(status["error"].is_string());
        hub.stop();
        wait(&hub, "Idle");
        opts.attach_knowledge(&mut hub.knowledge).unwrap();
        assert!(opts.facts.is_none());
        let mut cards = json!({"turns":[{"cards":["prepared"]}]});
        opts.clear_knowledge(&mut cards);
        assert_eq!(cards["turns"][0]["cards"][0], "prepared");
    }

    #[test]
    fn typed_is_memory_only() {
        let d = tempfile::tempdir().unwrap();
        let mut hub = Hub::default();
        hub.start(Options {
            mode: "typed".into(),
            model: "invalid".into(),
            provider: "fixture".into(),
            root: d.path().into(),
            ..Default::default()
        })
        .unwrap();
        wait(&hub, "Typing");
        hub.active
            .as_ref()
            .unwrap()
            .commands
            .send(Command::Ask("What is a cache?".into()))
            .unwrap();
        for _ in 0..100 {
            if wait(&hub, "Typing")["turns"][0]["result"] == "Library" {
                break;
            }
            thread::sleep(Duration::from_millis(10))
        }
        assert_eq!(
            wait(&hub, "Typing")["turns"][0]["cards"][0]["blockKey"],
            "b0"
        );
        hub.stop();
        assert_eq!(wait(&hub, "Idle")["turns"], json!([]));
        assert_eq!(d.path().read_dir().unwrap().count(), 0);
    }
    #[test]
    fn only_eligible_call_or_explicit_text_can_reach_direct_gpt() {
        let d = tempfile::tempdir().unwrap();
        let mut a = Archive::start(d.path(), "test", "", "demo").unwrap();
        let (tx, rx) = mpsc::channel();
        let mut job = Job {
            #[cfg(early_live)]
            early: None,
            opts: serde_json::from_value(json!({"provider":"direct","directConsent":true,
                "mode":"replay","key":"synthetic"}))
            .unwrap(),
            lib: fixture(),
            state: Arc::new(Mutex::new(json!({"turns":[],"sequence":0}))),
            stop: StopSignal::default(),
            tx,
            rx,
            start: Instant::now(),
            cursor: [0; 2],
            interview: Default::default(),
            reason: None,
            network_down: Default::default(),
        };
        let row = |id, channel, text| json!({"turnId":id,"channel":channel,"text":text,"revision":1,"startMs":0,"endMs":1});
        job.turn(
            Some(&mut a),
            row("mic", "Mic", "What is a cache?"),
            true,
            true,
        )
        .unwrap();
        assert_eq!(job.state.lock().unwrap()["turns"], json!([]));
        job.turn(
            Some(&mut a),
            row("skip", "Call", "Расскажите о себе"),
            false,
            true,
        )
        .unwrap();
        job.tx.send(Command::Ask(String::new())).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        assert_eq!(job.state.lock().unwrap()["turns"][0]["result"], "Skipped");
        job.tx
            .send(Command::Ask("Расскажите о себе".into()))
            .unwrap();
        job.commands(Some(&mut a), true).unwrap();
        assert_eq!(job.state.lock().unwrap()["turns"][0]["manual"], true);
        job.turn(
            Some(&mut a),
            row("call", "Call", "What is a cache?"),
            true,
            true,
        )
        .unwrap();
        for _ in 0..100 {
            job.commands(Some(&mut a), true).unwrap();
            if job.state.lock().unwrap()["turns"][1]["result"] == "GPT" {
                break;
            }
            thread::sleep(Duration::from_millis(10))
        }
        let response = job.state.lock().unwrap()["turns"][1].clone();
        assert_eq!(response["result"], "GPT");
        assert_eq!(response["cards"], json!([]));
        assert_eq!(response["suggestion"]["answer"], "A cache reuses results.");
        job.opts.mode = "demo".into();
        job.turn(
            Some(&mut a),
            row("demo", "Call", "What is a cache?"),
            true,
            true,
        )
        .unwrap();
        assert_eq!(
            job.state.lock().unwrap()["turns"][2]["result"],
            "Search off"
        );
    }
    #[test]
    fn direct_needs_its_own_permission_and_bypasses_russian_translation() {
        let mut hub = Hub::default();
        let mut opts = Options {
            mode: "typed".into(),
            provider: "direct".into(),
            ..Default::default()
        };
        assert!(hub.start(opts.clone()).is_err());
        opts.direct_consent = true;
        assert!(hub.start(opts.clone()).is_err());
        opts.key = "synthetic".into();
        opts.gpt = true;
        assert!(hub.start(opts.clone()).is_err());
        opts.gpt = false;
        hub.start(opts).unwrap();
        let tx = &hub.active.as_ref().unwrap().commands;
        // Use a synthetic abstention. The test binary never calls the paid client.
        tx.send(Command::Ask("Расскажите о себе".into())).unwrap();
        for _ in 0..100 {
            if wait(&hub, "Typing")["turns"][0]["result"] == "No general GPT answer" {
                break;
            }
            thread::sleep(Duration::from_millis(10))
        }
        let s = wait(&hub, "Typing");
        assert_eq!(s["turns"][0]["language"], "ru");
        assert_eq!(s["turns"][0]["result"], "No general GPT answer");
        assert!(!s.to_string().contains("synthetic"));
        hub.stop();
        wait(&hub, "Idle");
    }
    #[test]
    fn lifecycle() {
        let d = tempfile::tempdir().unwrap();
        let mut h = Hub::default();
        let opts = Options {
            mode: "demo".into(),
            provider: "fixture".into(),
            root: d.path().into(),
            ..Default::default()
        };
        let id = h.start(opts.clone()).unwrap();
        assert!(h.start(opts.clone()).is_err());
        wait(&h, "Recording");
        let tx = &h.active.as_ref().unwrap().commands;
        for _ in 0..2 {
            tx.send(Command::Ask("What is a cache?".into())).unwrap()
        }
        for _ in 0..100 {
            if wait(&h, "Recording")["turns"][0]["result"] == "Library" {
                break;
            }
            thread::sleep(Duration::from_millis(10))
        }
        let s = wait(&h, "Recording");
        assert_eq!(s["turns"].as_array().unwrap().len(), 1);
        assert_eq!(s["turns"][0]["cards"][0]["blockKey"], "b0");
        tx.send(Command::Answer(
            s["turns"][0]["turnId"].as_str().unwrap().into(),
            0,
            Ok(Reply::Library(vec![])),
        ))
        .unwrap();
        thread::sleep(Duration::from_millis(60));
        h.stop();
        h.stop();
        let s = wait(&h, "Saved");
        assert_eq!(s["turns"][0]["result"], "Library");
        assert!(std::fs::read_to_string(
            PathBuf::from(s["path"].as_str().unwrap()).join("transcript.jsonl")
        )
        .unwrap()
        .is_empty());
        assert_ne!(id, h.start(opts.clone()).unwrap());
        h.stop();
        wait(&h, "Idle");
        assert!(h
            .start(Options {
                mode: "device".into(),
                ..opts
            })
            .is_err());
    }
    #[test]
    fn offline_script() {
        let d = tempfile::tempdir().unwrap();
        let mut h = Hub::default();
        h.start(Options {
            mode: "demo".into(),
            provider: "fixture".into(),
            root: d.path().into(),
            ..Default::default()
        })
        .unwrap();
        wait(&h, "Recording");
        thread::sleep(Duration::from_secs(5));
        h.stop();
        let s = wait(&h, "Saved");
        assert_eq!(s["turns"][0]["cards"][0]["blockKey"], "b0");
    }
    #[cfg(early_live)]
    #[test]
    #[ignore = "requires offline speech and the documented synthetic WAV"]
    fn continuous_overload_leaves_both_whisper_tracks_running() {
        use crate::call_feed::{CallFeed, Source};
        struct Stream(mpsc::SyncSender<Vec<i16>>);
        impl Source for Stream {
            type Model = Speech;
            fn push(&mut self, _: &Speech, pcm: &[i16]) -> Result<(), ()> {
                self.0.try_send(pcm.to_vec()).map_err(|_| ())
            }
        }
        let speech = PathBuf::from(std::env::var("MT_SPEECH_PACK").unwrap());
        let model = Speech::load(
            speech.join("ggml-base.bin").to_str().unwrap(),
            speech.join("ggml-silero-v6.2.0.bin").to_str().unwrap(),
        )
        .unwrap();
        let audio = wav(PathBuf::from(std::env::var("MT_SYNTH").unwrap()).join("Call.wav"))
            .unwrap()
            .into_samples::<i16>()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let (send, stalled) = mpsc::sync_channel(1);
        let (tx, rx) = mpsc::channel();
        let feed = CallFeed::new(Stream(send), Arc::new(AtomicBool::new(true)));
        let Decoder { input, done } = decoder(
            Arc::<repair::Lifecycle>::default().acquire().unwrap(),
            model,
            tx,
            Some(feed),
        );
        // Feed the same synthetic speech to both tracks. Never drain the optional queue.
        thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(30);
            for (i, samples) in audio.chunks(640).enumerate() {
                for channel in [Channel::Call, Channel::Mic] {
                    while !input.offer(Frame {
                        channel,
                        at_ms: i as u64 * 40,
                        samples: samples.to_vec(),
                        gap: false,
                    }) {
                        if Instant::now() >= deadline
                            || input.summary()[usize::from(channel == Channel::Mic)]["disconnected"]
                                != 0
                        {
                            return;
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                }
            }
        });
        done.recv_timeout(Duration::from_secs(30)).unwrap();
        let mut failures = 0;
        let mut finals = vec![];
        for cmd in rx.try_iter() {
            match cmd {
                Command::PrefixFailed => failures += 1,
                Command::Speech(out) => finals.extend(out.unwrap()),
                _ => panic!("Unexpected decoder event"),
            }
        }
        assert_eq!(failures, 1);
        assert_eq!(stalled.try_iter().count(), 1);
        for channel in ["Call", "Mic"] {
            assert!(finals
                .iter()
                .any(|t| t.channel == channel && !t.text.is_empty()));
        }
    }

    #[cfg(early_live)]
    #[test]
    #[ignore = "requires offline packs and the documented synthetic WAV"]
    fn early_wav() {
        let root = tempfile::tempdir().unwrap();
        let speech = PathBuf::from(std::env::var("MT_SPEECH_PACK").unwrap());
        let wav = PathBuf::from(std::env::var("MT_SYNTH").unwrap());
        let opts = Options {
            early: true,
            early_pack: std::env::var("MT_E5_PACK").unwrap().into(),
            mode: "replay".into(),
            provider: "import".into(),
            language: "en".into(),
            root: root.path().into(),
            replay: wav.clone(),
            model: speech.join("ggml-base.bin").to_str().unwrap().into(),
            silero: speech
                .join("ggml-silero-v6.2.0.bin")
                .to_str()
                .unwrap()
                .into(),
            ..Default::default()
        };
        let mut lib = fixture();
        Arc::make_mut(&mut lib.cards).truncate(6);
        let mut hub = Hub {
            folder: Default::default(),
            imported: Some(lib),
            ..Default::default()
        };
        hub.start(opts.clone()).unwrap();
        let h = hub.active.as_ref().unwrap();
        let start = Instant::now();
        let mut accepted = false;
        while hub.busy() {
            assert!(start.elapsed().as_secs() < 90);
            let state = h.snapshot.lock().unwrap().clone();
            if !accepted {
                if let Some(t) = state["turns"]
                    .as_array()
                    .unwrap()
                    .last()
                    .filter(|t| t["prefix"] == true)
                {
                    assert_eq!(t["cards"][0]["blockKey"], "b0");
                    h.commands.send(Command::shown(json!({"turnId":t["turnId"],"revision":t["revision"],"documentKey":"guide","blockKey":"b0","index":0,"visible":true,"firstLine":true,"field":"answer","translated":false,"following":true})).unwrap()).unwrap();
                    accepted = true;
                }
            }
            thread::sleep(Duration::from_millis(10))
        }
        let state = h.snapshot.lock().unwrap().clone();
        let backend = state["speechBackend"].as_str().unwrap();
        eprintln!("Early Whisper backend: {backend}");
        #[cfg(not(feature = "whisper"))]
        assert_eq!(backend, "CPU");
        assert_eq!(state["status"], "Saved", "{}", state["error"]);
        assert!(accepted, "Expected a confirmed prefix");
        assert_eq!(state["turns"].as_array().unwrap().len(), 1);
        let dir = PathBuf::from(state["path"].as_str().unwrap());
        let transcript = std::fs::read_to_string(dir.join("transcript.jsonl")).unwrap();
        assert!(transcript.contains("voice-Call") && !transcript.contains("prefix-"));
        for track in ["Call.wav", "Mic.wav"] {
            assert!(
                std::fs::read(wav.join(track)).unwrap()
                    == std::fs::read(dir.join(track.to_lowercase())).unwrap()
            );
        }
        let meta: Value =
            serde_json::from_slice(&std::fs::read(dir.join("session.json")).unwrap()).unwrap();
        assert_eq!(meta["cards"].as_array().unwrap().len(), 1);
        for pause in [0, 50] {
            hub.start(opts.clone()).unwrap();
            thread::sleep(Duration::from_millis(pause));
            hub.stop();
            wait(&hub, "Idle");
        }
    }
    #[test]
    fn automatic_contract_checks_native_inputs_even_for_forged_options() {
        let dir = tempfile::tempdir().unwrap();
        let base = json!({"timing":"automatic","mode":"device","provider":"import",
            "language":"auto","model":"model","silero":"vad","earlyPack":dir.path()});
        let cards = fixture().cards;
        let parse = |v| serde_json::from_value::<Options>(v).unwrap();
        assert!(parse(base.clone()).partials(true, &cards).unwrap());
        let mut local = parse(base.clone());
        local.provider = "folder".into();
        assert!(local.partials(true, &cards).unwrap());
        assert!(!local.partials(true, &cards[..1]).unwrap());
        assert!(!parse(base.clone()).partials(false, &cards).unwrap());
        assert!(!parse(base.clone()).partials(true, &cards[..1]).unwrap());
        for patch in [
            json!({"timing":"afterSpeech"}),
            json!({"mode":"typed"}),
            json!({"mode":"demo"}),
            json!({"provider":"connected"}),
            json!({"provider":"fixture"}),
            json!({"provider":"off"}),
            json!({"language":"ru"}),
            json!({"tag":"absent"}),
            json!({"model":" "}),
            json!({"silero":""}),
            json!({"earlyPack":"relative"}),
            json!({"assistance":true}),
            json!({"gpt":true}),
            json!({"translator":"model"}),
            json!({"key":"mock"}),
            json!({"allow":true}),
            json!({"directConsent":true}),
        ] {
            let mut v = base.clone();
            v.as_object_mut()
                .unwrap()
                .extend(patch.as_object().unwrap().clone());
            assert!(!parse(v).partials(true, &cards).unwrap(), "{patch}");
        }
        for v in [
            json!({"timing":"early"}),
            json!({"early":"true"}),
            json!({"timing":null}),
        ] {
            assert!(serde_json::from_value::<Options>(v).is_err());
        }
        assert!(parse(json!({"timing":"automatic","early":true}))
            .partials(true, &cards)
            .is_err());
        let mut hub = Hub {
            folder: Default::default(),
            imported: Some(fixture()),
            ..Default::default()
        };
        let mut opts = parse(base);
        opts.root = dir.path().into();
        assert!(hub.start(opts.clone()).unwrap_err().contains("consent"));
        opts.provider = "connected".into();
        opts.consent = true;
        assert!(hub.start(opts).unwrap_err().contains("provider"));
    }
    #[test]
    fn early_requires_local_inputs_and_answered_topic() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = fixture();
        let cards = Arc::make_mut(&mut lib.cards);
        cards.truncate(4);
        for c in cards.iter_mut() {
            c.tags = vec!["selected".into()]
        }
        cards[0].answer = "  ".into();
        cards[2].tags.clear();
        let ids = cards
            .iter()
            .enumerate()
            .filter(|(_, c)| usable(c, "selected"))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        assert_eq!(ids, [1, 3]);
        cards.pop();
        let mut hub = Hub {
            folder: Default::default(),
            imported: Some(lib),
            ..Default::default()
        };
        let opts = Options {
            early: true,
            provider: "import".into(),
            mode: "replay".into(),
            language: "en".into(),
            root: dir.path().into(),
            early_pack: dir.path().into(),
            model: "test".into(),
            silero: "test".into(),
            tag: "selected".into(),
            ..Default::default()
        };
        assert!(hub.start(opts.clone()).is_err());
        hub.imported = Some(fixture());
        let opts = Options {
            tag: String::new(),
            ..opts
        };
        for bad in [
            Options {
                provider: "fixture".into(),
                ..opts.clone()
            },
            Options {
                language: "ru".into(),
                ..opts.clone()
            },
            Options {
                translator: "model".into(),
                ..opts.clone()
            },
            Options {
                gpt: true,
                key: "mock".into(),
                ..opts.clone()
            },
            Options {
                mode: "demo".into(),
                ..opts.clone()
            },
            Options {
                model: String::new(),
                ..opts.clone()
            },
            Options {
                early_pack: PathBuf::new(),
                ..opts.clone()
            },
        ] {
            assert!(hub.start(bad).is_err())
        }
        #[cfg(not(early_live))]
        assert!(hub.start(opts).is_err());
        assert!(!hub.busy());
    }
    #[cfg(early_live)]
    pub(super) fn early_job() -> (Job, impl Fn(Option<usize>) -> crate::early::Decision) {
        let (early, rank) = crate::early::Live::controlled();
        let (tx, rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(json!({"turns":[],"sequence":0})));
        let job = Job {
            opts: Options {
                early: true,
                provider: "import".into(),
                ..Default::default()
            },
            lib: fixture(),
            state,
            stop: StopSignal::default(),
            tx,
            rx,
            start: Instant::now(),
            cursor: [0; 2],
            interview: Default::default(),
            reason: None,
            network_down: Default::default(),
            early: Some(early),
        };
        (job, rank)
    }

    #[cfg(early_live)]
    #[test]
    fn stale_call_archives_without_ranking_or_reviving_pending_answers() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = Archive::start(dir.path(), "test", "", "replay").unwrap();
        let (mut job, rank) = early_job();
        let state = job.state.clone();
        let tx = job.tx.clone();
        let prefix = |ms| {
            Command::Prefix(
                json!({"segmentMs":ms,"endMs":ms+1,"text":"Explain cache stores","revision":1}),
            )
        };
        let stale = |ms| {
            Command::Speech(Ok(vec![Turn {
                channel: "Call".into(),
                start_ms: ms,
                segment_ms: ms,
                end_ms: ms + 1,
                text: "What is a cache?".into(),
                turn_id: format!("voice-{ms}"),
                revision: 1,
                query: true,
            }]))
        };
        tx.send(prefix(10)).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        tx.send(Command::Ranked(rank(Some(0)))).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        let pinned = state.lock().unwrap()["liveId"].clone();
        assert!(pinned.is_string());
        state.lock().unwrap()["turns"][0]["luna"] = json!({"status":"Pending"});
        tx.send(prefix(10)).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        let late = rank(Some(0));
        job.cursor[0] = 4000 * 16;
        tx.send(stale(100)).unwrap();
        tx.send(Command::Ranked(late)).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        {
            let s = state.lock().unwrap();
            assert!(s["liveId"].is_null());
            assert_eq!(s["turns"].as_array().unwrap().len(), 1);
            assert_eq!(s["turns"][0]["turnId"], pinned);
            assert_eq!(s["turns"][0]["luna"]["status"], "Superseded");
        }
        tx.send(prefix(3900)).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        tx.send(Command::Ranked(rank(Some(0)))).unwrap();
        tx.send(stale(200)).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        assert!(state.lock().unwrap()["liveId"].is_string());
        assert_eq!(
            std::fs::read_to_string(a.dir.join("transcript.jsonl"))
                .unwrap()
                .lines()
                .count(),
            2
        );
    }

    #[cfg(early_live)]
    #[test]
    fn queued_early_paint_survives_stop_without_holding_live() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = Archive::start(dir.path(), "test", "", "replay").unwrap();
        let (mut job, rank) = early_job();
        let state = job.state.clone();
        let tx = job.tx.clone();
        let mut send = |cmd| {
            tx.send(cmd).unwrap();
            job.commands(Some(&mut a), true).unwrap();
        };
        let text = "Explain cache stores";
        let prefix = |seg, text: &str| {
            Command::Prefix(json!({"segmentMs":seg,"text":text,"revision":2,"endMs":20}))
        };
        send(prefix(100, text));
        send(Command::Ranked(rank(Some(0))));
        let paint = json!({"turnId":"early-1","revision":2,"documentKey":"guide","blockKey":"b0","index":0,"field":"answer","translated":false,"visible":true,"firstLine":true,"following":true});
        tx.send(Command::shown(paint).unwrap()).unwrap();
        job.stop.request();
        let before = state.lock().unwrap().clone();
        job.commands(Some(&mut a), false).unwrap();
        assert_eq!(*state.lock().unwrap(), before);
        assert!(!job.early.as_ref().unwrap().is_held());
        assert_eq!(a.meta["cards"].as_array().unwrap().len(), 1);
        assert_eq!(a.meta["cards"][0]["id"], "guide/b0");
        assert_eq!(a.meta["cards"][0]["sha256"].as_str().unwrap().len(), 64);
    }

    #[cfg(early_live)]
    #[test]
    fn early_session_tracks_history_separately_from_live() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = Archive::start(dir.path(), "test", "", "replay").unwrap();
        let (mut job, rank) = early_job();
        let state = job.state.clone();
        let tx = job.tx.clone();
        let mut send = |cmd| {
            tx.send(cmd).unwrap();
            job.commands(Some(&mut a), true).unwrap();
        };
        let text = "Explain cache stores";
        let prefix = |seg, text: &str| {
            Command::Prefix(json!({"segmentMs":seg,"text":text,"revision":2,"endMs":20}))
        };
        send(prefix(100, text));
        send(Command::Ranked(rank(Some(0))));
        let paint = json!({"turnId":"early-1","revision":2,"documentKey":"guide","blockKey":"b0","index":0,"field":"answer","translated":false,"visible":true,"firstLine":true,"following":true});
        for key in ["visible", "firstLine"] {
            let mut hidden = paint.clone();
            hidden[key] = json!(false);
            send(Command::shown(hidden).unwrap());
        }
        send(prefix(200, "Describe solar power"));
        send(Command::Ranked(rank(None)));
        assert!(state.lock().unwrap()["liveId"].is_null());
        send(Command::Ask(text.into()));
        send(Command::Ranked(rank(Some(0))));
        assert_eq!(state.lock().unwrap()["liveId"], "early-3");
        assert_eq!(state.lock().unwrap()["turns"].as_array().unwrap().len(), 2);
        send(prefix(300, "Explain another topic"));
        let late = rank(Some(1));
        job.stop.request();
        tx.send(Command::Ranked(late)).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        assert!(state.lock().unwrap()["liveId"].is_null());
        assert_eq!(a.meta["cards"], json!([]));
    }

    #[cfg(early_live)]
    #[test]
    fn lost_prefix_keeps_semantic_finals_and_e5_failure_retries_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = Archive::start(dir.path(), "test", "", "replay").unwrap();
        let (mut job, rank) = early_job();
        let state = job.state.clone();
        let tx = job.tx.clone();
        let mut send = |cmd| {
            tx.send(cmd).unwrap();
            job.commands(Some(&mut a), true).unwrap();
        };
        let prefix = || {
            Command::Prefix(
                json!({"segmentMs":10,"text":"What is a cache?","revision":2,"endMs":20}),
            )
        };
        let speech = |at: u64| {
            Command::Speech(Ok(vec![Turn {
                channel: "Call".into(),
                start_ms: at,
                segment_ms: at,
                end_ms: at + 10,
                text: "What is a cache?".into(),
                turn_id: format!("voice-{at}"),
                revision: 1,
                query: true,
            }]))
        };
        send(prefix());
        send(Command::Ranked(rank(Some(0))));
        assert_eq!(state.lock().unwrap()["liveId"], "early-1");
        send(prefix());
        let late = rank(Some(1));
        send(Command::PrefixFailed);
        send(Command::Ranked(late));
        send(prefix());
        assert!(state.lock().unwrap()["liveId"].is_null());
        send(speech(10));
        send(Command::Ranked(rank(Some(0))));
        assert_eq!(state.lock().unwrap()["turns"][1]["prefix"], false);
        send(speech(20));
        let stale = rank(None).failed();
        send(speech(30));
        send(Command::Ranked(stale));
        assert!(state.lock().unwrap().get("liveId").is_some());
        send(Command::Ranked(rank(None).failed()));
        send(prefix());
        send(speech(30));
        let painted = |id: &str| {
            Command::shown(json!({"turnId":id,"revision":1,"documentKey":"guide","blockKey":"b0","index":0,"field":"answer","translated":false,"visible":true,"firstLine":true,"following":true})).unwrap()
        };
        send(painted("early-3"));
        let start = Instant::now();
        while state.lock().unwrap()["turns"][2]["result"] == "Searching…" {
            assert!(start.elapsed() < Duration::from_secs(2));
            thread::sleep(Duration::from_millis(5));
            job.commands(Some(&mut a), true).unwrap();
        }
        let s = state.lock().unwrap().clone();
        assert!(s.get("liveId").is_none());
        assert_eq!(s["turns"].as_array().unwrap().len(), 3);
        assert_eq!(s["turns"][2]["turnId"], "voice-30");
        assert_eq!(s["turns"][2]["cards"][0]["blockKey"], "b0");
        assert_eq!(a.meta["cards"], json!([]));
        tx.send(painted("voice-30")).unwrap();
        job.commands(Some(&mut a), true).unwrap();
        assert_eq!(a.meta["cards"].as_array().unwrap().len(), 1);
        assert!(job.reason.is_none());
    }

    #[cfg(early_live)]
    #[test]
    fn pressure_defers_final_disconnect_recovers_and_stop_cancels() {
        for stop in [true, false] {
            let (mut job, rank) = early_job();
            job.tx
                .send(Command::Ask("What is a cache?".into()))
                .unwrap();
            job.tx
                .send(Command::Ask("What is a database?".into()))
                .unwrap();
            job.commands(None, true).unwrap();
            assert!(job.early.as_ref().unwrap().semantic());
            assert!(job.state.lock().unwrap()["earlyWarning"].is_string());
            if stop {
                job.stop.request();
            }
            drop(rank);
            job.commands(None, true).unwrap();
            let state = job.state.lock().unwrap();
            assert_eq!(state["turns"].as_array().unwrap().len(), usize::from(!stop));
            if !stop {
                assert_eq!(state["turns"][0]["text"], "What is a database?");
                assert!(state.get("liveId").is_none());
            }
        }
    }

    #[cfg(early_live)]
    #[test]
    #[ignore = "requires offline packs and the documented synthetic WAV"]
    fn automatic_wav_downgrade() {
        let root = tempfile::tempdir().unwrap();
        let speech = PathBuf::from(std::env::var("MT_SPEECH_PACK").unwrap());
        let wav = PathBuf::from(std::env::var("MT_SYNTH").unwrap());
        let mut opts = Options {
            timing: Timing::Automatic,
            early_pack: root.path().join("missing"),
            mode: "replay".into(),
            provider: "import".into(),
            language: "en".into(),
            root: root.path().into(),
            replay: wav.clone(),
            model: speech.join("ggml-base.bin").to_str().unwrap().into(),
            silero: speech
                .join("ggml-silero-v6.2.0.bin")
                .to_str()
                .unwrap()
                .into(),
            ..Default::default()
        };
        let mut lib = fixture();
        Arc::make_mut(&mut lib.cards).truncate(6);
        // Use the entire synthetic question. Whisper can hear "cache" as
        // "cash", so the short fixture alone is not a lexical match.
        Arc::make_mut(&mut lib.cards)[0].question = "Could you please explain what is a cache, how a cache stores reusable results close to readers and how an expiry policy can control stale reads?".into();
        let mut hub = Hub {
            folder: Default::default(),
            imported: Some(lib),
            ..Default::default()
        };
        let bad = Options {
            model: "missing".into(),
            ..opts.clone()
        };
        hub.start(bad).unwrap();
        assert!(wait(&hub, "Failed")["error"].is_string());
        hub.start(opts.clone()).unwrap();
        hub.stop();
        wait(&hub, "Idle");
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        for prefix_loss in [false, true] {
            if prefix_loss {
                opts.early_pack = std::env::var("MT_E5_PACK").unwrap().into();
            }
            hub.start(opts.clone()).unwrap();
            let handle = hub.active.as_ref().unwrap();
            let start = Instant::now();
            let mut injected = false;
            while hub.busy() {
                assert!(start.elapsed() < Duration::from_secs(90));
                let s = handle.snapshot.lock().unwrap().clone();
                if prefix_loss && !injected && s["status"] == "Recording" {
                    handle.commands.send(Command::PrefixFailed).unwrap();
                    injected = true;
                }
                thread::sleep(Duration::from_millis(10));
            }
            let s = handle.snapshot.lock().unwrap().clone();
            assert_eq!(s["status"], "Saved", "{s}");
            assert!(s["timingNotice"].is_string());
            assert_eq!(s.get("liveId").is_some(), prefix_loss);
            assert!(
                s["turns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|t| t["cards"][0]["blockKey"] == "b0" && t["prefix"] != true),
                "{s}"
            );
            let dir = PathBuf::from(s["path"].as_str().unwrap());
            assert!(std::fs::read_to_string(dir.join("transcript.jsonl"))
                .unwrap()
                .contains("voice-Call"));
            for track in ["Call.wav", "Mic.wav"] {
                assert!(
                    std::fs::read(wav.join(track)).unwrap()
                        == std::fs::read(dir.join(track.to_lowercase())).unwrap()
                );
            }
        }
    }

    #[cfg(early_live)]
    #[test]
    fn stop_waits_for_finite_worker_release_before_restart() {
        let (mut job, _rank) = early_job();
        let (release, wait_release) = mpsc::channel();
        let (started, waiting) = mpsc::channel();
        let early = job.early.as_mut().unwrap();
        let enabled = early.prefixes.clone();
        early.track(thread::spawn(move || {
            started.send(()).unwrap();
            wait_release.recv_timeout(Duration::from_secs(3)).unwrap();
        }));
        let done = Arc::new(AtomicBool::new(false));
        let mut hub = Hub {
            folder: Default::default(),
            imported: None,
            active: Some(Handle {
                lifecycle: Default::default(),
                access: Default::default(),
                id: "delayed".into(),
                snapshot: job.state.clone(),
                stop: job.stop.clone(),
                commands: job.tx.clone(),
                done: done.clone(),
                runtime: Default::default(),
            }),
            ..Default::default()
        };
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        hub.stop();
        let (finished, wait_finish) = mpsc::channel();
        thread::spawn(move || {
            job.stop.request();
            drop(job);
            done.store(true, SeqCst);
            finished.send(()).unwrap();
        });
        let start = Instant::now();
        while enabled.load(SeqCst) {
            assert!(start.elapsed() < Duration::from_secs(2));
            thread::yield_now();
        }
        let opts = Options {
            mode: "typed".into(),
            provider: "fixture".into(),
            ..Default::default()
        };
        assert_eq!(hub.start(opts.clone()).unwrap_err(), "Already running");
        release.send(()).unwrap();
        wait_finish.recv_timeout(Duration::from_secs(2)).unwrap();
        hub.start(opts).unwrap();
        wait(&hub, "Typing");
        hub.stop();
        wait(&hub, "Idle");
    }

    #[cfg(early_live)]
    #[test]
    fn late_prefix_failure_does_not_mask_final_asr_at_stop() {
        for (live, stopped) in [(true, true), (false, false), (true, false)] {
            let (tx, rx) = mpsc::channel();
            let mut job = Job {
                opts: Options {
                    early: true,
                    ..Default::default()
                },
                lib: fixture(),
                state: Arc::new(Mutex::new(json!({"sequence":0}))),
                stop: Default::default(),
                tx,
                rx,
                start: Instant::now(),
                cursor: [0; 2],
                interview: Default::default(),
                reason: None,
                network_down: Default::default(),
                early: None,
            };
            if stopped {
                job.stop.request();
            }
            job.tx.send(Command::PrefixFailed).unwrap();
            job.commands(None, live).unwrap();
            assert!(job.reason.is_none());
            assert!(job.state.lock().unwrap()["error"].is_null());
            job.tx.send(Command::Speech(Err("final".into()))).unwrap();
            job.commands(None, false).unwrap();
            assert!(job.reason.is_none());
            assert!(job.state.lock().unwrap()["error"].is_string());
        }
    }
}

#[cfg(all(test, early_live))]
mod batch;
