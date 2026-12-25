import React, { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import "./style.css";
type Card = {
  documentKey: string;
  blockKey: string;
  question: string;
  answer: string;
  tags: string[];
};
type Turn = {
  suggestion?: string;
  language?: string;
  translated?: boolean;
  turnId: string;
  revision: number;
  text: string;
  result: string;
  cards: Card[];
  endMs: number;
};
type Snapshot = {
  sessionId: string;
  sequence: number;
  status: string;
  levels: number[];
  elapsedMs: number;
  turns: Turn[];
  path: string;
  error?: string;
};
type Init = {
  probe?: string;
  provider?: string;
  root: string;
  cards: Card[];
  speech: boolean;
};
const empty: Snapshot = {
  sessionId: "",
  sequence: -1,
  status: "Idle",
  levels: [0, 0],
  elapsedMs: 0,
  turns: [],
  path: "",
};
const modes = {
  demo: "Synthetic tones + scripted text",
  replay: "Replay two local WAVs",
  device: "System audio + microphone",
};
const providers = {
  fixture: "Sample library",
  import: "Local JSON",
  browse: "Memora · browse only",
  connected: "Memora · search",
  off: "Record only",
};
function App() {
  const [gpt, enableGpt] = useState(false),
    [apiKey, changeKey] = useState("");
  const [info, setInfo] = useState<Init>(),
    [cfg, set] = useState({
      language: "auto",
      translator: "",
      root: "",
      mode: "demo",
      provider: "fixture",
      model: "",
      silero: "",
      replay: "",
      mic: "",
      allow: false,
      consent: false,
      tag: "",
    });
  const [s, update] = useState(empty),
    [error, fail] = useState(""),
    [settings, toggle] = useState(false),
    [busy, wait] = useState(false);
  const [remote, loaded] = useState<Card[]>(),
    [devices, list] = useState<string[]>([]),
    [tab, show] = useState(0),
    [filter, search] = useState(""),
    [font, size] = useState(17),
    [question, type] = useState("");
  const [held, hold] = useState(""),
    [variants, pick] = useState<Record<string, number>>({}),
    [seen, read] = useState("");
  const live = useRef<HTMLDivElement>(null),
    positions = useRef<Record<string, number>>({}),
    auth = useRef<HTMLFormElement>(null);
  const active = ["Recording", "Preparing", "Finalizing"].includes(s.status),
    recording = s.status === "Recording";
  const cards =
    cfg.provider === "fixture"
      ? info?.cards
      : cfg.provider === "off"
        ? []
        : remote;
  const turns = s.turns.filter((t) => t.result !== "Skipped"),
    last = turns.at(-1),
    current = turns.find((t) => t.turnId === held) ?? last;
  const id = current?.turnId ?? "",
    index = Math.min(
      variants[id] ?? 0,
      Math.max(0, (current?.cards.length ?? 0) - 1),
    ),
    card = current?.cards[index];
  function report(e: unknown) {
    fail(String(e));
  }
  function control(action: string, data: unknown = null) {
    return invoke("control", { session: s.sessionId, action, data }).catch(
      report,
    );
  }
  async function recovery(root: string) {
    if (!root) return;
    const found = await invoke<string[][]>("recover", { root });
    if (found.length) fail(found.map(([p, r]) => r + " · " + p).join("\n"));
  }
  useEffect(() => {
    invoke<Init>("init")
      .then((v) => {
        setInfo(v);
        if (v.probe) {
          loaded(v.cards);
          set((c) => ({
            ...c,
            root: v.root,
            mode: "replay",
            provider: v.provider!,
            model: "synthetic",
          }));
          update({ ...empty, status: "Preparing", sessionId: v.probe });
          return;
        }
        const root = localStorage.getItem("interviews") || v.root || "";
        set((c) => ({ ...c, root }));
        return recovery(root);
      })
      .catch(report);
  }, []);
  useEffect(() => {
    if (!active) return;
    let pending = false,
      dead = false;
    const timer = setInterval(async () => {
      if (pending) return;
      pending = true;
      try {
        const v = await invoke<Snapshot>("snapshot");
        if (!dead && v)
          update((old) =>
            old.sessionId === v.sessionId && v.sequence > old.sequence
              ? v
              : old,
          );
      } catch (e) {
        report(e);
      } finally {
        pending = false;
      }
    }, 75);
    return () => {
      dead = true;
      clearInterval(timer);
    };
  }, [active, s.sessionId]);
  useEffect(() => {
    if (!tab && last) read(last.turnId + ":" + last.revision);
  }, [tab, last?.turnId, last?.revision]);
  useEffect(() => {
    if (live.current)
      live.current.scrollTop = positions.current[id + ":" + index] ?? 0;
    if (recording && !tab && card) {
      let frame = requestAnimationFrame(
        () =>
          (frame = requestAnimationFrame(
            () =>
              void control("shown", {
                turnId: id,
                revision: current?.revision,
                index,
              }),
          )),
      );
      return () => cancelAnimationFrame(frame);
    }
  }, [id, index, tab, current?.revision, card?.blockKey, recording]);
  function move(d: number) {
    if (!current) return;
    hold(id);
    pick({
      ...variants,
      [id]: Math.min(current.cards.length - 1, Math.max(0, index + d)),
    });
  }
  function ask() {
    void control("ask", question);
    type("");
    hold("");
    show(0);
  }
  useEffect(() => {
    function key(e: KeyboardEvent) {
      const mod = e.metaKey || e.ctrlKey;
      if (mod && e.key === "Enter" && recording) {
        e.preventDefault();
        ask();
        return;
      }
      if (
        (e.target as HTMLElement)?.closest(
          "input,textarea,select,[contenteditable]",
        ) ||
        settings
      )
        return;
      if (mod && ["1", "2"].includes(e.key)) {
        show(+e.key - 1);
        e.preventDefault();
        return;
      }
      if (!recording || tab || !current) return;
      const d = ["ArrowLeft", "ArrowUp"].includes(e.key) ? -1 : 1;
      if (["ArrowLeft", "ArrowRight"].includes(e.key) && current.cards.length)
        move(d);
      else if (["ArrowUp", "ArrowDown"].includes(e.key)) {
        if (e.altKey) hold(turns[turns.indexOf(current) + d]?.turnId ?? id);
        else {
          hold(id);
          live.current?.scrollBy(0, d * 70);
        }
      } else return;
      e.preventDefault();
    }
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  async function start() {
    wait(true);
    fail("");
    try {
      const sessionId = await invoke<string>("start", {
        options: { ...cfg, mic: cfg.mic || null, gpt, key: gpt ? apiKey : "" },
      });
      enableGpt(false);
      changeKey("");
      update({ ...empty, status: "Preparing", sessionId });
      localStorage.setItem("interviews", cfg.root);
      hold("");
      pick({});
      positions.current = {};
      show(0);
      read("");
      type("");
      set({ ...cfg, consent: false, allow: false });
    } catch (e) {
      report(e);
    } finally {
      wait(false);
    }
  }
  async function load(data: string | null) {
    const values = new FormData(auth.current ?? undefined);
    wait(true);
    fail("");
    loaded(undefined);
    try {
      loaded(
        await invoke<Card[]>("load", {
          origin: values.get("origin") || "",
          password: values.get("password") || "",
          token: values.get("token") || "",
          import: data,
        }),
      );
      set({ ...cfg, tag: "" });
    } catch (e) {
      report(e);
    } finally {
      wait(false);
      auth.current?.reset();
    }
  }
  if (["Saved", "Partial"].includes(s.status))
    return (
      <main className="saved">
        {s.error && <p role="alert">Partial · {s.error}</p>}
        <a
          href="#"
          title="Open folder · select to copy"
          onClick={(e) => {
            e.preventDefault();
            if (!window.getSelection()?.toString()) void control("open");
          }}
        >
          {s.path}
        </a>
        {error && <p role="alert">{error}</p>}
        <button
          aria-label="New session"
          title="New session"
          onClick={() => {
            update(empty);
            fail("");
          }}
        >
          ＋
        </button>
      </main>
    );
  const memora = cfg.provider === "connected" || cfg.provider === "browse";
  const warning = error || s.error;
  return (
    <main style={{ "--reading": font + "px" } as React.CSSProperties}>
      <header>
        <img src="/mark.svg" width="30" height="30" />
        <strong>Micro Trainer</strong>
        <button
          className="icon"
          aria-label="Decrease font"
          onClick={() => size(Math.max(13, font - 1))}
        >
          A−
        </button>
        <button
          className="icon"
          aria-label="Increase font"
          onClick={() => size(Math.min(32, font + 1))}
        >
          A+
        </button>
        <button disabled={active || busy} onClick={() => toggle(!settings)}>
          {settings ? "Done" : "Settings"}
        </button>
      </header>
      {warning && (
        <div role="alert" onClick={() => fail("")}>
          {warning}
        </div>
      )}
      {settings ? (
        <section className="settings">
          <label>
            Input
            <select
              value={cfg.mode}
              onChange={(e) =>
                set({ ...cfg, mode: e.target.value, consent: false })
              }
            >
              {Object.entries(modes).map(([v, t]) => (
                <option key={v} value={v}>
                  {t}
                </option>
              ))}
            </select>
          </label>
          {cfg.mode === "device" && (
            <>
              <button
                onClick={() =>
                  invoke<string[]>("devices").then(list).catch(report)
                }
              >
                Check microphones
              </button>
              <select
                aria-label="Mic"
                value={cfg.mic}
                onChange={(e) => set({ ...cfg, mic: e.target.value })}
              >
                <option value="">Default at start</option>
                {devices.map((d) => (
                  <option key={d}>{d}</option>
                ))}
              </select>
            </>
          )}
          {cfg.mode === "replay" && (
            <input
              placeholder="Folder with Call.wav and Mic.wav"
              value={cfg.replay}
              onChange={(e) => set({ ...cfg, replay: e.target.value })}
            />
          )}
          {cfg.mode !== "demo" &&
            (info?.speech ? (
              <>
                <small>Leave blank for audio only. Models run locally.</small>
                <input
                  placeholder="Whisper model path"
                  value={cfg.model}
                  onChange={(e) => set({ ...cfg, model: e.target.value })}
                />
                <input
                  placeholder="Silero model path"
                  value={cfg.silero}
                  onChange={(e) => set({ ...cfg, silero: e.target.value })}
                />
              </>
            ) : (
              <small>Audio only build · enable whisper for local speech.</small>
            ))}
          <label>
            Local translation model
            <input
              placeholder="Ollama model, e.g. qwen2.5:1.5b"
              value={cfg.translator}
              onChange={(e) =>
                set({ ...cfg, translator: e.target.value.trim() })
              }
            />
          </label>
          <small>
            Optional. Russian questions and English card answers go to local
            Ollama only. Disable Ollama cloud. Auto and Russian speech require
            multilingual Whisper.
          </small>
          <label>
            Knowledge
            <select
              disabled={busy}
              value={cfg.provider}
              onChange={(e) => {
                set({
                  ...cfg,
                  provider: e.target.value,
                  allow: false,
                  tag: "",
                });
                loaded(undefined);
                enableGpt(false);
                changeKey("");
              }}
            >
              {Object.entries(providers).map(([v, t]) => (
                <option key={v} value={v}>
                  {t}
                </option>
              ))}
            </select>
          </label>
          {cfg.provider === "import" && (
            <input
              type="file"
              accept=".json"
              onChange={(e) =>
                e.target.files?.[0]?.text().then(load).catch(report)
              }
            />
          )}
          {memora && (
            <form
              ref={auth}
              onSubmit={(e) => {
                e.preventDefault();
                void load(null);
              }}
              autoComplete="off"
            >
              <input
                required
                type="url"
                name="origin"
                placeholder="https://memora.example"
              />
              <input
                required
                name="password"
                type="password"
                placeholder="Viewer password"
              />
              {cfg.provider === "connected" && (
                <input
                  required
                  name="token"
                  type="password"
                  placeholder="Search bearer"
                />
              )}
              <button disabled={busy}>Load library</button>
            </form>
          )}
          <small>
            {cards
              ? cards.length + " cards"
              : "Load a library or choose Record only"}
          </small>
          {cfg.provider !== "browse" && cfg.provider !== "off" && (
            <>
              <label>
                <input
                  type="checkbox"
                  checked={gpt}
                  onChange={(e) => {
                    enableGpt(e.target.checked);
                    changeKey("");
                  }}
                />{" "}
                Ask GPT when the library finds no match
              </label>
              {gpt && (
                <>
                  <small>
                    Send unmatched Call and typed questions to OpenAI. Includes
                    WAV replay. Charges may apply. No audio or history is sent.
                  </small>
                  <input
                    aria-label="OpenAI API key"
                    placeholder="OpenAI API key · this session only"
                    type="password"
                    autoComplete="off"
                    value={apiKey}
                    onChange={(e) => changeKey(e.target.value)}
                  />
                </>
              )}
            </>
          )}
          <label>
            Interview folder
            <input
              value={cfg.root}
              onChange={(e) => set({ ...cfg, root: e.target.value })}
              onBlur={() => recovery(cfg.root).catch(report)}
            />
          </label>
          <label>
            <input
              type="checkbox"
              onChange={(e) =>
                invoke("pin", { on: e.target.checked }).catch(report)
              }
            />{" "}
            Keep above other windows
          </label>
          <small>
            ⌘ / Ctrl 1 and 2 switch views. ← → answers, ↑ ↓ scroll, Alt ↑ ↓
            history. ⌘ / Ctrl Enter submits.
          </small>
        </section>
      ) : (
        <>
          <div className="bar">
            {active ? (
              <>
                <b className={recording ? "red" : ""}>
                  {recording ? "● REC" : s.status}
                </b>
                <time>{new Date(s.elapsedMs).toISOString().slice(14, 19)}</time>
                {["Call", "Mic"].map((n, i) => (
                  <label key={n}>
                    {n}
                    <meter value={Math.sqrt(s.levels[i])} />
                  </label>
                ))}
              </>
            ) : (
              <>
                <select
                  aria-label="Interview language"
                  value={cfg.language}
                  onChange={(e) => set({ ...cfg, language: e.target.value })}
                >
                  <option value="auto">Auto</option>
                  <option value="en">English</option>
                  <option value="ru">Русский</option>
                </select>
                <select
                  aria-label="Topic"
                  value={cfg.tag}
                  onChange={(e) => set({ ...cfg, tag: e.target.value })}
                >
                  <option value="">All topics</option>
                  {[...new Set(cards?.flatMap((c) => c.tags))]
                    .sort()
                    .map((t) => (
                      <option key={t}>{t}</option>
                    ))}
                </select>
              </>
            )}
            <button
              className="primary"
              data-testid="toggle"
              disabled={
                busy ||
                s.status === "Finalizing" ||
                (!active &&
                  (!cards ||
                    (gpt && !apiKey.trim()) ||
                    !cfg.root ||
                    (cfg.mode === "device" && !cfg.consent) ||
                    (cfg.provider === "connected" && !cfg.allow)))
              }
              onClick={() => (active ? control("stop") : start())}
            >
              {active ? "Stop" : "Start"}
            </button>
          </div>
          <nav>
            <button aria-selected={!tab} onClick={() => show(0)}>
              Live{" "}
              {tab && last && seen !== last.turnId + ":" + last.revision
                ? "●"
                : ""}
            </button>
            <button aria-selected={!!tab} onClick={() => show(1)}>
              All Q&amp;A
            </button>
          </nav>
          <section hidden={!!tab} className="panel">
            {!active ? (
              <div className="intro">
                <small>SESSION SETUP</small>
                <h2>{modes[cfg.mode as keyof typeof modes]}</h2>
                <p>
                  {providers[cfg.provider as keyof typeof providers]} ·{" "}
                  {cards?.length ?? 0} cards
                </p>
                {cfg.provider !== "off" && cfg.provider !== "browse" && (
                  <p>
                    {cfg.translator
                      ? "Local translation · " + cfg.translator
                      : cfg.language !== "en"
                        ? "Russian translation needs a local model in Settings."
                        : "English originals"}
                  </p>
                )}
                <p>
                  Call and Mic are saved separately. Your folder may sync via
                  iCloud or OneDrive.
                </p>
                {gpt && (
                  <p>
                    <b>GPT enabled.</b> Unmatched questions can go to OpenAI and
                    incur charges.
                    {!apiKey.trim() && " Add an API key in Settings."}
                  </p>
                )}
                <code>{cfg.root || "Select a folder in Settings"}</code>
                {cfg.mode === "device" && (
                  <label>
                    <input
                      type="checkbox"
                      checked={cfg.consent}
                      onChange={(e) =>
                        set({ ...cfg, consent: e.target.checked })
                      }
                    />{" "}
                    Everyone agrees to recording all system sound and my mic.
                    Assistance is permitted.
                  </label>
                )}
                {cfg.provider === "connected" ? (
                  <label>
                    <input
                      type="checkbox"
                      checked={cfg.allow}
                      onChange={(e) => set({ ...cfg, allow: e.target.checked })}
                    />{" "}
                    Send Call questions and typed queries to Memora, including
                    possible external embeddings.
                  </label>
                ) : (
                  !gpt && <p>Queries stay on this device.</p>
                )}
              </div>
            ) : (
              <>
                <div className="sub">
                  <small>
                    {cfg.mode === "demo"
                      ? "SCRIPTED REPLAY"
                      : cfg.mode === "replay"
                        ? "WAV REPLAY"
                        : "SYSTEM + MIC"}{" "}
                    · {cfg.tag || "ALL"} ·{" "}
                    {(current?.language || cfg.language).toUpperCase()}
                  </small>
                  {held && (
                    <button onClick={() => hold("")}>
                      {held !== last?.turnId ? "New question" : "Follow live"}
                    </button>
                  )}
                </div>
                <div
                  className="reading"
                  ref={live}
                  onWheel={() => id && hold(id)}
                  onScroll={(e) => {
                    positions.current[id + ":" + index] =
                      e.currentTarget.scrollTop;
                  }}
                >
                  <h2>
                    {current?.text ?? (recording ? "Listening…" : s.status)}
                  </h2>
                  {current?.suggestion ? (
                    <>
                      <small>GPT · {current.language?.toUpperCase()}</small>
                      <article>{current.suggestion}</article>
                    </>
                  ) : card ? (
                    <>
                      <div className="sub">
                        <small>
                          {current?.translated
                            ? "ЛОКАЛЬНЫЙ ПЕРЕВОД"
                            : "FROM LIBRARY"}
                        </small>
                        <button
                          aria-label="Previous answer"
                          disabled={!index}
                          onClick={() => move(-1)}
                        >
                          ←
                        </button>
                        {index + 1} / {current!.cards.length}
                        <button
                          aria-label="Next answer"
                          disabled={index + 1 === current!.cards.length}
                          onClick={() => move(1)}
                        >
                          →
                        </button>
                      </div>
                      <article>{card.answer}</article>
                    </>
                  ) : (
                    <p>
                      {current?.result ??
                        (cfg.mode === "demo"
                          ? "First scripted question at 4.7 seconds."
                          : cfg.model
                            ? "Local transcription enabled."
                            : "Audio only. Type a question below.")}
                    </p>
                  )}
                </div>
                <form
                  className="ask"
                  onSubmit={(e) => {
                    e.preventDefault();
                    ask();
                  }}
                >
                  <input
                    aria-label="Question"
                    maxLength={2000}
                    value={question}
                    onChange={(e) => type(e.target.value)}
                    placeholder="Type a question…"
                  />
                  <button disabled={!recording}>Ask ↵</button>
                </form>
              </>
            )}
          </section>
          <section className="panel" hidden={!tab}>
            <input
              type="search"
              placeholder="Search questions and answers"
              value={filter}
              onChange={(e) => search(e.target.value)}
            />
            <div className="reading" data-testid="library">
              {cards
                ?.filter(
                  (c) =>
                    (!cfg.tag || c.tags.includes(cfg.tag)) &&
                    (c.question + " " + c.answer)
                      .toLowerCase()
                      .includes(filter.toLowerCase()),
                )
                .map((c) => (
                  <details key={JSON.stringify([c.documentKey, c.blockKey])}>
                    <summary>{c.question}</summary>
                    <article>{c.answer || "Answer not prepared"}</article>
                  </details>
                ))}
            </div>
          </section>
        </>
      )}
    </main>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
