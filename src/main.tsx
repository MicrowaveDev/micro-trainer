import React, { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import "./style.css";
import "./settings.css";
import { Section, Switch, Location, Shortcuts, type Group } from "./settings";
import { Icon, Picker, Tool, choices, topics, elapsed } from "./controls";
const themes = { system: "System", light: "Light", dark: "Dark" };
const languages = { auto: "Auto language", en: "English", ru: "Русский" };
function preference(key: string, fallback: string) {
  try {
    return localStorage.getItem(key) ?? fallback;
  } catch {
    return fallback;
  }
}
function save(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {
    /* Display preferences are optional. */
  }
}
function restoredTag(cards: Card[]) {
  const tag = preference("topic", "");
  return cards.some((c) => c.tags.includes(tag)) ? tag : "";
}

const fields = ["answer", "senior", "example"] as const;
type Field = (typeof fields)[number];
type Selection = Field | "original";
type LocalResult = { pending?: boolean; error?: string; value?: Formulations };
type Formulations = { answer: string; senior?: string; example?: string };
function hasStyles(v?: Formulations) {
  const texts = fields.map((k) => v?.[k]?.trim().toLowerCase());
  return texts.every(Boolean) && new Set(texts).size === fields.length;
}
type Card = Formulations & {
  documentKey: string;
  blockKey: string;
  question: string;
  tags: string[];
};
type Turn = {
  suggestion?: Formulations;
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
  demo?: boolean;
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
  const [open, expand] = useState<Group | null>(null);
  const [translation, translate] = useState(false);
  const [styleEnabled, enableStyle] = useState(false);
  const [libraryState, setLibraryState] = useState<
    "idle" | "loading" | "error"
  >("idle");
  const [refreshing, refresh] = useState(false);
  const [sessionGpt, setSessionGpt] = useState(false);
  const [gpt, enableGpt] = useState(false),
    [apiKey, changeKey] = useState("");
  const [info, setInfo] = useState<Init>(),
    [cfg, set] = useState({
      language: Object.hasOwn(languages, preference("language", ""))
        ? preference("language", "")
        : "auto",
      translator: "",
      root: "",
      mode: "device",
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
    [font, size] = useState(() =>
      Math.max(13, Math.min(32, Number(preference("font", "17")) || 17)),
    ),
    [theme, setTheme] = useState(() =>
      Object.hasOwn(themes, preference("theme", ""))
        ? preference("theme", "")
        : "system",
    ),
    [pinned, pin] = useState(false),
    [question, type] = useState("");
  const [held, hold] = useState(""),
    [variants, pick] = useState<Record<string, number>>({}),
    [styles, selectStyle] = useState<Record<string, Selection>>({}),
    [seen, read] = useState("");
  const find = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const system = matchMedia("(prefers-color-scheme: dark)");
    function applyTheme() {
      document.documentElement.dataset.theme =
        theme === "system" ? (system.matches ? "dark" : "light") : theme;
    }
    applyTheme();
    system.addEventListener("change", applyTheme);
    save("theme", theme);
    save("font", String(font));
    save("language", cfg.language);
    return () => system.removeEventListener("change", applyTheme);
  }, [theme, font, cfg.language]);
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
  const [styleModel, setStyleModel] = useState("");
  const [local, setLocal] = useState<Record<string, LocalResult>>({});
  const generation = useRef(0);
  useEffect(() => {
    if (!active) {
      generation.current++;
      setLocal({});
    }
  }, [active]);
  const answerKey = JSON.stringify([
    s.sessionId,
    id,
    current?.revision,
    card?.documentKey,
    card?.blockKey,
  ]);
  const result = local[answerKey];
  const generated = result?.value;
  const answer = current?.suggestion ?? generated ?? card;
  const styled = hasStyles(answer);
  const styleKey = generated ? answerKey : id;
  const field: Selection = generated
    ? (styles[styleKey] ?? "original")
    : styled
      ? (styles[id] ?? "answer")
      : "answer";
  // Keep the original reading position when a local result arrives.
  const positionKey = JSON.stringify([
    answerKey,
    generated && field === "original"
      ? "answer"
      : generated
        ? "local-" + field
        : field,
  ]);
  function chooseStyle(next: Selection) {
    hold(id);
    selectStyle({ ...styles, [styleKey]: next });
  }
  async function generate() {
    if (!card || !recording || result?.pending || !styleModel) return;
    const token = generation.current;
    hold(id);
    const store = (entry: LocalResult) => {
      if (token === generation.current)
        setLocal((old) => ({ ...old, [answerKey]: entry }));
    };
    store({ pending: true });
    try {
      const value = await invoke<Formulations>("local_styles", {
        model: styleModel,
        text: card.answer,
        language: current?.language ?? "en",
      });
      if (!hasStyles(value)) throw new Error("Incomplete local response.");
      store({ value });
    } catch (e) {
      store({ error: String(e) });
    }
  }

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
        const root = preference("interviews", "") || v.root || "";
        set((c) => ({
          ...c,
          root,
          mode: v.demo ? "demo" : "device",
          tag: restoredTag(v.cards),
        }));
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
    if (!settings && !tab && last) read(last.turnId + ":" + last.revision);
  }, [settings, tab, last?.turnId, last?.revision]);
  useEffect(() => {
    if (settings || tab) return;
    if (live.current)
      live.current.scrollTop = positions.current[positionKey] ?? 0;
    if (recording && !tab && card) {
      let frame = requestAnimationFrame(
        () =>
          (frame = requestAnimationFrame(
            () =>
              void control("shown", {
                turnId: id,
                revision: current?.revision,
                index,
                field: generated ? "answer" : field,
              }),
          )),
      );
      return () => cancelAnimationFrame(frame);
    }
  }, [settings, positionKey, index, tab, recording]);
  function move(d: number) {
    if (!current || current.cards.length < 2) return;
    hold(id);
    pick({
      ...variants,
      [id]: Math.min(current.cards.length - 1, Math.max(0, index + d)),
    });
  }
  function ask() {
    if (
      !recording ||
      (!question.trim() && s.turns.at(-1)?.result !== "Skipped")
    )
      return;
    void control("ask", question);
    type("");
    hold("");
    show(0);
  }
  useEffect(() => {
    function key(e: KeyboardEvent) {
      if (
        e.defaultPrevented ||
        e.isComposing ||
        document.querySelector("dialog[open]")
      )
        return;
      if (settings) {
        if (e.key === "Escape" && !busy) toggle(false);
        return;
      }
      const mod = e.metaKey || e.ctrlKey;
      if (mod && e.key === "f" && find.current) {
        e.preventDefault();
        show(1);
        requestAnimationFrame(() => find.current?.select());
        return;
      }
      if (mod && e.key === "Enter" && recording && !tab) {
        e.preventDefault();
        ask();
        return;
      }
      if (
        (e.target as HTMLElement)?.closest(
          "input,textarea,select,[contenteditable]",
        )
      )
        return;
      if (mod && ["1", "2"].includes(e.key)) {
        show(+e.key - 1);
        e.preventDefault();
        return;
      }
      if (!recording || tab || !current) return;
      if (styled && !mod && !e.altKey && ["1", "2", "3"].includes(e.key)) {
        chooseStyle(fields[Number(e.key) - 1]);
        e.preventDefault();
        return;
      }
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
        options: {
          ...cfg,
          model: cfg.model.trim(),
          silero: cfg.silero.trim(),
          mic: cfg.mic || null,
          gpt,
          key: gpt ? apiKey : "",
        },
      });
      save("interviews", cfg.root);
      setSessionGpt(gpt);
      enableGpt(false);
      changeKey("");
      update({ ...empty, status: "Preparing", sessionId });

      hold("");
      pick({});
      selectStyle({});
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
  async function load(file: File | null) {
    const values = new FormData(auth.current ?? undefined);
    wait(true);
    fail("");
    loaded(undefined);
    setLibraryState("loading");
    try {
      const dataCards = await invoke<Card[]>("load", {
        origin: values.get("origin") || "",
        password: values.get("password") || "",
        token: values.get("token") || "",
        import: file ? await file.text() : null,
      });
      loaded(dataCards);
      setLibraryState("idle");
      set((c) => ({ ...c, tag: restoredTag(dataCards), allow: false }));
    } catch (e) {
      setLibraryState("error");
      report(e);
    } finally {
      wait(false);
      auth.current?.reset();
    }
  }
  const tags = React.useMemo(() => topics(cards ?? []), [cards]);
  const matches = React.useMemo(
    () =>
      cards?.filter(
        (c) =>
          (!cfg.tag || c.tags.includes(cfg.tag)) &&
          (c.question + " " + c.answer)
            .toLowerCase()
            .includes(filter.trim().toLowerCase()),
      ) ?? [],
    [cards, cfg.tag, filter],
  );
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
            toggle(false);
            show(0);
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
  const mode =
    cfg.mode === "demo" ? "Demo" : cfg.mode === "replay" ? "WAV" : "Call + Mic";
  function changeMode(mode: string) {
    if (mode === cfg.mode) return;
    set({ ...cfg, mode, consent: false, allow: false });
    enableGpt(false);
    changeKey("");
  }
  function changeProvider(provider: string) {
    if (provider === cfg.provider) return;
    set({ ...cfg, provider, allow: false, tag: "", consent: false });
    loaded(undefined);
    setLibraryState("idle");
    enableGpt(false);
    changeKey("");
    search("");
  }
  async function choosePath(key: "model" | "silero" | "root" | "replay") {
    wait(true);
    try {
      const path = await invoke<string | null>("choose_path", {
        folder: key === "root" || key === "replay",
      });
      if (!path) return;
      set((c) => ({ ...c, [key]: path }));
      if (key === "root") await recovery(path);
    } catch (e) {
      report(e);
    } finally {
      wait(false);
    }
  }
  const librarySource =
    cfg.provider === "fixture"
      ? "Sample"
      : cfg.provider === "import"
        ? "JSON"
        : cfg.provider === "browse"
          ? "Browse"
          : "Memora";
  const librarySummary =
    cfg.provider === "off"
      ? providers.off
      : librarySource +
        " · " +
        (cards
          ? cards.length
          : libraryState === "loading"
            ? "Loading…"
            : libraryState === "error"
              ? "Error"
              : "Not loaded");
  const incomplete =
    (translation && !cfg.translator) ||
    (styleEnabled && !styleModel) ||
    (gpt && !apiKey.trim());
  const assistanceSummary = incomplete
    ? "Set up"
    : [(translation || styleEnabled) && "Local", gpt && "GPT"]
        .filter(Boolean)
        .join(" + ") || "Off";
  const groupProps = { open, expand };
  function configure(group: Group, selector: string) {
    expand(group);
    toggle(true);
    requestAnimationFrame(() =>
      document.querySelector<HTMLElement>(selector)?.focus(),
    );
  }
  const noSpeech = cfg.mode !== "demo" && (!info?.speech || !cfg.model.trim());
  const searchable = cfg.provider !== "off" && cfg.provider !== "browse";
  const action =
    cfg.mode === "demo"
      ? "Start demo"
      : cfg.mode === "replay"
        ? "Play replay"
        : cfg.provider === "off"
          ? "Record"
          : noSpeech
            ? "Start without transcription"
            : "Start session";
  const audioNotice =
    cfg.mode === "demo"
      ? "Saves demo audio only. Your mic is off."
      : "Saves WAV replay only. Your mic is off.";
  const source = providers[cfg.provider as keyof typeof providers];

  const missingSilero = !noSpeech && cfg.mode !== "demo" && !cfg.silero.trim();
  function pendingSetup():
    { message: string; group: Group; target: string } | undefined {
    if (!cards)
      return {
        message: "Load a library",
        group: "library",
        target:
          cfg.provider === "import"
            ? 'input[type="file"]'
            : 'input[name="origin"]',
      };
    if (!cfg.root.trim())
      return {
        message: "Choose an interview folder",
        group: "audio",
        target: "#folder",
      };
    if (cfg.mode === "replay" && !cfg.replay.trim())
      return { message: "Choose a WAV folder", group: "audio", target: "#wav" };
    if (missingSilero)
      return {
        message: "Add the Silero model",
        group: "speech",
        target: "#silero",
      };
    if (gpt && !apiKey.trim())
      return {
        message: "Add the OpenAI API key",
        group: "assistance",
        target: '[aria-label="OpenAI API key"]',
      };
  }
  const setup = pendingSetup();
  const needsSetup = info ? setup?.message : "Loading…";
  const needsConsent =
    (cfg.mode === "device" && !cfg.consent) ||
    (cfg.provider === "connected" && !cfg.allow);
  const reason = needsSetup || (needsConsent ? "Review permissions" : "");
  function selectTag(tag: string) {
    set({ ...cfg, tag });
    save("topic", tag);
    search("");
  }
  const startButton = (
    <button
      className={"primary" + (active ? " stop" : "")}
      data-testid="toggle"
      disabled={busy || s.status === "Finalizing" || (!active && !!reason)}
      onClick={() => (active ? control("stop") : start())}
    >
      {active && <Icon name="stop" />}
      {active ? "Stop" : action}
    </button>
  );
  return (
    <main
      className={settings ? "preferences" : undefined}
      style={{ "--reading": font + "px" } as React.CSSProperties}
    >
      <header>
        {settings ? (
          <>
            <h1>Settings</h1>
            <button disabled={busy} onClick={() => toggle(false)}>
              Done
            </button>
          </>
        ) : (
          <>
            <strong>
              <img src="/mark.svg" width="23" height="23" alt="" />
              Micro Trainer
            </strong>
            <Tool
              icon="settings"
              label="Settings"
              disabled={busy || !info}
              onClick={() => {
                expand(null);
                toggle(true);
              }}
            />
          </>
        )}
      </header>
      {warning && (
        <div role="alert" onClick={() => fail("")}>
          {warning}
        </div>
      )}
      {active && (
        <div className="bar levels">
          {recording ? (
            <>
              <time aria-label="Recording">● {elapsed(s.elapsedMs)}</time>
              {["Call", "Mic"].map((n, i) => (
                <span key={n}>
                  <meter value={Math.sqrt(s.levels[i])} aria-label={n} />
                  {n}
                </span>
              ))}
            </>
          ) : (
            <b>{s.status}…</b>
          )}
          {startButton}
        </div>
      )}
      {settings && (
        <section className="settings">
          <div className="groups">
            {!active && (
              <>
                <Section
                  {...groupProps}
                  name="speech"
                  status={
                    !info?.speech
                      ? "Unavailable"
                      : cfg.model && cfg.silero
                        ? "Files selected"
                        : "Set up"
                  }
                >
                  {info?.speech ? (
                    <>
                      <p>Turn spoken questions into text on this device.</p>
                      <Location
                        label="Speech model"
                        id="whisper"
                        hint="Whisper converts speech to text. Auto and Russian require multilingual Whisper."
                        path={cfg.model}
                        choose={() => choosePath("model")}
                      />
                      <Location
                        label="Pause detection"
                        id="silero"
                        hint="Silero VAD detects when a spoken question ends."
                        path={cfg.silero}
                        choose={() => choosePath("silero")}
                      />
                      <details className="models">
                        <summary>How to get the models</summary>
                        <small>
                          Get ggml-base.bin from ggerganov/whisper.cpp and
                          ggml-silero-v6.2.0.bin from ggml-org/whisper-vad on
                          Hugging Face. Verify their hashes before use. Auto and
                          Russian need multilingual Whisper without .en. Files
                          are checked at session start.
                        </small>
                      </details>
                      {(cfg.model || cfg.silero) && (
                        <button
                          onClick={() => set({ ...cfg, model: "", silero: "" })}
                        >
                          Clear files
                        </button>
                      )}
                    </>
                  ) : (
                    <p>Speech recognition requires a build with Whisper.</p>
                  )}
                </Section>
                <Section
                  {...groupProps}
                  name="audio"
                  status={cfg.mode === "device" ? "System + mic" : mode}
                >
                  <div className="line">
                    Source
                    <Picker
                      icon="audio"
                      label="Input"
                      disabled={busy}
                      items={choices(modes)}
                      value={cfg.mode}
                      onChange={changeMode}
                    />
                  </div>
                  {cfg.mode === "device" && (
                    <div className="line">
                      Microphone
                      <Picker
                        label="Mic"
                        icon="microphone"
                        items={[
                          { value: "", label: "System default" },
                          ...devices.map((d) => ({ label: d, value: d })),
                        ]}
                        value={cfg.mic}
                        onChange={(mic) => set({ ...cfg, mic, consent: false })}
                      >
                        <button
                          disabled={refreshing}
                          onClick={() => {
                            refresh(true);
                            invoke<string[]>("devices")
                              .then(list)
                              .catch(report)
                              .finally(() => refresh(false));
                          }}
                        >
                          {refreshing ? "Refreshing…" : "Refresh microphones"}
                        </button>
                      </Picker>
                    </div>
                  )}
                  {cfg.mode === "replay" && (
                    <Location
                      folder
                      label="WAV folder"
                      id="wav"
                      path={cfg.replay}
                      hint="Choose a folder containing Call.wav and Mic.wav."
                      choose={() => choosePath("replay")}
                    />
                  )}
                  <Location
                    folder
                    label="Save to"
                    id="folder"
                    path={cfg.root}
                    hint="Both audio tracks are saved here."
                    choose={() => choosePath("root")}
                  />
                  <small>This folder may sync via iCloud or OneDrive.</small>
                </Section>
                <Section {...groupProps} name="library" status={librarySummary}>
                  <Picker
                    label="Knowledge"
                    icon="book"
                    disabled={busy}
                    value={cfg.provider}
                    items={choices(providers)}
                    onChange={changeProvider}
                  />
                  {cfg.provider === "import" && (
                    <input
                      type="file"
                      disabled={busy}
                      aria-label="Import JSON"
                      accept=".json"
                      onChange={(e) => {
                        const file = e.target.files?.[0];
                        if (file) void load(file);
                        e.target.value = "";
                      }}
                    />
                  )}
                  {memora && (
                    <>
                      <small>
                        Load sends credentials to the Memora server.{" "}
                        {cfg.provider === "connected"
                          ? "Search can send Call and typed questions for external embeddings after consent."
                          : "Browse only. Questions stay on this device."}
                      </small>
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
                          aria-label="Memora URL"
                          name="origin"
                          placeholder="https://memora.example"
                        />
                        <input
                          required
                          aria-label="Viewer password"
                          name="password"
                          type="password"
                          placeholder="Viewer password"
                        />
                        {cfg.provider === "connected" && (
                          <input
                            required
                            aria-label="Search bearer"
                            name="token"
                            type="password"
                            placeholder="Search bearer"
                          />
                        )}
                        <button disabled={busy}>Load library</button>
                      </form>
                    </>
                  )}

                  {cfg.provider !== "off" && (
                    <small role="status">
                      {libraryState === "loading"
                        ? "Loading library…"
                        : libraryState === "error"
                          ? "Could not load library"
                          : cards
                            ? cards.length + " cards"
                            : "Library not loaded"}
                    </small>
                  )}
                </Section>
                <Section
                  {...groupProps}
                  name="assistance"
                  status={assistanceSummary}
                >
                  <Switch
                    label="Translate answers"
                    on={translation}
                    change={(on) => {
                      translate(on);
                      set({ ...cfg, translator: "" });
                    }}
                  />
                  {translation && (
                    <>
                      <small>
                        Local Ollama translates Russian questions and English
                        answers. Set OLLAMA_NO_CLOUD=1.
                      </small>
                      <input
                        aria-label="Local translation model"
                        placeholder="Ollama model, e.g. qwen2.5:1.5b"
                        value={cfg.translator}
                        onChange={(e) =>
                          set({ ...cfg, translator: e.target.value.trim() })
                        }
                      />
                    </>
                  )}
                  <Switch
                    label="Generate answer styles"
                    on={styleEnabled}
                    change={(on) => {
                      enableStyle(on);
                      setStyleModel("");
                    }}
                  />
                  {styleEnabled && (
                    <>
                      <small>
                        Generate styles sends the selected answer to local
                        Ollama on request. Set OLLAMA_NO_CLOUD=1.
                      </small>
                      <input
                        aria-label="Local answer style model"
                        placeholder="Ollama model"
                        value={styleModel}
                        onChange={(e) => setStyleModel(e.target.value.trim())}
                      />
                    </>
                  )}
                  {searchable && (
                    <>
                      <Switch
                        label="Ask GPT if no match"
                        on={gpt}
                        change={(on) => {
                          enableGpt(on);
                          changeKey("");
                        }}
                      />
                      <small>
                        Send unmatched Call and typed questions to OpenAI,
                        including WAV replay. Charges may apply. No audio or
                        history is sent.
                      </small>
                      {gpt && (
                        <input
                          aria-label="OpenAI API key"
                          placeholder="OpenAI API key · this session only"
                          type="password"
                          autoComplete="off"
                          value={apiKey}
                          onChange={(e) => changeKey(e.target.value)}
                        />
                      )}
                    </>
                  )}
                </Section>
              </>
            )}
            <Section
              {...groupProps}
              name="appearance"
              status={
                themes[theme as keyof typeof themes] + " · " + font + " px"
              }
            >
              <div className="line">
                Theme
                <Picker
                  label="Theme"
                  icon="display"
                  value={theme}
                  items={choices(themes)}
                  onChange={setTheme}
                />
              </div>
              <div className="line">
                Text size
                <Tool
                  icon="minus"
                  label="Decrease font"
                  disabled={font <= 13}
                  onClick={() => size(font - 1)}
                />
                {font} px
                <Tool
                  icon="plus"
                  label="Increase font"
                  disabled={font >= 32}
                  onClick={() => size(font + 1)}
                />
              </div>

              <Switch
                label="Always on top"
                on={pinned}
                change={(on) => {
                  invoke("pin", { on })
                    .then(() => pin(on))
                    .catch(report);
                }}
              />
            </Section>
          </div>
          <Shortcuts />
        </section>
      )}
      <div className="workspace" hidden={settings}>
        <nav aria-label="Interview views">
          <button aria-pressed={!tab} onClick={() => show(0)}>
            Live{" "}
            {tab && last && seen !== last.turnId + ":" + last.revision
              ? "●"
              : ""}
          </button>
          <button aria-pressed={!!tab} onClick={() => show(1)}>
            All Q&amp;A{" "}
            <span className="badge" aria-hidden="true">
              {matches.length}
            </span>
          </button>
          {active && (
            <small>
              {mode} · {source}
              {sessionGpt ? " · GPT" : ""}
            </small>
          )}
        </nav>{" "}
        {!active && (
          <div className="bar">
            <Picker
              label="Company, role or topic"
              icon="tag"
              value={cfg.tag}
              items={tags}
              onChange={selectTag}
              disabled={busy}
            />
            <Picker
              label="Interview language"
              icon="globe"
              value={cfg.language}
              items={choices(languages)}
              onChange={(language) => set({ ...cfg, language })}
              hint="Auto follows the interviewer’s language. Library originals stay unchanged. Russian translation needs a local model."
              disabled={busy}
            />
          </div>
        )}
        {!active && (
          <div className="inputs">
            <Picker
              label="Audio input"
              icon="audio"
              value={cfg.mode}
              compact={mode}
              items={choices({
                demo: "Demo · Synthetic audio",
                device: "Live session · Call + Mic",
                replay: "WAV replay",
              })}
              onChange={changeMode}
              disabled={busy || !info}
            />
            <Picker
              label="Library source"
              icon="book"
              items={choices(providers)}
              compact={source + (gpt && apiKey.trim() ? " · GPT" : "")}
              value={cfg.provider}
              onChange={changeProvider}
              disabled={busy || !info}
            />
          </div>
        )}
        {!active && (needsSetup || (!!tab && needsConsent)) && (
          <button
            className="notice"
            disabled={!info}
            onClick={() => {
              if (setup) {
                configure(setup.group, setup.target);
              } else {
                show(0);
                requestAnimationFrame(() =>
                  document
                    .querySelector<HTMLInputElement>(
                      ".permissions input:not(:checked)",
                    )
                    ?.focus(),
                );
              }
            }}
          >
            {reason} <Icon name="next" />
          </button>
        )}
        {!active && !!tab && !reason && (
          <button className="privacy" onClick={() => show(0)}>
            Review and start <Icon name="next" />
          </button>
        )}
        <section hidden={!!tab} className={"panel" + (!active ? " setup" : "")}>
          {!active ? (
            <>
              <div className="intro">
                <div className="readiness">
                  <h2>
                    {cfg.mode === "demo"
                      ? "Practice with sample questions"
                      : noSpeech
                        ? "Transcription is off"
                        : needsSetup
                          ? "Finish setup"
                          : "Ready to start"}
                  </h2>
                  <p>
                    {cfg.mode === "demo"
                      ? audioNotice
                      : !searchable
                        ? "Answer search is off."
                        : noSpeech
                          ? "Set up speech recognition for automatic answers, or type questions as you go."
                          : "Questions will appear here with suggested answers."}
                  </p>
                  {cfg.mode === "replay" && <small>{audioNotice}</small>}
                  {noSpeech &&
                    (info?.speech ? (
                      <button onClick={() => configure("speech", "#whisper")}>
                        Set up speech recognition →
                      </button>
                    ) : (
                      <small>
                        Speech recognition requires a build with Whisper.
                      </small>
                    ))}
                </div>
                <div className="permissions">
                  <div className="destination">
                    Save both tracks to{" "}
                    <button
                      title={cfg.root}
                      onClick={() => configure("audio", "#folder")}
                    >
                      <span>{cfg.root || "Choose a folder"}</span> ↗
                    </button>
                  </div>
                  {cfg.root && cfg.root !== preference("interviews", "") && (
                    <small>This folder may sync via iCloud or OneDrive.</small>
                  )}
                  {gpt && !!apiKey.trim() && (
                    <small>
                      <b>GPT enabled.</b> Unmatched questions can go to OpenAI
                      and incur charges.
                    </small>
                  )}
                  {cfg.mode === "device" && (
                    <label>
                      <input
                        type="checkbox"
                        checked={cfg.consent}
                        onChange={(e) =>
                          set({ ...cfg, consent: e.target.checked })
                        }
                      />{" "}
                      <span>
                        Everyone agrees to recording all system audio and my
                        mic. Assistance is allowed.
                      </span>
                    </label>
                  )}
                  {cfg.provider === "connected" && (
                    <label>
                      <input
                        type="checkbox"
                        checked={cfg.allow}
                        onChange={(e) =>
                          set({ ...cfg, allow: e.target.checked })
                        }
                      />{" "}
                      <span>
                        Send Call and typed questions to Memora, including
                        possible external embeddings.
                      </span>
                    </label>
                  )}
                </div>
              </div>
              {startButton}
            </>
          ) : (
            <>
              <div className="tile reader">
                <div className="sub">
                  <small title={cfg.tag}>
                    {tags.find((t) => t.value === cfg.tag)?.label} ·{" "}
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
                  onPointerDown={() => id && hold(id)}
                  onScroll={(e) => {
                    positions.current[positionKey] = e.currentTarget.scrollTop;
                  }}
                >
                  <h2>
                    {current?.text ?? (recording ? "Listening…" : s.status)}
                  </h2>
                  {answer ? (
                    <>
                      <div className="sub source">
                        <small>
                          {current?.suggestion
                            ? "GPT · " + current.language?.toUpperCase()
                            : current?.translated
                              ? "Translated"
                              : "Library"}
                        </small>
                        {current!.cards.length > 1 && (
                          <>
                            {index + 1} / {current!.cards.length}
                            <Tool
                              label="Previous match"
                              icon="prev"
                              disabled={!index}
                              onClick={() => move(-1)}
                            />
                            <Tool
                              label="Next match"
                              icon="next"
                              disabled={index + 1 === current!.cards.length}
                              onClick={() => move(1)}
                            />
                          </>
                        )}
                      </div>
                      {styled && (
                        <div
                          role="group"
                          aria-label="Answer style"
                          className="styles"
                        >
                          {generated && (
                            <button
                              aria-pressed={field === "original"}
                              onClick={() => chooseStyle("original")}
                            >
                              Original
                            </button>
                          )}
                          {fields.map((f, i) => (
                            <button
                              key={f}
                              title={"Shortcut " + (i + 1)}
                              aria-pressed={field === f}
                              onClick={() => chooseStyle(f)}
                            >
                              {["Simple", "Senior", "Example"][i]}
                            </button>
                          ))}
                        </div>
                      )}
                      {field === "example" && (
                        <small>
                          {current?.language === "ru"
                            ? "Гипотетический пример"
                            : "Hypothetical example"}
                        </small>
                      )}
                      {generated && field !== "original" && (
                        <small>
                          {field === "example" ? " · " : ""}Local rewrite
                        </small>
                      )}
                      <article>
                        {field === "original" ? card?.answer : answer[field]}
                      </article>
                      {card && !styled && styleModel && (
                        <>
                          <button
                            className="generate"
                            disabled={!recording || result?.pending}
                            onClick={generate}
                          >
                            {result?.pending
                              ? "Generating locally…"
                              : "Generate styles"}
                          </button>
                          {result?.error && <small>{result.error}</small>}
                        </>
                      )}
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
                <button
                  disabled={
                    !recording ||
                    (!question.trim() && s.turns.at(-1)?.result !== "Skipped")
                  }
                >
                  Ask ↵
                </button>
              </form>
            </>
          )}
        </section>
        <section className="panel" hidden={!tab}>
          <div className="search">
            <Icon name="search" />
            <input
              ref={find}
              type="search"
              aria-label="Search questions and answers"
              placeholder="Search questions and answers"
              value={filter}
              onChange={(e) => search(e.target.value)}
            />
            {filter ? (
              <Tool
                label="Clear search"
                icon="close"
                onClick={() => {
                  search("");
                  find.current?.focus();
                }}
              />
            ) : (
              <kbd>{navigator.platform.includes("Mac") ? "⌘" : "Ctrl+"}F</kbd>
            )}
          </div>
          <div className="library" data-testid="library">
            {matches.length ? (
              <div className="tile">
                {matches.map((c) => (
                  <details key={JSON.stringify([c.documentKey, c.blockKey])}>
                    <summary>
                      {c.question}
                      <Icon name="down" />
                    </summary>
                    <article>{c.answer || "Answer not prepared"}</article>
                  </details>
                ))}
              </div>
            ) : (
              <div className="tile blank">
                {filter
                  ? "No matching questions"
                  : cfg.provider === "off"
                    ? "Record only · No library"
                    : "No cards available"}
                {filter && (
                  <button onClick={() => search("")}>Show all results</button>
                )}
                {!active && cfg.tag && (
                  <button onClick={() => selectTag("")}>All topics</button>
                )}
                {!active && !filter && (
                  <button onClick={() => toggle(true)}>Choose a library</button>
                )}
              </div>
            )}
          </div>
        </section>
      </div>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
