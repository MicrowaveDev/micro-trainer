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
        mpsc::{self, Receiver, Sender, SyncSender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use uuid::Uuid;

#[derive(Clone, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    pub root: PathBuf,
    pub language: String,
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
    silero: String,
    replay: PathBuf,
    provider: String,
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
    pub library: Option<Library>,
    pub active: Option<Handle>,
}
pub struct Handle {
    pub id: String,
    pub snapshot: Arc<Mutex<Value>>,
    pub stop: StopSignal,
    pub commands: Sender<Command>,
    pub done: Arc<AtomicBool>,
}
pub enum Command {
    Ask(String),
    Shown(Display),
    #[cfg(debug_assertions)]
    Decision(Value),
    RetryTranslation(Display, u64),
    Translation(Display, Option<String>),
    Pending(String, u32),
    Answer(String, u32, Result<Reply, String>),
    Speech(Result<Vec<Turn>, String>),
}
impl Hub {
    pub fn start(&mut self, opts: Options) -> Result<String, String> {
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
        let lib = match opts.provider.as_str() {
            "fixture" => fixture(),
            "off" | "direct" => Library {
                client: None,
                cards: Arc::new(vec![]),
            },
            "connected" | "browse" | "import" => self.library.clone().ok_or("Load Memora first")?,
            _ => return Err("Choose a library".into()),
        };
        if (opts.provider == "import" && lib.client.is_some())
            || (opts.provider == "connected" && lib.client.is_none())
        {
            return Err("Reload the selected provider".into());
        }
        if opts.provider == "connected" && !opts.allow {
            return Err("Question processing needs consent".into());
        }
        let id = Uuid::new_v4().to_string();
        let (tx, rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(
            json!({"sessionId":id,"sequence":0,"elapsedMs":0,"status":"Preparing","turns":[],"levels":[0,0]}),
        ));
        let stop = StopSignal::default();
        let done = Arc::new(AtomicBool::new(false));
        self.active = Some(Handle {
            id: id.clone(),
            snapshot: state.clone(),
            stop: stop.clone(),
            commands: tx.clone(),
            done: done.clone(),
        });
        let sid = id.clone();
        thread::spawn(move || {
            let mut job = Job {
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
            if let Err(e) = job.run(&sid) {
                job.update(|s| {
                    s["status"] = json!("Failed");
                    s["error"] = json!(e);
                });
            }
            done.store(true, SeqCst);
        });
        Ok(id)
    }
    pub fn busy(&self) -> bool {
        self.active.as_ref().is_some_and(|h| !h.done.load(SeqCst))
    }
    pub fn stop(&self) {
        if let Some(h) = &self.active {
            h.stop.request()
        }
    }
}
struct Job {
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
struct Decoder {
    call: SyncSender<Frame>,
    mic: SyncSender<Frame>,
    done: Receiver<()>,
}
fn decoder(mut model: Speech, tx: Sender<Command>) -> Decoder {
    let (call, c) = mpsc::sync_channel::<Frame>(240);
    let (mic, m) = mpsc::sync_channel::<Frame>(160);
    let (end, done) = mpsc::channel();
    thread::spawn(move || {
        loop {
            let f = match c.try_recv() {
                Ok(f) => f,
                Err(status) => match m.recv_timeout(Duration::from_millis(5)) {
                    Ok(f) => f,
                    Err(mpsc::RecvTimeoutError::Disconnected)
                        if status == mpsc::TryRecvError::Disconnected =>
                    {
                        break
                    }
                    _ => continue,
                },
            };
            let out = model.push(name(f.channel), f.at_ms, &f.samples);
            let failed = out.is_err();
            if !matches!(&out,Ok(x) if x.is_empty()) && tx.send(Command::Speech(out)).is_err() {
                return;
            }
            if failed {
                return;
            }
        }
        let _ = tx.send(Command::Speech(model.finish()));
        let _ = end.send(());
    });
    Decoder { call, mic, done }
}
impl Job {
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
    fn run(&mut self, id: &str) -> Result<(), String> {
        if self.opts.mode == "typed" {
            self.update(|s| s["status"] = json!("Typing"));
            while !self.stopped() {
                self.commands(None, true)?;
                thread::sleep(Duration::from_millis(15));
            }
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
        let decoder = if self.opts.mode != "demo" && !self.opts.model.is_empty() {
            if self.opts.managed_speech {
                crate::models::verify_selection(&self.opts.model, &self.opts.silero)?;
            }
            Some(decoder(
                Speech::load_language(&self.opts.model, &self.opts.silero, &self.opts.language)?,
                self.tx.clone(),
            ))
        } else {
            None
        };
        if self.stopped() {
            self.update(|s| s["status"] = json!("Idle"));
            return Ok(());
        }
        let mut a =
            Archive::start(&self.opts.root, id, &self.opts.tag, &self.opts.mode).map_err(err)?;
        let dir = a.dir.clone();
        a.meta["language"] = json!(self.opts.language);
        a.meta["transcription"] = json!(decoder.is_some());
        let (tx, frames) = mpsc::sync_channel(256);
        let lost = Arc::new(AtomicBool::new(false));
        let flag = lost.clone();
        let mut capture = None;
        if self.opts.mode == "device" {
            match Capture::with_stop(self.opts.mic.clone(), self.stop.clone(), move |f| {
                if tx.try_send(f).is_err() {
                    flag.store(true, SeqCst)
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
        if lost.load(SeqCst) {
            self.reason = Some("Capture queue overflow".into());
            a.meta["gaps"]
                .as_array_mut()
                .unwrap()
                .push(json!({"endMs":self.ms(),"cause":"overflow"}))
        }
        if let Some(Decoder { call, mic, done }) = decoder {
            drop(call);
            drop(mic);
            if done.recv_timeout(Duration::from_secs(3)).is_err() {
                self.reason = Some("Transcript incomplete".into())
            }
        }
        if let Err(e) = self.commands(Some(&mut a), false) {
            self.reason = Some(e)
        }
        let outcome = a.finish(self.reason.clone());
        let (status, error) = match outcome {
            Ok(status) => (status, self.reason.clone()),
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
        self.update(|s| {
            s["status"] = json!(status);
            s["error"] =
                json!(error
                    .or_else(|| (status == "Partial")
                        .then(|| "Track gaps or length mismatch".to_string())));
            s["levels"] = json!([0, 0])
        });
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
            if (if i == 0 { &d.call } else { &d.mic }).try_send(f).is_err() {
                self.reason = Some("Transcription backlog or model failure".into())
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
                Command::Speech(Err(e)) => self.reason = Some(e),
                Command::Speech(Ok(turns)) => {
                    for t in turns {
                        let row = json!({
                            "turnId":t.turn_id,"revision":t.revision,"channel":t.channel,
                            "startMs":t.start_ms,"endMs":t.end_ms,"text":t.text
                        });
                        self.turn(a.as_deref_mut(), row, t.query, live)?;
                    }
                }
                Command::Ask(text) if live => {
                    let previous = self.state.lock().unwrap()["turns"]
                        .as_array()
                        .unwrap()
                        .last()
                        .cloned();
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
                Command::Pending(id, rev) if live => self.update(|s| {
                    if let Some(t) = s["turns"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|t| t["turnId"] == id && t["revision"] == rev)
                    {
                        t["result"] = json!("Waiting for GPT…")
                    }
                }),
                Command::Answer(id, rev, result) if live => self.update(|s| {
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
                Command::Shown(display) => {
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
        Ok(())
    }
    fn publish(&self, t: Value) {
        self.update(|s| {
            let list = s["turns"].as_array_mut().unwrap();
            if let Some(item) = list.iter_mut().find(|x| x["turnId"] == t["turnId"]) {
                *item = t
            } else {
                list.push(t)
            }
        });
    }
    fn turn(
        &mut self,
        a: Option<&mut Archive>,
        mut t: Value,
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
            a.ok_or("Unexpected speech")?.turn(&json!({"turnId":t["turnId"],"revision":t["revision"],"channel":t["channel"],"startMs":t["startMs"],"endMs":t["endMs"],"text":t["text"]})).map_err(err)?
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
                "connected" | "fixture" | "import"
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
        t["finalMs"] = json!(self.ms());
        #[cfg(debug_assertions)]
        if let Some(p) = self.opts.probe.as_mut().filter(|p| p.select) {
            if live {
                p.expire(t["finalMs"].as_u64().unwrap(), "superseded");
                p.pending = Some(t);
            }
            return Ok(());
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
                    !stop.requested()
                        && state.lock().unwrap()["turns"]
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
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
}
