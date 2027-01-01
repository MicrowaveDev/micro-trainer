import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useReview, ReviewResult, type Review } from "./review";
import { DraftAnswer, type Draft } from "./draft";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { Selection, type KeyAction, type LunaKey } from "./selection";
import { useKnowledge, type Pack } from "./knowledge";
import { useSuggestions } from "./suggestions";
import { useSpeech } from "./speech";
import "./style.css";
import "./settings.css";
import {
  Help,
  SettingsHelp,
  Section,
  Switch,
  Location,
  Shortcuts,
  type Group,
} from "./settings";
import { Icon, Picker, Tool, choices, elapsed } from "./controls";
import { interviewTag, topicMenu, type Catalog, type Entry } from "./topics";
type Loaded = { id: string; cards: Card[]; search: boolean };
const refreshError = "Cannot refresh the interview. Reload in Settings.";
const termsVersion = "1";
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
function hasPreparedVariant(card: Formulations) {
  return !!(card.senior?.trim() || card.example?.trim());
}
type Card = Formulations & {
  translations?: Partial<
    Record<Field, string | { pending?: number; error?: number }>
  >;
  documentKey: string;
  blockKey: string;
  question: string;
  tags: string[];
};
function cardKey(card: Card) {
  return JSON.stringify([card.documentKey, card.blockKey]);
}
function matchLabel(card: Card, cards: Card[]) {
  const peers = cards.filter((other) => other.question === card.question);
  if (peers.length === 1) return card.question;
  const tag = card.tags.find(
    (t) =>
      t.length <= 24 &&
      peers.every((other) => other === card || !other.tags.includes(t)),
  );
  return (
    card.question + " · " + (tag ?? card.documentKey + "/" + card.blockKey)
  );
}
type Turn = {
  prefix?: boolean;
  previewId?: string;
  luna?: { status: string; card?: Card } & Partial<Draft>;
  suggestion?: Formulations;
  language?: string;
  translateAnswers?: boolean;
  turnId: string;
  revision: number;
  text: string;
  result: string;
  cards: Card[];
  endMs: number;
};
type Snapshot = {
  review?: Review;
  recognition?: { status: string; cause?: string };
  repair?: string;
  liveId?: string | null;
  earlyWarning?: string;
  timingNotice?: string;
  speechBackend?: string;
  sessionId: string;
  sequence: number;
  status: string;
  levels: number[];
  elapsedMs: number;
  turns: Turn[];
  path: string;
  error?: string;
};
type Interview = {
  label: string;
  catalog?: Catalog;
  selected?: string;
  topic?: string;
  saveOnSelection?: boolean;
  saved: boolean;
  stale: boolean;
  error?: string;
  revision: string;
  cards?: Card[];
};
type FolderRequest =
  | {
      action:
        "open" | "standard" | "choose" | "refresh" | "disconnect" | "leave";
    }
  | { action: "select"; key: string; tag: string; token: string }
  | { action: "remember"; enabled: boolean };
function folderRequest(request: FolderRequest) {
  return invoke<Interview | null | { cancelled: true }>("interview_folder", {
    request,
  });
}
function cardCount(count: number) {
  return count === 1 ? "1 card" : count + " cards";
}
function defaultTag(folder?: Interview | null) {
  const tag = folder?.topic;
  if (
    tag === "" ||
    (tag && folder?.cards?.some((card) => card.tags.includes(tag)))
  )
    return tag;
  return interviewTag(folder?.cards?.[0]?.tags ?? []);
}
type Init = {
  knowledge?: Pack;
  folderSupported?: boolean;
  folder?: Interview;
  earlyAvailable?: boolean;
  lunaKey?: LunaKey;
  demo?: boolean;
  probe?: string;
  measureView?: boolean;
  provider?: string;
  root: string | null;
  oldHome?: string | null;
  legacyRoot?: string | null;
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
  device: "Listen to the call",
  typed: "Type questions",
  demo: "Demo · Synthetic audio",
  replay: "WAV replay",
};
const providers = {
  fixture: "Sample library",
  import: "Local JSON",
  folder: "Interview folder",
  browse: "Memora · browse only",
  connected: "Memora · search",
  direct: "Ask GPT directly",
  off: "Record only",
};
function App() {
  const settingsOpener = useRef<HTMLElement | null>(null);
  const [open, expand] = useState<Group | null>(null);
  const [translation, translate] = useState(false);
  const [styleEnabled, enableStyle] = useState(false);
  const [libraryState, setLibraryState] = useState<
    "idle" | "loading" | "error"
  >("idle");
  const [folder, setFolder] = useState<Interview | null>(null);
  const [standard, offerStandard] = useState(false);
  const [useStale, allowStale] = useState(false);
  const changing = useRef(false);
  const focusRead = useRef<Promise<void> | null>(null);
  const library = useRef<HTMLDivElement>(null);
  const anchor = useRef<{ row: HTMLElement; top: number } | null>(null);
  const explicitTopic = useRef(false);
  const review = useReview();
  const [refreshing, refresh] = useState(false);
  const [sessionGpt, setSessionGpt] = useState(false);
  const [gpt, enableGpt] = useState(false),
    [apiKey, changeKey] = useState("");
  const [info, setInfo] = useState<Init>(),
    [preferences, set] = useState({
      language: Object.hasOwn(languages, preference("language", ""))
        ? preference("language", "")
        : "auto",
      translator: "",
      root: "",
      mode: "device",
      provider: "fixture",
      timing: "automatic",
      model: "",
      silero: "",
      replay: "",
      mic: "",
      tag: "",
    });
  const [manual, prepare] = useState(false);
  const [trialId, markTrial] = useState("");
  const speech = useSpeech((files) => {
    set((c) => ({ ...c, ...files }));
    if (!files.model) prepare(false);
  });
  const [s, update] = useState(empty),
    [error, fail] = useState(""),
    [settings, toggle] = useState(false),
    [waiting, wait] = useState(false);
  const trial =
    !!trialId &&
    trialId === s.sessionId &&
    ["Preparing", "Typing"].includes(s.status);
  const cfg = trial
    ? {
        ...preferences,
        mode: "typed",
        provider: "fixture",
        language: "en",
        tag: "",
      }
    : preferences;
  const typed = cfg.mode === "typed",
    direct = cfg.provider === "direct",
    localFolder = cfg.provider === "folder";
  useEffect(() => {
    if (
      s.status === "Failed" &&
      speech.managed(cfg) &&
      s.error?.includes("Speech files")
    ) {
      void speech.restore();
      update(empty);
    }
  }, [s.status]);
  const termsDialog = useRef<HTMLDialogElement>(null);
  const [accepted, setAccepted] = useState(
    () => preference("termsVersion", "") === termsVersion,
  );
  const [storageNotice, setStorageNotice] = useState("");
  function acceptTerms(accept: boolean) {
    setAccepted(accept);
    setStorageNotice("");
    try {
      if (accept) localStorage.setItem("termsVersion", termsVersion);
      else localStorage.removeItem("termsVersion");
    } catch {
      setStorageNotice(
        accept
          ? "Storage unavailable. Accepted until the app closes."
          : "Could not update storage. Check acceptance when you reopen the app.",
      );
    }
  }
  const [remote, setRemote] = useState<Loaded>(),
    [imported, setImported] = useState<Loaded>(),
    [catalog, setCatalog] = useState<Catalog>(),
    [catalogError, setCatalogError] = useState(""),
    catalogEpoch = useRef(0),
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
    [variants, pick] = useState<Record<string, string>>({}),
    [styles, selectStyle] = useState<Record<string, Selection>>({}),
    [seen, read] = useState("");
  const find = useRef<HTMLInputElement>(null);
  const cardFile = useRef<HTMLInputElement>(null);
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
    save("language", preferences.language);
    return () => system.removeEventListener("change", applyTheme);
  }, [theme, font, preferences.language]);
  const live = useRef<HTMLDivElement>(null),
    positions = useRef<Record<string, number>>({}),
    auth = useRef<HTMLFormElement>(null);
  const active = ["Recording", "Typing", "Preparing", "Finalizing"].includes(
      s.status,
    ),
    recording = s.status === "Recording" || s.status === "Typing";
  const loadedSource =
    cfg.provider === "import"
      ? imported
      : cfg.provider === "browse" ||
          (cfg.provider === "connected" && remote?.search)
        ? remote
        : undefined;
  const cards =
    cfg.provider === "fixture"
      ? info?.cards
      : direct || cfg.provider === "off"
        ? []
        : localFolder
          ? folder?.cards
          : loadedSource?.cards;
  const suggestions = useSuggestions(
    !!info?.earlyAvailable &&
      !active &&
      ((settings && open === "speech") ||
        ((cfg.provider === "import" || localFolder) &&
          (!!cards || (settings && open === "suggestions")))),
  );
  const busy = waiting || suggestions.busy;
  const localLibrary = localFolder || cfg.provider === "import";
  const showSelection = !!(info?.earlyAvailable && localLibrary);
  const [selection, setSelection] = useState(() => {
    try {
      return localStorage.getItem("cardSelection") ?? "automatic";
    } catch {
      return "local";
    }
  });
  const credential = info?.lunaKey;
  const preferLuna =
    selection === "assisted" ||
    (selection === "automatic" &&
      !!credential &&
      (credential.available || credential.source === "keychain"));
  const configured = !!(credential?.available && suggestions.path);
  function selectionBlocker() {
    if (!showSelection) return "Choose a local library";
    if (!typed && cfg.mode !== "device") return "Use typing or Call";
    if (localFolder && folder?.stale) return "Reload interview";
    if (!(localFolder ? folder?.revision : loadedSource?.id))
      return "Load cards";
    if (
      !cards?.some(
        (c) => c.answer.trim() && (!cfg.tag || c.tags.includes(cfg.tag)),
      )
    )
      return "Choose a topic with answers";
    if (translation || cfg.translator || styleEnabled || gpt)
      return "Turn off Answer tools";
    return "";
  }
  const blocker = selectionBlocker();
  const lunaSupported = !blocker;
  const lunaEnabled = lunaSupported && preferLuna && configured;
  const checkingLuna =
    !active &&
    lunaSupported &&
    preferLuna &&
    credential?.available !== false &&
    (suggestions.checking ||
      (!!suggestions.path && credential?.available === null));
  function selectionReadiness() {
    const target = "#suggestions button[aria-pressed=true]";
    if (!preferLuna) return { status: "Local", target };
    if (blocker) return { status: "Local only · " + blocker, target };
    if (checkingLuna) return { status: "Checking…", target };
    if (lunaEnabled) return { status: "Local + AI-assisted", target };

    const pack =
      suggestions.path || suggestions.checking
        ? ""
        : suggestions.damaged
          ? "Check search files"
          : "Set up search";
    if (!credential || credential.available === false) {
      const missing = !credential || credential.source === "none";
      const retry = credential?.source === "keychain";
      const key = missing ? "Add key" : "Key unavailable";
      return {
        status: ["Local", key, pack].filter(Boolean).join(" · "),
        target: missing
          ? "#luna-input"
          : retry
            ? '[data-testid="retry-key"]'
            : '[data-testid="replace-key"]',
      };
    }
    if (pack)
      return {
        status: "Local · " + pack,
        target: "#suggestion-setup > summary",
      };
    return { status: "Checking…", target };
  }
  const { status: selectionStatus, target: selectionTarget } =
    selectionReadiness();
  function chooseSelection(value: string) {
    setSelection(value);
    try {
      localStorage.setItem("cardSelection", value);
    } catch {
      setStorageNotice(
        "Card selection applies until close. Storage unavailable.",
      );
    }
  }
  // Keep the pending check alive across Local, Start and Stop. A newer
  // credential descriptor (save/remove) supersedes even a late IPC reply.
  const lastKeyCheck = useRef<LunaKey | undefined>(undefined);
  function checkKey(key: LunaKey, action: "check" | "retry") {
    if (lastKeyCheck.current === key) return;
    lastKeyCheck.current = key;
    invoke<LunaKey>("luna_key", { action })
      .catch(() => ({ ...key, available: false }))
      .then((lunaKey) => {
        setInfo((old) => (old?.lunaKey === key ? { ...old, lunaKey } : old));
      });
  }
  useEffect(() => {
    if (
      preferLuna &&
      credential?.source === "keychain" &&
      credential.available === null
    )
      checkKey(credential, "check");
  }, [credential, preferLuna]);

  function retryKeychain() {
    if (
      busy ||
      active ||
      changing.current ||
      credential?.source !== "keychain" ||
      credential.available !== false
    )
      return;
    const pending = { ...credential, available: null };
    setInfo((old) =>
      old?.lunaKey === credential ? { ...old, lunaKey: pending } : old,
    );
    checkKey(pending, "retry");
  }

  async function updateKey(action: KeyAction, value?: string) {
    if (busy || active || changing.current) return false;
    changing.current = true;
    wait(true);
    try {
      const result =
        action === "file"
          ? await invoke<LunaKey | null>("luna_file")
          : await invoke<LunaKey>("luna_key", { action, value });
      if (!result) return false;
      setInfo((old) => old && { ...old, lunaKey: result });
      chooseSelection(action === "remove" ? "local" : "assisted");
      return true;
    } catch (reason) {
      if (reason === "keyRemovedPreferenceFailed") {
        setInfo(
          (old) =>
            old && {
              ...old,
              lunaKey: { source: "keychain", available: false },
            },
        );
      }
      throw reason;
    } finally {
      changing.current = false;
      wait(false);
    }
  }
  const [sources, setSources] = useState<Record<string, "local" | "assisted">>(
    {},
  );
  const [viewed, markViewed] = useState<Record<string, boolean>>({});
  const turns = s.turns.filter((t) => t.result !== "Skipped"),
    last =
      s.liveId === undefined
        ? turns.filter((t) => t.prefix === undefined).at(-1)
        : turns.find((t) => t.turnId === s.liveId),
    current = turns.find((t) => t.turnId === held) ?? last;
  // A confirmed preview keeps its local match, style and scroll. Transfer
  // a held reader only on confirmation, never on a later history visit.
  const confirmedPreview = (t?: Turn) => {
    if (!t?.previewId || !t.cards[0]) return;
    const preview = turns.find((p) => p.turnId === t.previewId && p.prefix);
    return preview?.cards[0] &&
      cardKey(preview.cards[0]) === cardKey(t.cards[0])
      ? preview
      : undefined;
  };
  const confirmation = confirmedPreview(last);
  useLayoutEffect(() => {
    if (confirmation && held === confirmation.turnId && last) hold(last.turnId);
  }, [last?.turnId, last?.revision, confirmation?.turnId]);
  const preview = confirmedPreview(current);
  const id = current?.turnId ?? "",
    identity = JSON.stringify([s.sessionId, id, current?.revision]),
    luna = current?.luna,
    draft =
      luna?.status === "Generated" && luna.claims && luna.sources
        ? { claims: luna.claims, sources: luna.sources }
        : undefined,
    available = !!(luna?.card || draft),
    automatic = !!(
      available &&
      !current?.cards.length &&
      !current?.suggestion &&
      !current?.prefix &&
      current?.result === "No match" &&
      !held &&
      !tab &&
      !settings
    ),
    assisted =
      !!luna &&
      (sources[identity] ?? (automatic ? "assisted" : "local")) === "assisted",
    turnKey = JSON.stringify([
      preview && !assisted
        ? JSON.stringify([s.sessionId, preview.turnId, preview.revision])
        : identity,
      assisted,
    ]),
    ranked = assisted
      ? luna?.card
        ? [luna.card]
        : []
      : current?.suggestion
        ? []
        : (current?.cards.slice(0, 3) ?? []),
    index = Math.max(
      0,
      ranked.findIndex((c) => cardKey(c) === variants[turnKey]),
    ),
    card = ranked[index];
  useLayoutEffect(() => {
    if (automatic && !sources[identity])
      setSources((old) => ({ ...old, [identity]: "assisted" }));
  }, [automatic, identity, sources]);
  const different = !!(
    available &&
    !assisted &&
    !viewed[identity] &&
    (draft || !card || (luna?.card && cardKey(luna.card) !== cardKey(card)))
  );
  function chooseSource(next: "local" | "assisted") {
    if (live.current && !live.current.querySelector(".draft aside"))
      positions.current[positionKey] = live.current.scrollTop;
    setSources((old) => ({ ...old, [identity]: next }));
  }
  // Remember even the initial selection across a reordered snapshot.
  const selected = card && cardKey(card);
  useLayoutEffect(() => {
    if (selected && variants[turnKey] !== selected)
      pick((old) => ({ ...old, [turnKey]: selected }));
  }, [selected, turnKey, variants]);
  const reveal = useRef<string | null>(null);
  const [styleModel, setStyleModel] = useState("");
  const [local, setLocal] = useState<Record<string, LocalResult>>({});
  const generation = useRef(0);
  useEffect(() => {
    if (!active) {
      type("");
      generation.current++;
      setLocal({});
    }
  }, [active]);
  const answerKey = JSON.stringify([turnKey, selected]);
  const result = local[answerKey];
  const generated = result?.value;
  const showingDraft = assisted && !!draft;
  const answer = assisted ? card : (current?.suggestion ?? generated ?? card);
  const styled = hasStyles(answer);
  const styleKey = generated ? answerKey : turnKey;
  const field: Selection = generated
    ? (styles[styleKey] ?? "original")
    : styled
      ? (styles[styleKey] ?? "answer")
      : "answer";
  const [stopping, setStopping] = useState(false);
  const [versions, setVersions] = useState<Record<string, boolean>>({});
  const rewriting = !!generated && field !== "original";
  const sourceField = field === "original" ? "answer" : field;
  const translating = !!(
    !assisted &&
    current?.translateAnswers &&
    card &&
    !rewriting
  );
  const translationKey = JSON.stringify([
    answerKey,
    sourceField,
    current?.language,
  ]);
  const cached = translating ? card.translations?.[sourceField] : undefined;
  const ready = typeof cached === "string";
  const attempt = !ready && cached?.error;
  const [retrying, setRetrying] = useState("");
  const retryKey = JSON.stringify([translationKey, attempt]);
  const displayEvent = {
    ...(assisted ? { assisted: true } : {}),
    turnId: id,
    revision: current?.revision,
    index,
    documentKey: card?.documentKey,
    blockKey: card?.blockKey,
    field: generated ? "answer" : field,
  };
  function retryTranslation() {
    if (!recording || stopping || !attempt || retryKey === retrying) return;
    hold(id);
    setRetrying(retryKey);
    void invoke("control", {
      session: s.sessionId,
      action: "retryTranslation",
      data: { ...displayEvent, attempt },
    }).catch((e) => {
      setRetrying("");
      report(e);
    });
  }
  const translated = ready && versions[translationKey] === true;
  const displayed = translated
    ? cached
    : field === "original"
      ? card?.answer
      : answer?.[field];
  // Once read or selected, a field stays on its current version until explicitly switched.
  useLayoutEffect(() => {
    if (
      !translating ||
      settings ||
      tab ||
      !recording ||
      stopping ||
      versions[translationKey] !== undefined
    )
      return;
    if (held || ready)
      setVersions((old) => ({
        ...old,
        [translationKey]: ready && !held,
      }));
  }, [
    translating,
    recording,
    stopping,
    versions,
    translationKey,
    held,
    settings,
    tab,
    ready,
  ]);
  // Keep the original reading position when a local result arrives.
  const positionKey = JSON.stringify([
    answerKey,
    showingDraft,
    translated,
    generated && field === "original"
      ? "answer"
      : generated
        ? "local-" + field
        : field,
  ]);
  function chooseStyle(next: Selection) {
    if (live.current) positions.current[positionKey] = live.current.scrollTop;
    hold(id);
    selectStyle({ ...styles, [styleKey]: next });
  }
  async function generate() {
    if (
      !card ||
      hasPreparedVariant(card) ||
      !recording ||
      result?.pending ||
      !styleModel
    )
      return;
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
        text: displayed,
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
  // The Start reply identifies a worker. Only a recording checkpoint confirms
  // its archive. Short sessions can finish between consecutive snapshots.
  const pendingArchive = useRef<{ sessionId: string; root: string } | null>(
    null,
  );
  useEffect(() => {
    const pending = pendingArchive.current;
    if (!pending || pending.sessionId !== s.sessionId) return;
    if (s.path && ["Recording", "Saved", "Partial"].includes(s.status)) {
      save("recordingRootV2", pending.root);
      pendingArchive.current = null;
    } else if (["Failed", "Idle"].includes(s.status))
      pendingArchive.current = null;
  }, [s.sessionId, s.status, s.path]);
  async function recovery(root: string, currentRoot = root) {
    if (!root) return;
    const found = await invoke<string[][]>("recover", { root, currentRoot });
    if (found.length) fail(found.map(([p, r]) => r + " · " + p).join("\n"));
  }
  useEffect(() => {
    invoke<Init>("init")
      .then((v) => {
        const { folder: restored, knowledge: savedPack, ...init } = v;
        knowledge.restore(savedPack);
        const approved = !v.demo && restored && savedPack?.permission;
        if (approved || restored?.topic != null) explicitTopic.current = true;
        setInfo(init);
        if (v.probe) {
          (v.provider === "import" ? setImported : setRemote)({
            cards: v.cards,
            id: "",
            search: true,
          });
          set((c) => ({
            ...c,
            root: v.root ?? "",
            mode: "replay",
            provider: v.provider!,
            model: "synthetic",
          }));
          update({ ...empty, status: "Preparing", sessionId: v.probe });
          return;
        }
        // Old builds persisted the default as if it were a custom choice.
        const current = preference("recordingRootV2", "");
        const saved = preference("recordingRoot", "");
        const previous = current || saved || preference("interviews", "");
        const migrate =
          !current &&
          (previous === v.oldHome || (!saved && previous === v.legacyRoot));
        const root = (migrate ? "" : previous) || v.root || "";
        set((c) => ({
          ...c,
          root,
          mode: v.demo ? "demo" : approved ? approved.mode : "device",
          provider: restored ? "folder" : "fixture",
          tag: approved
            ? approved.tag
            : restored
              ? defaultTag(restored)
              : restoredTag(v.cards),
        }));
        if (restored) {
          setFolder(restored);
          setCatalog(restored.catalog ?? undefined);
        }
        if (v.speech) void speech.restore();
        // Keep recovering the last recording location until a new Start succeeds.
        return recovery(previous || root, root);
      })
      .catch(report);
  }, []);
  useEffect(() => {
    if (!active && s.repair !== "Running") return;
    let pending = false,
      dead = false;
    const timer = setInterval(async () => {
      if (pending) return;
      pending = true;
      try {
        const v = await invoke<Snapshot>("snapshot");
        if (!dead && v)
          update((old) => {
            if (stopping && (v.status === "Recording" || v.status === "Typing"))
              return old;
            if (old.sessionId !== v.sessionId || v.sequence <= old.sequence)
              return old;
            // A late worker result must not roll a corrected turn back.
            const previous = new Map(old.turns.map((t) => [t.turnId, t]));
            return {
              ...v,
              turns: v.turns.map((t) => {
                const prior = previous.get(t.turnId);
                return prior && prior.revision > t.revision ? prior : t;
              }),
            };
          });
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
  }, [active, s.sessionId, stopping, s.repair]);
  useEffect(() => {
    if (!settings && !tab && last) read(last.turnId + ":" + last.revision);
  }, [settings, tab, last?.turnId, last?.revision]);
  useLayoutEffect(() => {
    if (settings || tab) return;
    const reader = live.current;
    const heading = reader?.querySelector<HTMLButtonElement>(
      '.match[aria-expanded="true"]',
    );
    const switched = reveal.current === answerKey;
    const saved = positions.current[positionKey];
    if (reader && heading && (switched || (index > 0 && saved === undefined))) {
      // A new style on a lower row starts at its answer, not the top of Live.
      if (switched) heading.focus({ preventScroll: true });
      reader.scrollTop +=
        heading.getBoundingClientRect().top -
        reader.getBoundingClientRect().top;
      positions.current[positionKey] = reader.scrollTop;
    } else if (reader) {
      reader.scrollTop = saved ?? 0;
      // Leave as much of a long prompt visible as one line of the answer allows.
      const article = reader.querySelector("article");
      if (
        (heading || s.liveId !== undefined || luna) &&
        article &&
        saved === undefined
      ) {
        const bounds = reader.getBoundingClientRect();
        const firstLine =
          article.getBoundingClientRect().top +
          parseFloat(getComputedStyle(article).lineHeight);
        if (firstLine > bounds.bottom)
          reader.scrollTop = Math.min(
            Math.ceil(firstLine - bounds.bottom),
            (heading ?? article).getBoundingClientRect().top - bounds.top,
          );
      }
    }
    reveal.current = null;
  }, [settings, positionKey, index, tab, recording, stopping, displayed]);
  useLayoutEffect(() => {
    if (settings || tab) return;
    const reader = live.current;
    const early = s.liveId !== undefined;
    // Pinning cancels pending frames without restoring scroll a second time.
    function view() {
      const article = reader?.querySelector("article");
      const bounds = reader?.getBoundingClientRect();
      const rect = article?.getBoundingClientRect();
      const line = article && parseFloat(getComputedStyle(article).lineHeight);
      return {
        visible: document.visibilityState === "visible",
        focused: document.hasFocus(),
        following: !held,
        firstLine: !!(
          rect &&
          bounds &&
          line &&
          rect.width &&
          rect.top >= Math.max(0, bounds.top) &&
          rect.top + line <= Math.min(innerHeight, bounds.bottom)
        ),
      };
    }
    const observe = () =>
      void control("probeView", {
        ...displayEvent,
        ...view(),
        hasCard: !!card,
      });
    const measuring = info?.measureView && recording;
    if (measuring) {
      observe();
      document.addEventListener("visibilitychange", observe);
    }
    const cleanup = () => {
      if (measuring) document.removeEventListener("visibilitychange", observe);
    };
    if (recording && !stopping && !tab && (card || showingDraft)) {
      let frame = 0;
      const schedule = () => {
        cancelAnimationFrame(frame);
        frame = requestAnimationFrame(() => {
          frame = requestAnimationFrame(() => {
            const observation = early || measuring || luna ? view() : undefined;
            if (
              (early || luna) &&
              (!observation?.visible || !observation.firstLine)
            )
              return;
            reader?.removeEventListener("scroll", schedule);
            if (assisted)
              markViewed((old) =>
                old[identity] ? old : { ...old, [identity]: true },
              );
            if (showingDraft && observation) {
              void control("generatedShown", {
                turnId: id,
                revision: current?.revision,
                visible: observation.visible,
                firstLine: observation.firstLine,
                following: observation.following,
              });
              return;
            }
            void control("shown", {
              ...displayEvent,
              ...observation,
              translated,
              ...(rewriting ? { rewrite: displayed } : {}),
            });
          });
        });
      };
      schedule();
      if (early || luna)
        document.addEventListener("visibilitychange", schedule);
      if (luna) reader?.addEventListener("scroll", schedule);
      return () => {
        cleanup();
        cancelAnimationFrame(frame);
        document.removeEventListener("visibilitychange", schedule);
        reader?.removeEventListener("scroll", schedule);
      };
    }
    return cleanup;
  }, [
    settings,
    positionKey,
    index,
    tab,
    recording,
    stopping,
    displayed,
    identity,
    s.liveId !== undefined,
    (s.liveId !== undefined || showingDraft) && !!held,
  ]);
  function chooseMatch(next: number) {
    const target = ranked[next];
    if (!target) return;
    hold(id);
    if (next === index) return;
    const key = cardKey(target);
    reveal.current = JSON.stringify([turnKey, key]);
    pick({ ...variants, [turnKey]: key });
  }
  function ask() {
    if (
      !recording ||
      (!question.trim() && (direct || s.turns.at(-1)?.result !== "Skipped"))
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
        busy ||
        e.defaultPrevented ||
        e.isComposing ||
        document.querySelector("dialog[open]")
      )
        return;
      if (settings) {
        if (e.key === "Escape" && !busy && !speech.downloading) closeSettings();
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
      if (!recording || tab) return;
      if (!current) {
        if (e.altKey && e.key === "ArrowUp" && turns.length) {
          hold(turns.at(-1)!.turnId);
          e.preventDefault();
        }
        return;
      }
      if (styled && !mod && !e.altKey && ["1", "2", "3"].includes(e.key)) {
        chooseStyle(fields[Number(e.key) - 1]);
        e.preventDefault();
        return;
      }
      const d = ["ArrowLeft", "ArrowUp"].includes(e.key) ? -1 : 1;
      if (["ArrowLeft", "ArrowRight"].includes(e.key) && current.cards.length)
        chooseMatch(index + d);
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
  // Refresh changes the native revision. Let foreground commands take priority,
  // but drain the pending read before asking Rust to change it again.
  async function foregroundFolder(request: FolderRequest) {
    if (focusRead.current) await focusRead.current;
    return folderRequest(request);
  }

  const focusTarget = React.useEffectEvent(() =>
    localFolder &&
    folder?.label &&
    s.status === "Idle" &&
    !settings &&
    !busy &&
    !changing.current &&
    !document.querySelector("dialog[open]")
      ? folder.selected
      : undefined,
  );
  const receiveRefresh = React.useEffectEvent((next: Interview | null) => {
    if (!next || next.selected !== folder?.selected) {
      report(refreshError);
      return;
    }
    fail((message) => (message === refreshError ? "" : message));
    const list = library.current;
    if (list && list.scrollTop && list.clientHeight) {
      const top = list.getBoundingClientRect().top;
      const row = Array.from(list.querySelectorAll("details")).find(
        (item) => item.getBoundingClientRect().bottom > top,
      );
      if (row) anchor.current = { row, top: row.getBoundingClientRect().top };
    }
    applyFolder(next, true);
  });
  useLayoutEffect(() => {
    const saved = anchor.current;
    anchor.current = null;
    if (saved?.row.isConnected && library.current?.clientHeight)
      library.current.scrollTop +=
        saved.row.getBoundingClientRect().top - saved.top;
  }, [folder]);
  useEffect(() => {
    let returning = document.hasFocus();
    let repeat = false;
    function blur() {
      returning = true;
    }
    async function refreshSelection(selected: string) {
      try {
        do {
          repeat = false;
          const next = await folderRequest({ action: "refresh" }).catch(
            () => null,
          );
          if (focusTarget() !== selected) return;
          if (!repeat)
            receiveRefresh(next && "cancelled" in next ? null : next);
        } while (repeat);
      } finally {
        focusRead.current = null;
      }
    }
    function focus() {
      const selected = returning && focusTarget();
      returning = true;
      if (!selected) return;
      allowStale(false);
      if (focusRead.current) repeat = true;
      else focusRead.current = refreshSelection(selected);
    }
    window.addEventListener("blur", blur);
    window.addEventListener("focus", focus);
    return () => {
      window.removeEventListener("blur", blur);
      window.removeEventListener("focus", focus);
    };
  }, []);
  async function start(trial = false) {
    if (
      !accepted ||
      busy ||
      active ||
      changing.current ||
      (!trial && checkingLuna)
    )
      return;
    catalogEpoch.current++;
    changing.current = true;
    const textOnly = trial || typed;
    const useKey = !trial && gpt;
    const authorized = !trial && lunaEnabled;
    const mode = trial ? "typed" : cfg.mode;
    wait(true);
    fail("");
    try {
      let reviewed = folder;
      const approvedStale = useStale && !focusRead.current;
      if (localFolder) {
        const next = await foregroundFolder({ action: "refresh" });
        if (!next || "cancelled" in next)
          throw new Error("Reload your interview.");
        const changed =
          next.selected !== folder?.selected ||
          JSON.stringify(next.cards) !== JSON.stringify(cards);
        reviewed = next;
        applyFolder(next);
        if (
          (next.stale && !approvedStale) ||
          !next.cards ||
          changed ||
          next.stale !== folder?.stale
        ) {
          if (!next.error)
            fail("Interview updated. Check the topic and start again.");
          configure("library", "#library .pick");
          return;
        }
      }
      const sessionId = await invoke<string>("start", {
        options: {
          ...cfg,
          review:
            review.enabled &&
            !trial &&
            ["typed", "device"].includes(mode) &&
            ["import", "folder"].includes(cfg.provider),
          libraryId: loadedSource?.id,
          ...(localFolder
            ? { revision: reviewed?.revision, stale: approvedStale }
            : {}),
          timing: trial ? "afterSpeech" : cfg.timing,
          assistance: !trial && (translation || styleEnabled),
          managedPack:
            !trial && (canSuggest || authorized) && suggestions.managed,
          earlyPack:
            !trial && (canSuggest || authorized) ? suggestions.path : "",
          ...(authorized
            ? {
                ...(knowledge.token ? { knowledge: knowledge.token } : {}),
                luna: {
                  provider: cfg.provider,
                  revision: localFolder ? reviewed?.revision : loadedSource?.id,
                  tag: cfg.tag,
                  mode,
                },
              }
            : {}),
          mode,
          ...(textOnly ? { root: "", replay: "" } : {}),
          consent: !trial && mode === "device",
          allow: !trial && cfg.provider === "connected",
          ...(trial ? { provider: "fixture", language: "en", tag: "" } : {}),
          model: textOnly ? "" : cfg.model.trim(),
          managedSpeech: !textOnly && speech.managed(cfg),
          silero: textOnly ? "" : cfg.silero.trim(),
          mic: textOnly ? null : cfg.mic || null,
          translator: direct || trial ? "" : cfg.translator,
          gpt: useKey && !direct,
          directConsent: useKey && direct,
          key: useKey ? apiKey : "",
        },
      });
      pendingArchive.current = textOnly ? null : { sessionId, root: cfg.root };
      setSessionGpt(useKey && !direct);
      enableGpt(false);
      changeKey("");
      update({ ...empty, status: "Preparing", sessionId });

      hold("");
      setStopping(false);
      setSources({});
      markViewed({});
      setVersions({});
      pick({});
      selectStyle({});
      positions.current = {};
      show(0);
      read("");
      type(trial ? (info?.cards[0]?.question ?? "") : "");
      markTrial(trial ? sessionId : "");

      if (textOnly)
        requestAnimationFrame(() =>
          document.querySelector<HTMLInputElement>(".ask input")?.select(),
        );
    } catch (e) {
      knowledge.failedStart(String(e));
      if (String(e).startsWith("Search setup changed."))
        suggestions.invalidate(String(e));
      report(e);
      enableGpt(false);
      changeKey("");
    } finally {
      changing.current = false;
      wait(false);
    }
  }
  async function load(file: File | null) {
    if (
      changing.current ||
      busy ||
      active ||
      !!file !== (cfg.provider === "import")
    )
      return;
    changing.current = true;
    catalogEpoch.current++;
    const values = new FormData(file ? undefined : (auth.current ?? undefined));
    wait(true);
    fail("");
    if (!file) {
      setRemote(undefined);
      resetSource();
      set((c) => ({ ...c, tag: "" }));
      search("");
    }
    setLibraryState("loading");
    try {
      const library = await invoke<Loaded>("load", {
        origin: values.get("origin") || "",
        password: values.get("password") || "",
        token: values.get("token") || "",
        import: file ? await file.text() : null,
      });
      (file ? setImported : setRemote)(library);
      resetSource();
      set((c) => ({ ...c, tag: "" }));
    } catch (e) {
      setLibraryState("error");
      if (file)
        fail(
          (cards
            ? "Replacement failed. Current cards kept. "
            : "Import failed. ") +
            (e instanceof DOMException
              ? "Could not read the file."
              : String(e)),
        );
      else report(e);
    } finally {
      wait(false);
      changing.current = false;
      auth.current?.reset();
    }
  }
  const source = localFolder
    ? "Interview"
    : providers[cfg.provider as keyof typeof providers];
  const memora = cfg.provider === "connected" || cfg.provider === "browse";
  const menu = React.useMemo(() => {
    const sources = [
      {
        provider: "fixture",
        name: "Sample",
        id: "sample",
        cards: info?.cards ?? [],
      },
    ];
    if (imported)
      sources.push({ provider: "import", name: "Local JSON", ...imported });
    if (remote && loadedSource !== remote)
      sources.push({
        provider: "browse",
        name: "Memora · browse only",
        ...remote,
      });
    const id = localFolder
      ? (folder?.revision ?? "")
      : (loadedSource?.id ?? "sample");
    return topicMenu(
      { provider: cfg.provider, name: source, id, cards: cards ?? [] },
      sources,
      catalog,
      folder?.selected,
      cfg.tag,
    );
  }, [
    info,
    imported,
    remote,
    localFolder,
    folder,
    loadedSource,
    cfg.provider,
    source,
    cards,
    cfg.tag,
    catalog,
  ]);
  const currentTopic = menu.rows.find(
    (t) => t.value === menu.selectedKey(cfg.tag),
  );
  const selectedTopic = currentTopic?.label;
  const knowledge = useKnowledge(
    accepted && (lunaEnabled || checkingLuna)
      ? {
          provider: cfg.provider,
          mode: cfg.mode,
          revision: (localFolder ? folder?.revision : loadedSource?.id)!,
          tag: cfg.tag,
        }
      : undefined,
    [
      localFolder
        ? (currentTopic?.detail ?? "Interview")
        : "Current JSON library",
      selectedTopic,
    ]
      .filter(Boolean)
      .join(" · "),
    busy,
    wait,
    !!(localFolder && folder?.saved),
    checkingLuna,
    fail,
  );
  const matches = React.useMemo(
    () =>
      cards?.filter(
        (c) =>
          (!cfg.tag || c.tags.includes(cfg.tag)) &&
          [c.question, c.answer, c.senior, c.example]
            .join(" ")
            .toLowerCase()
            .includes(filter.trim().toLowerCase()),
      ) ?? [],
    [cards, cfg.tag, filter],
  );
  // Only a recording checkpoint supplies a path. Failed starts stay in setup.
  const failedRecording = s.status === "Failed" && !!s.path;
  const typedReview = s.status === "Idle" && !!s.review;
  if (
    typedReview ||
    failedRecording ||
    ["Saved", "Partial"].includes(s.status)
  ) {
    const partial = s.status === "Partial" || failedRecording;
    const repairing = !partial && s.repair === "Running";
    const transcript = !partial && s.recognition?.status === "Partial";
    const cause = {
      modelError: "Speech recognition failed.",
      disconnected: "Speech recognition stopped.",
      shutdownTimeout: "Speech recognition timed out.",
      queueFull: "Speech recognition fell behind.",
      journalDamage: "Some text could not be saved.",
    }[s.recognition?.cause ?? ""];
    return (
      <main className="saved">
        <section>
          <div className={partial ? "outcome incomplete" : "outcome"}>
            <Icon name={partial ? "warning" : "check"} />
          </div>
          <h1 role="status">
            {typedReview
              ? "Typing session ended"
              : failedRecording
                ? "Recording failed"
                : partial
                  ? "Recording incomplete"
                  : "Recording saved"}
          </h1>
          {!typedReview && (
            <p className="duration">
              Session time · <span>{elapsed(s.elapsedMs)}</span>
            </p>
          )}
          {(partial || s.error) && (
            <p role="alert">
              {s.error ||
                (failedRecording
                  ? "No usable recording."
                  : "Some audio may be missing.")}
            </p>
          )}
          {transcript &&
            (repairing ? (
              <p role="status">
                Transcript incomplete. Restoring on this device…
              </p>
            ) : s.repair === "Restored" ? (
              <p role="status">
                Transcript restored in transcript-restored.json
              </p>
            ) : (
              <p role="alert">
                Transcript incomplete.{" "}
                {s.repair === "cancelled"
                  ? "Restoration cancelled."
                  : s.repair
                    ? "Could not restore the transcript."
                    : cause}
              </p>
            ))}
          {s.path && (
            <>
              {!failedRecording && (
                <button
                  className="open-recording"
                  onClick={() => {
                    fail("");
                    void control("open");
                  }}
                >
                  <Icon name="folder" /> Open recording folder
                </button>
              )}
              <details>
                <summary>
                  Folder path <Icon name="down" />
                </summary>
                <p tabIndex={0}>{s.path}</p>
              </details>
            </>
          )}
          {s.review && <ReviewResult review={s.review} />}
          {error && <p role="alert">{error}</p>}
        </section>
        {repairing ? (
          <button onClick={() => void control("cancelRepair")}>
            Cancel restoration
          </button>
        ) : (
          <button
            className="primary"
            onClick={() => {
              toggle(false);
              show(0);
              update(empty);
              fail("");
            }}
          >
            <Icon name="prev" /> Back to home
          </button>
        )}
      </main>
    );
  }
  const warning = error || s.error || s.timingNotice || s.earlyWarning;
  const mode = typed
    ? "Text"
    : cfg.mode === "demo"
      ? "Demo"
      : cfg.mode === "replay"
        ? "WAV"
        : "Call + Mic";
  function changeMode(mode: string) {
    if (mode === cfg.mode) return;
    prepare(false);
    set({
      ...cfg,
      mode,
      ...(mode === "typed" && cfg.provider === "off"
        ? { provider: "fixture" }
        : {}),
    });
    enableGpt(false);
    changeKey("");
  }
  function resetSource() {
    generation.current++;
    setLocal({});
    type("");
    search("");
    hold("");
    read("");
    pick({});
    selectStyle({});
    update(empty);
    enableGpt(false);
    changeKey("");
    setSessionGpt(false);
    translate(false);
    enableStyle(false);
    setStyleModel("");
    set((c) => ({ ...c, translator: "" }));
    allowStale(false);
    explicitTopic.current = false;
    setLibraryState("idle");
  }
  function rememberFolder(next: Interview | null) {
    catalogEpoch.current++;
    offerStandard(false);
    setFolder(next);
    setCatalog(next?.catalog ?? undefined);
    setCatalogError(
      next?.label && !next.catalog
        ? "Cannot index interviews. Check the folder in Settings."
        : "",
    );
  }
  async function discover() {
    if (!info?.folderSupported || active || changing.current) return;
    const epoch = ++catalogEpoch.current;
    try {
      if (!folder?.label) {
        const available = await invoke<boolean>("interview_folder", {
          request: { action: "discover" },
        });
        if (epoch === catalogEpoch.current) {
          offerStandard(available);
          setCatalogError("");
        }
        return;
      }
      const data = await invoke<Catalog | null>("interview_folder", {
        request: { action: "catalog" },
      });
      if (epoch !== catalogEpoch.current) return;
      setCatalog(data ?? undefined);
      setCatalogError(
        data ? "" : "Reconnect the interview folder in Settings.",
      );
    } catch {
      if (epoch !== catalogEpoch.current) return;
      setCatalog(undefined);
      setCatalogError("Cannot index interviews. Check the folder in Settings.");
    }
  }
  function applyFolder(next: Interview | null, preserveSearch = false) {
    const same = next?.selected && next.selected === folder?.selected;
    const valid =
      same &&
      explicitTopic.current &&
      (!cfg.tag || next?.cards?.some((card) => card.tags.includes(cfg.tag)));
    const tag = valid ? cfg.tag : defaultTag(next);
    if (!valid) explicitTopic.current = false;
    rememberFolder(next);
    allowStale(false);
    set((c) => ({ ...c, tag }));
    if (!same || (!preserveSearch && tag !== cfg.tag)) search("");
  }
  async function changeFolder(request: FolderRequest, fromMenu = false) {
    if (busy || active || changing.current) return;
    changing.current = true;
    catalogEpoch.current++;
    wait(true);
    fail("");
    try {
      const next = await foregroundFolder(request);
      if (next && "cancelled" in next) return;
      if (request.action === "select") {
        if (!next?.cards)
          throw Error("Reopen topics and choose the interview again.");
        resetSource();
        rememberFolder(next);
        explicitTopic.current = true;
        set((c) => ({
          ...c,
          provider: "folder",
          tag: request.tag,
        }));
      } else if (!localFolder) rememberFolder(next);
      else {
        if (request.action === "choose" || request.action === "disconnect")
          resetSource();
        applyFolder(next);
      }
    } catch (e) {
      if (
        fromMenu &&
        (request.action === "choose" || request.action === "standard")
      )
        setCatalogError(String(e));
      else report(e);
    } finally {
      changing.current = false;
      wait(false);
      requestAnimationFrame(() => {
        const target = fromMenu
          ? document.querySelector("dialog.topic-menu[open]")
            ? "dialog.topic-menu input"
            : ".pick.tag"
          : "#interview .pick, #interview button";
        document.querySelector<HTMLElement>(target)?.focus();
      });
    }
  }
  function openInterviews() {
    toggle(false);
    requestAnimationFrame(() => {
      const picker = document.querySelector<HTMLButtonElement>(".pick.tag");
      picker?.focus();
      picker?.click();
    });
  }
  async function changeProvider(provider: string, tag = "") {
    if (busy || active || changing.current || provider === cfg.provider) return;
    changing.current = true;
    catalogEpoch.current++;
    fail("");
    try {
      if (localFolder || provider === "folder") {
        wait(true);
        const response = await foregroundFolder({
          action: localFolder ? "leave" : "open",
        });
        if (response && "cancelled" in response) return;
        if (provider === "folder") {
          rememberFolder(response);
          tag = defaultTag(response);
        } else if (folder)
          setFolder({ ...folder, cards: undefined, revision: "" });
      }
      resetSource();
      explicitTopic.current = provider === "folder";
      set((c) => ({ ...c, provider, tag }));
    } catch (e) {
      report(e);
    } finally {
      changing.current = false;
      wait(false);
    }
  }
  async function choosePath(
    key: "model" | "silero" | "root" | "replay" | "earlyPack",
  ) {
    wait(true);
    try {
      const path = await invoke<string | null>("choose_path", {
        folder: key === "root" || key === "replay" || key === "earlyPack",
      });
      if (!path) return;
      if (key === "earlyPack") suggestions.select(path);
      else
        set((c) => ({
          ...c,
          ...((key === "model" || key === "silero") && speech.managed(c)
            ? { model: "", silero: "" }
            : {}),
          [key]: path,
        }));
      if (key === "root") await recovery(path);
    } catch (e) {
      report(e);
    } finally {
      wait(false);
    }
  }
  const librarySource = localFolder
    ? "Interview"
    : cfg.provider === "fixture"
      ? "Sample"
      : cfg.provider === "import"
        ? "JSON"
        : cfg.provider === "browse"
          ? "Browse"
          : "Memora";
  const librarySummary = localFolder
    ? "Interview folder"
    : cfg.provider === "import" && !cards && libraryState === "idle"
      ? "Local JSON"
      : direct
        ? "Direct GPT"
        : cfg.provider === "off"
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
  const groupProps = { open, expand, locked: busy || speech.downloading };
  function closeSettings() {
    toggle(false);
    const opener = settingsOpener.current;
    requestAnimationFrame(() => {
      const fallback = document.querySelector<HTMLElement>(
        '.workspace [aria-label="Settings"]',
      );
      (opener?.getClientRects().length ? opener : fallback)?.focus({
        preventScroll: true,
      });
    });
  }
  function configure(
    group: Group | null,
    selector: string,
    opener?: HTMLElement,
  ) {
    settingsOpener.current =
      opener ?? document.querySelector<HTMLElement>(".workspace button:focus");
    expand(group);
    toggle(true);
    requestAnimationFrame(() => {
      const el = document.querySelector<HTMLElement>(selector);
      const advanced = el?.closest("details");
      if (advanced) advanced.open = true;
      el?.focus();
    });
  }
  const noSpeech =
    !typed && cfg.mode !== "demo" && (!info?.speech || !cfg.model.trim());
  const welcome =
    !active &&
    !manual &&
    cfg.mode === "device" &&
    noSpeech &&
    cfg.provider === "fixture" &&
    !gpt;
  const searchable = cfg.provider !== "off" && cfg.provider !== "browse";
  const action = typed
    ? cfg.provider === "browse"
      ? "Browse library"
      : "Start typing"
    : cfg.mode === "demo"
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
  const libraryStatus = (
    <small role="status">
      {libraryState === "loading"
        ? "Loading library…"
        : libraryState === "error" && !cards
          ? "Could not load library"
          : cards
            ? cardCount(cards.length)
            : "Library not loaded"}
    </small>
  );
  const spoken = ["device", "replay"].includes(cfg.mode);
  const localSpeech = spoken && (localFolder || cfg.provider === "import");
  const manualInput = noSpeech || !cfg.silero.trim();
  const timingReason = manualInput
    ? "Set up speech recognition to detect questions."
    : !info?.earlyAvailable
      ? "During speech requires Whisper on Apple silicon."
      : cfg.timing === "afterSpeech"
        ? ""
        : cfg.language === "ru"
          ? "Choose English or Auto for suggestions during speech."
          : gpt || translation || styleEnabled || cfg.translator
            ? "Answer tools use completed questions."
            : (cards?.filter(
                  (c) =>
                    c.answer.trim() && (!cfg.tag || c.tags.includes(cfg.tag)),
                ).length ?? 0) < 2
              ? "Include two answered cards in this topic."
              : "";
  const eligible =
    localSpeech && !!cards && cfg.timing === "automatic" && !timingReason;
  const canSuggest = eligible && !!suggestions.path;
  const missingSilero =
    !typed && !noSpeech && cfg.mode !== "demo" && !cfg.silero.trim();
  function pendingSetup():
    { message: string; group: Group; target: string } | undefined {
    if (localFolder && (!cards || (folder?.stale && !useStale)))
      return {
        message: folder?.error
          ? "Review interview"
          : folder
            ? "Select interview"
            : "Choose interview folder",
        group: "library",
        target: folder?.error ? "#interview button" : ".pick.tag",
      };
    if (!cards)
      return {
        message: cfg.provider === "import" ? "Import cards" : "Load a library",
        group: "library",
        target:
          cfg.provider === "import" ? "#import-cards" : 'input[name="origin"]',
      };
    if (direct && !gpt)
      return {
        message: "Review GPT access",
        group: "library",
        target: "#library [role=switch]",
      };
    if (!typed && !cfg.root.trim())
      return {
        message: "Choose a recording folder",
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
        group: direct ? "library" : "assistance",
        target: '[aria-label="OpenAI API key"]',
      };
  }
  const setup = pendingSetup();
  const needsSetup = info ? setup?.message : "Loading…";
  const needsConsent = !accepted && !(typed && cfg.provider === "browse");
  const reason = needsSetup || (needsConsent ? "Review Terms of Use" : "");
  const termsLink = (
    <button
      className="terms-link"
      aria-haspopup="dialog"
      onClick={(event) => {
        event.currentTarget.focus();
        const dialog = termsDialog.current!;
        dialog.showModal();
        dialog.querySelector(".terms-copy")!.scrollTop = 0;
      }}
    >
      Terms of Use
    </button>
  );
  const agreement = (
    <>
      {needsConsent && (
        <div className="agreement">
          <label>
            <input
              type="checkbox"
              aria-label="Accept Terms of Use"
              onChange={() => acceptTerms(true)}
            />
            I accept the
          </label>
          {termsLink}
        </div>
      )}
      {storageNotice && <small>{storageNotice}</small>}
    </>
  );
  function selectTag(tag: string) {
    if (active || busy || changing.current) return;
    set({ ...cfg, tag });
    if (localFolder) explicitTopic.current = true;
    else if (cfg.provider === "fixture") save("topic", tag);
    search("");
  }
  const entries = catalog?.entries ?? [];
  const reviewedEntry = folder?.catalog?.entries.find(
    (entry) => entry.key === folder.selected,
  );
  const changedMetadata =
    localFolder &&
    folder?.cards &&
    reviewedEntry &&
    catalog &&
    entries.find((entry) => entry.key === folder.selected)?.token !==
      reviewedEntry.token;
  const catalogNote =
    catalogError ||
    (changedMetadata
      ? "Interview metadata changed or unavailable. Reload in Settings."
      : catalog?.limited
        ? "Index limit reached. Choose a smaller folder."
        : catalog?.skipped
          ? "Some metadata is invalid. Check the folder and reopen topics."
          : catalog && !entries.length
            ? "No preparations found. Check the folder in Settings."
            : "");
  function chooseTopic(key: string) {
    const row = menu.rows.find((r) => r.value === key);
    if (!row || busy || active || changing.current) return;
    const select = ({ key, token }: Entry) =>
      changeFolder({ action: "select", key, token, tag: row.tag }, true);
    if (row.entry) return void select(row.entry);
    if (row.provider === cfg.provider) {
      // Validate the reviewed metadata, even if a refresh replaced the same stem.
      if (localFolder && !folder?.stale && folder?.cards) {
        if (!reviewedEntry)
          return fail(
            "Reload the interview in Settings before changing topics.",
          );
        // Re-selecting the reviewed scope must not reset its revision or Pack consent.
        if (row.tag === cfg.tag && catalog && !changedMetadata) return;
        return void select(reviewedEntry);
      }
      return selectTag(row.tag);
    }
    void changeProvider(row.provider, row.tag).then(() =>
      requestAnimationFrame(() =>
        document.querySelector<HTMLElement>(".pick.tag")?.focus(),
      ),
    );
  }
  function stop() {
    setStopping(true);
    void invoke("control", {
      session: s.sessionId,
      action: "stop",
      data: null,
    }).catch((e) => {
      setStopping(false);
      report(e);
    });
  }
  const recordingGuide =
    cfg.mode === "device" &&
    searchable &&
    !noSpeech &&
    !needsSetup &&
    !speech.checking &&
    !checkingLuna;
  const startButton = (
    <button
      className={"primary" + (active ? " stop" : "")}
      data-testid="toggle"
      disabled={
        busy ||
        checkingLuna ||
        (!typed && speech.checking) ||
        (active && stopping) ||
        s.status === "Finalizing" ||
        (!active && !!reason)
      }
      onClick={() =>
        active ? stop() : typed && cfg.provider === "browse" ? show(1) : start()
      }
    >
      {active && <Icon name="stop" />}
      {active ? "Stop" : action}
    </button>
  );
  const keyField = gpt && (
    <label className="session-key">
      API key · This session
      <input
        aria-label="OpenAI API key"
        placeholder="OpenAI API key"
        type="password"
        autoComplete="off"
        value={apiKey}
        onChange={(e) => changeKey(e.target.value)}
      />
    </label>
  );
  function waitingMessage() {
    if (!recording || stopping) return null;
    if (typed) {
      if (trial) return "Edit the sample or press Enter to ask.";
      return direct ? "Ask GPT" : "Ready for questions";
    }
    if (cfg.mode === "demo")
      return direct ? "Only typed questions go to GPT." : "Playing demo…";
    if (noSpeech) return "Recording without transcription";
    return cfg.mode === "replay" ? "Transcribing replay…" : "Listening…";
  }
  const prompt = current?.text ?? waitingMessage();
  const sourceLabel =
    assisted && card
      ? "Prepared"
      : current?.suggestion
        ? "GPT · " + current.language?.toUpperCase()
        : rewriting
          ? "Local rewrite"
          : translated
            ? "Translated · RU"
            : translating
              ? "Original"
              : null;
  const response = showingDraft ? (
    !tab &&
    !settings && (
      <DraftAnswer
        key={identity}
        draft={draft}
        pin={(scroll) => {
          positions.current[positionKey] = scroll;
          hold(id);
        }}
      />
    )
  ) : answer ? (
    <>
      {sourceLabel && (
        <div className={"sub source" + (translating ? " bilingual" : "")}>
          {attempt && retrying !== retryKey ? (
            <>
              <small role="status" className="translation-error">
                <b>Translation unavailable</b>
                Showing the original.
              </small>
              <button
                disabled={!recording || stopping}
                onClick={retryTranslation}
              >
                Retry
              </button>
            </>
          ) : (
            <>
              <small role="status">{sourceLabel}</small>
              {translating &&
                (ready ? (
                  <button
                    onClick={() => {
                      if (live.current)
                        positions.current[positionKey] = live.current.scrollTop;
                      hold(id);
                      setVersions((old) => ({
                        ...old,
                        [translationKey]: !translated,
                      }));
                    }}
                  >
                    {translated ? "Show original" : "Show translation"}
                  </button>
                ) : (
                  <small role="status">
                    {stopping || !recording ? "Stopped" : "Translating…"}
                  </small>
                ))}
            </>
          )}
        </div>
      )}
      {styled && (
        <div role="group" aria-label="Answer style" className="styles">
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
      <article>{displayed}</article>
      {card &&
        !assisted &&
        !styled &&
        !hasPreparedVariant(card) &&
        styleModel && (
          <>
            <button
              className="generate"
              disabled={!recording || result?.pending}
              onClick={generate}
            >
              {result?.pending ? "Generating locally…" : "Generate styles"}
            </button>
            {result?.error && <small>{result.error}</small>}
          </>
        )}
    </>
  ) : !current ? null : (
    <p>
      {assisted
        ? luna?.status === "Pending"
          ? "Preparing an answer…"
          : luna?.status === "Unavailable"
            ? "AI-assisted answers unavailable"
            : luna?.status === "Refused"
              ? "OpenAI declined this question"
              : luna?.status === "Invalid response"
                ? "Invalid response from OpenAI"
                : luna?.status
        : current?.result}
    </p>
  );

  return (
    <main
      className={settings ? "preferences" : undefined}
      style={{ "--reading": font + "px" } as React.CSSProperties}
    >
      <dialog className="terms" ref={termsDialog} aria-labelledby="terms-title">
        <h2 id="terms-title">Terms of Use</h2>
        <section
          className="terms-copy"
          tabIndex={0}
          aria-labelledby="terms-title"
        >
          <p>
            <b>Before each recording</b>, get everyone’s permission to record
            and use assistance. Calls capture system audio and mic.
          </p>
          <p>
            <b>Storage.</b> Your chosen folder may sync recordings and
            transcripts. Demo and replay save their own tracks. Typing captures
            no audio. Optional session reviews save questions, answers and
            drafts locally until you delete them.
          </p>
          <p>
            <b>Memora search</b> sends questions to your connected server and
            includes the selected company tag if supported. Questions may use
            external embeddings.
          </p>
          <p>
            <b>GPT</b> sends eligible questions to OpenAI. AI-assisted answers
            can be selected or drafted. This also sends up to ten question and
            answer pairs when enabled in Settings. Separately approved Knowledge
            Pack facts can replace up to four pairs. Folder approval includes
            new and edited facts. Charges and data retention may apply.
          </p>
          <p>Accept once on this device. Withdraw in Settings.</p>
        </section>
        <div>
          {accepted && (
            <button
              className="withdraw"
              onClick={() => {
                acceptTerms(false);
                termsDialog.current?.close();
              }}
            >
              Withdraw acceptance
            </button>
          )}
          <button onClick={() => termsDialog.current?.close()}>Close</button>
        </div>
      </dialog>
      {settings && (
        <header>
          <h1>Settings</h1>
          <button disabled={busy || speech.downloading} onClick={closeSettings}>
            Done
          </button>
        </header>
      )}
      {warning && (
        <div role="alert" onClick={() => fail("")}>
          {warning}
        </div>
      )}
      {active && (
        <div className="bar levels">
          {stopping || s.status === "Finalizing" ? (
            <b role="status">
              {s.status === "Finalizing" ? "Finalizing…" : "Stopping…"}
            </b>
          ) : !recording ? (
            <b role="status">{s.status}…</b>
          ) : typed ? (
            <b>
              {review.enabled && localLibrary
                ? "Text only · Review on"
                : "Text only · No recording"}
            </b>
          ) : (
            <>
              <time aria-label="Recording">● {elapsed(s.elapsedMs)}</time>
              {["Call", "Mic"].map((n, i) => (
                <span key={n}>
                  <meter value={Math.sqrt(s.levels[i])} aria-label={n} />
                  {n}
                </span>
              ))}
            </>
          )}
          {startButton}
        </div>
      )}
      {active && s.speechBackend && !trial && (
        <small
          className="speech-backend"
          role="status"
          data-testid="speech-backend"
        >
          Whisper · {s.speechBackend}
        </small>
      )}
      {settings && (
        <SettingsHelp>
          <div className="groups">
            {!active && (
              <>
                <Section
                  {...groupProps}
                  name="speech"
                  status={
                    speech.downloading
                      ? "Installing…"
                      : speech.checking
                        ? "Checking…"
                        : speech.managed(cfg)
                          ? "Installed"
                          : speech.message
                            ? "Review"
                            : !info?.speech
                              ? "Unavailable"
                              : cfg.model && cfg.silero
                                ? "Files selected"
                                : "Set up"
                  }
                >
                  {info?.speech ? (
                    <>
                      <div className="speech-controls" inert={suggestions.busy}>
                        {speech.controls(cfg, choosePath)}
                      </div>
                      {!showSelection &&
                        !speech.downloading &&
                        suggestions.management(busy || speech.checking)}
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
                    <Picker
                      icon="audio"
                      label="Audio input"
                      disabled={busy}
                      items={choices(modes)}
                      value={cfg.mode}
                      onChange={changeMode}
                    />
                  </div>
                  {typed && <small>No recording.</small>}
                  {cfg.mode === "device" && (
                    <small>Records all system sound and your microphone.</small>
                  )}
                  {cfg.mode === "demo" && <small>{audioNotice}</small>}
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
                        onChange={(mic) => set({ ...cfg, mic })}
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
                    <>
                      <small>
                        {audioNotice}{" "}
                        {!cfg.replay && "Requires Call.wav and Mic.wav."}
                      </small>
                      <Location
                        folder
                        label="WAV folder"
                        id="wav"
                        path={cfg.replay}
                        hint="Call.wav contains system sound. Mic.wav contains your microphone."
                        choose={() => choosePath("replay")}
                      />
                    </>
                  )}
                  {!typed && (
                    <>
                      <Location
                        folder
                        label="Recording folder"
                        id="folder"
                        path={cfg.root}
                        hint="Both audio tracks are saved here."
                        choose={() => choosePath("root")}
                      />
                      <small>
                        {!cfg.root &&
                          "Home unavailable. Choose a writable folder. "}
                        Recordings, tags and card IDs may sync via iCloud or
                        OneDrive.
                      </small>
                      <details className="models">
                        <summary>
                          Find older recordings <Icon name="down" />
                        </summary>
                        <code>
                          {info?.oldHome || "~/MicroTrainer-recordings"}
                        </code>
                        <code>
                          {info?.legacyRoot ||
                            "~/Documents/Micro Trainer/Interviews"}
                        </code>
                      </details>
                    </>
                  )}
                  {review.controls}
                </Section>
                <Section {...groupProps} name="library" status={librarySummary}>
                  <Picker
                    label="Library source"
                    icon="book"
                    disabled={busy}
                    value={cfg.provider}
                    items={choices(providers).filter(
                      (i) =>
                        (!typed || i.value !== "off") &&
                        (info?.folderSupported !== false ||
                          i.value !== "folder"),
                    )}
                    onChange={(value) => {
                      void changeProvider(value);
                      requestAnimationFrame(() =>
                        auth.current
                          ?.closest(".group")
                          ?.scrollIntoView({ block: "nearest" }),
                      );
                    }}
                  />
                  {direct && (
                    <>
                      <div className="with-help">
                        <small>
                          OpenAI receives{" "}
                          {typed || cfg.mode === "demo"
                            ? "submitted questions"
                            : cfg.mode === "replay"
                              ? "replayed Call questions and typed text"
                              : "Call questions and typed text"}{" "}
                          only. Charges may apply.
                        </small>
                        <Help
                          label="Direct GPT"
                          text="Direct GPT excludes audio, Mic transcripts, history and cards."
                        />
                      </div>
                      <Switch
                        label="Allow direct GPT this session"
                        on={gpt}
                        change={(on) => {
                          enableGpt(on);
                          changeKey("");
                        }}
                      />
                      {keyField}
                    </>
                  )}
                  {localFolder && (
                    <div id="interview" inert={busy}>
                      {!folder?.label ? (
                        <>
                          <div className="with-help">
                            <small>Scan dated JSON and metadata locally.</small>
                            <Help
                              label="Interview folder"
                              text="To list topics, Micro Trainer reads dated JSON files in full and checks Markdown metadata. Only selected Markdown opens."
                            />
                          </div>
                          <button
                            onClick={() => changeFolder({ action: "choose" })}
                          >
                            Choose interview folder
                          </button>
                        </>
                      ) : (
                        <>
                          <small role="status">
                            {folder.label} · {entries.length}{" "}
                            {entries.length === 1 ? "interview" : "interviews"}{" "}
                            available
                          </small>
                          {!entries.length && !folder.error && (
                            <small>
                              Use YYYY-MM-DD-name.json or .md with matching
                              .memora.json metadata.
                            </small>
                          )}
                          <div className="with-help">
                            <Switch
                              label="Reopen on launch"
                              on={folder.saved || !!folder.saveOnSelection}
                              change={(enabled) =>
                                changeFolder({ action: "remember", enabled })
                              }
                            />
                            <Help
                              label="Reopen on launch"
                              text="Saves folder access, path, identity and interview selection locally. Launch scans JSON and metadata and reloads the selection even after a source change."
                            />
                          </div>
                        </>
                      )}
                      {!folder?.selected && (
                        <button className="primary" onClick={openInterviews}>
                          Find interviews
                        </button>
                      )}
                      {catalogNote && <small>{catalogNote}</small>}
                      {folder?.error && (
                        <small role="alert">{folder.error}</small>
                      )}
                      {folder?.stale && (
                        <label>
                          <input
                            type="checkbox"
                            checked={useStale}
                            onChange={(e) => allowStale(e.target.checked)}
                          />{" "}
                          Use previous cards once
                        </label>
                      )}
                      {folder && (
                        <div className="card-import">
                          {folder.label &&
                            (folder.error ||
                              folder.stale ||
                              catalogNote ||
                              error === refreshError ||
                              !entries.length ||
                              (folder.selected && !reviewedEntry)) && (
                              <button
                                onClick={() =>
                                  changeFolder({ action: "refresh" })
                                }
                              >
                                Reload
                              </button>
                            )}
                          {folder.label && (
                            <button
                              onClick={() => changeFolder({ action: "choose" })}
                            >
                              Change folder
                            </button>
                          )}
                          <button
                            onClick={() =>
                              changeFolder({ action: "disconnect" })
                            }
                          >
                            Disconnect
                          </button>
                        </div>
                      )}
                      {folder?.label && (
                        <small>
                          Disconnect forgets the folder and keeps recordings.
                        </small>
                      )}
                    </div>
                  )}

                  {cfg.provider === "import" && (
                    <>
                      <div className="card-import">
                        <button
                          id="import-cards"
                          disabled={busy}
                          onClick={() => cardFile.current?.click()}
                        >
                          {cards ? "Replace" : "Import cards"}
                        </button>
                        <input
                          type="file"
                          hidden
                          ref={cardFile}
                          disabled={busy}
                          aria-label="Import JSON"
                          accept=".json"
                          onChange={(e) => {
                            const file = e.target.files?.[0];
                            if (file) void load(file);
                            e.target.value = "";
                          }}
                        />
                        {(cards || libraryState === "loading") && libraryStatus}
                      </div>
                      <details className="models">
                        <summary>
                          JSON format example <Icon name="down" />
                        </summary>
                        <code>
                          {JSON.stringify([
                            {
                              documentKey: "guide",
                              blockKey: "1",
                              question: "What is a cache?",
                              answer: "A store for reusable results.",
                              tags: ["practice"],
                            },
                          ])}
                        </code>
                      </details>
                    </>
                  )}
                  {memora && (
                    <>
                      <small>
                        Load sends credentials to Memora.{" "}
                        {cfg.provider === "connected"
                          ? "Search sends questions and may include the company tag. External embeddings may be used."
                          : "Questions stay on this device."}
                      </small>
                      <form
                        ref={auth}
                        onSubmit={(e) => {
                          e.preventDefault();
                          void load(null);
                        }}
                        autoComplete="off"
                      >
                        <div className="credential">
                          <span>Server URL</span>
                          <input
                            required
                            type="url"
                            aria-label="Memora URL"
                            name="origin"
                            placeholder="https://memora.example"
                          />
                        </div>
                        <div className="credential">
                          <span>Viewer password</span>
                          <input
                            required
                            aria-label="Viewer password"
                            name="password"
                            type="password"
                            placeholder="Password"
                          />
                        </div>
                        {cfg.provider === "connected" && (
                          <div className="credential">
                            <span>Search bearer</span>
                            <input
                              required
                              aria-label="Search bearer"
                              name="token"
                              type="password"
                              placeholder="Token"
                            />
                            <Help
                              label="Search bearer"
                              text="The bearer authorizes question searches separately from the password used to load cards."
                            />
                          </div>
                        )}
                        <button disabled={busy}>Load library</button>
                      </form>
                    </>
                  )}

                  {!direct &&
                    cfg.provider !== "off" &&
                    !localFolder &&
                    cfg.provider !== "import" &&
                    libraryStatus}
                </Section>
                {(showSelection ||
                  knowledge.loaded ||
                  (localSpeech && cards)) && (
                  <Section
                    {...groupProps}
                    name="suggestions"
                    status={
                      !showSelection && knowledge.loaded
                        ? "Pack off"
                        : showSelection && (preferLuna || !localSpeech)
                          ? selectionStatus
                          : manualInput
                            ? "Manual entry"
                            : canSuggest
                              ? "Automatic"
                              : "After speech"
                    }
                  >
                    {!showSelection && knowledge.loaded && knowledge.controls}
                    {showSelection && open === "suggestions" && (
                      <Selection
                        credential={
                          credential ?? { source: "none", available: false }
                        }
                        knowledge={knowledge}
                        retry={retryKeychain}
                        preferred={preferLuna}
                        busy={busy}
                        blocker={blocker}
                        choose={chooseSelection}
                        update={updateKey}
                      />
                    )}
                    {showSelection &&
                      suggestions.controls(
                        busy,
                        () => choosePath("earlyPack"),
                        preferLuna,
                      )}

                    {showSelection &&
                      !preferLuna &&
                      (typed || (localSpeech && manualInput)) && (
                        <small>
                          Local typing works without a search model.
                        </small>
                      )}
                    {localSpeech && !manualInput && info?.earlyAvailable && (
                      <div className="line">
                        Local timing
                        <Help
                          label="Local timing"
                          text="Automatic can suggest local answers during English speech. After speech waits for completed questions. AI-assisted matching always waits for the final question."
                        />
                        <Picker
                          label="Answer timing"
                          icon="audio"
                          disabled={busy}
                          value={cfg.timing}
                          items={choices({
                            automatic: "Automatic",
                            afterSpeech: "After speech",
                          })}
                          onChange={(timing) => set({ ...cfg, timing })}
                        />
                      </div>
                    )}
                    {localSpeech &&
                      (timingReason ||
                        (eligible && !suggestions.path && !preferLuna)) && (
                        <small role="status">
                          {manualInput && "Type questions while recording. "}
                          {timingReason ||
                            "Suggestions during speech require local card search."}
                        </small>
                      )}
                  </Section>
                )}
                {!direct && !localFolder && (
                  <Section
                    {...groupProps}
                    name="assistance"
                    status={assistanceSummary}
                  >
                    <details className="models">
                      <summary>
                        Local Ollama · Disable cloud access <Icon name="down" />
                      </summary>
                      <small>Run Ollama offline with an installed model.</small>
                      <code>OLLAMA_NO_CLOUD=1 ollama serve</code>
                      <code>qwen2.5:1.5b</code>
                    </details>
                    <div className="with-help">
                      <Switch
                        label="Translate answers"
                        on={translation}
                        change={(on) => {
                          translate(on);
                          set({ ...cfg, translator: "" });
                        }}
                      />
                      <Help
                        label="Translation"
                        text="Local Ollama translates Russian questions into English for search and English answers into Russian."
                      />
                    </div>
                    {translation && (
                      <input
                        aria-label="Local translation model"
                        placeholder="Translation model"
                        value={cfg.translator}
                        onChange={(e) =>
                          set({ ...cfg, translator: e.target.value.trim() })
                        }
                      />
                    )}
                    <div className="with-help">
                      <Switch
                        label="Generate answer styles"
                        on={styleEnabled}
                        change={(on) => {
                          enableStyle(on);
                          setStyleModel("");
                        }}
                      />
                      <Help
                        label="Answer styles"
                        text="On request, local Ollama rewrites the selected answer as Simple, Senior and Example."
                      />
                    </div>
                    {styleEnabled && (
                      <input
                        aria-label="Local answer style model"
                        placeholder="Answer style model"
                        value={styleModel}
                        onChange={(e) => setStyleModel(e.target.value.trim())}
                      />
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
                          OpenAI receives unmatched Call and typed questions,
                          including WAV replay. Charges may apply.
                        </small>
                        {keyField}
                      </>
                    )}
                  </Section>
                )}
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
          <div className="settings-links" inert={busy || speech.downloading}>
            <Shortcuts />
            {!active && termsLink}
          </div>
        </SettingsHelp>
      )}
      <div className="workspace" inert={busy} hidden={settings}>
        <nav aria-label="Interview views">
          <button aria-pressed={!tab} onClick={() => show(0)}>
            Live
            {!!tab && last && seen !== last.turnId + ":" + last.revision && (
              <span className="unread">●</span>
            )}
          </button>
          <button aria-pressed={!!tab} onClick={() => show(1)}>
            All Q&amp;A
          </button>
          <div className="utilities">
            {!active && ["demo", "replay"].includes(cfg.mode) && (
              <small data-testid="audio-mode">
                {cfg.mode === "demo" ? "Demo" : "WAV replay"}
              </small>
            )}
            {active ? (
              <small>
                {typed ? "" : mode + " · "}
                {direct ? "GPT" : source}
                {sessionGpt ? " + GPT" : ""}
              </small>
            ) : (
              !localFolder && (
                <small
                  title={
                    cfg.provider === "connected"
                      ? "Memora search sends questions and the selected company tag if supported. Questions may use external embeddings."
                      : undefined
                  }
                  data-testid="source-summary"
                >
                  {direct
                    ? "Direct GPT"
                    : gpt
                      ? librarySource + " + GPT"
                      : source}
                </small>
              )
            )}
            <Tool
              icon="settings"
              label="Settings"
              disabled={busy || !info}
              onClick={() => configure(null, "header button")}
            />
          </div>
        </nav>
        {localFolder && (folder?.stale || (active && !!tab)) && (
          <small className="interview-summary">
            {[
              folder?.stale && "Previous cards",
              active && !!tab && selectedTopic,
            ]
              .filter(Boolean)
              .join(" · ")}
          </small>
        )}
        {!active && (
          <div className="bar">
            {!direct && cfg.provider !== "off" && (
              <Picker
                label="Company, role or topic"
                icon="tag"
                value={menu.selectedKey(cfg.tag)}
                items={menu.rows}
                onOpen={discover}
                onChange={chooseTopic}
                disabled={busy || !info}
              >
                {catalogNote && <small role="status">{catalogNote}</small>}
                {info?.folderSupported && !folder?.label && (
                  <>
                    <small>
                      Scan dated JSON and metadata locally.
                      {standard &&
                        " Reopen on launch after selecting an interview."}
                    </small>
                    {standard && (
                      <button
                        className="connect"
                        disabled={busy}
                        onClick={() =>
                          changeFolder({ action: "standard" }, true)
                        }
                      >
                        Use ~/MicroTrainer/interviews
                      </button>
                    )}
                    <button
                      type="button"
                      className="connect"
                      disabled={busy}
                      onClick={() => changeFolder({ action: "choose" }, true)}
                    >
                      {standard
                        ? "Choose another folder…"
                        : "Connect interview folder"}
                    </button>
                  </>
                )}
                <button
                  type="button"
                  className="connect"
                  disabled={busy}
                  onClick={(event) => {
                    event.currentTarget.closest("dialog")?.close();
                    configure("library", "#library .pick");
                  }}
                >
                  Manage answer sources…
                </button>
              </Picker>
            )}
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
        {!active && !welcome && (needsSetup || (!!tab && needsConsent)) && (
          <button
            className="notice"
            disabled={!info}
            onClick={() => {
              if (setup) {
                if (setup.target === ".pick.tag") openInterviews();
                else configure(setup.group, setup.target);
              } else {
                show(0);
                requestAnimationFrame(() =>
                  document
                    .querySelector<HTMLInputElement>(".agreement input")
                    ?.focus(),
                );
              }
            }}
          >
            {reason} <Icon name="next" />
          </button>
        )}
        {!active && !welcome && !!tab && !reason && (
          <button className="privacy" onClick={() => show(0)}>
            Review and start <Icon name="next" />
          </button>
        )}
        <section hidden={!!tab} className={"panel" + (!active ? " setup" : "")}>
          {welcome ? (
            <div className="welcome">
              <h2>Get answers during a call</h2>
              <p>
                {!info
                  ? "Loading…"
                  : speech.checking
                    ? "Checking speech files…"
                    : speech.message
                      ? "Speech files need attention."
                      : info?.speech
                        ? "Recognize questions on this device."
                        : "Speech recognition unavailable in this build."}
              </p>
              {info?.speech && (
                <button
                  className="primary"
                  disabled={speech.checking}
                  onClick={() => configure("speech", "#download")}
                >
                  Set up speech
                </button>
              )}
              <button
                disabled={busy || !info || !accepted}
                className={info?.speech ? "practice" : "primary"}
                data-testid="try"
                onClick={() => start(true)}
              >
                Try without recording
              </button>
              <button
                disabled={busy || !info}
                className="manual"
                onClick={() => prepare(true)}
              >
                Record without transcription
              </button>
              <div className="welcome-terms">{agreement}</div>
            </div>
          ) : !active ? (
            <>
              <div className="intro">
                {manual && noSpeech && cfg.provider === "fixture" && !gpt && (
                  <button
                    className="back"
                    onClick={() => {
                      prepare(false);
                    }}
                  >
                    <Icon name="prev" />
                    Back
                  </button>
                )}
                <div className="readiness">
                  <h2>
                    {needsSetup
                      ? "Finish setup"
                      : !typed && speech.checking
                        ? "Checking speech files…"
                        : typed && !searchable
                          ? "Browse All Q&A"
                          : typed
                            ? "Type questions"
                            : cfg.mode === "demo"
                              ? "Scripted demo"
                              : noSpeech
                                ? "Transcription is off"
                                : checkingLuna
                                  ? "Checking setup…"
                                  : recordingGuide
                                    ? "Start recording"
                                    : "Ready to start"}
                  </h2>
                  {recordingGuide && (
                    <p className="recording-guide">
                      Get suggestions as you listen or type.
                      <Help
                        key={String(lunaEnabled)}
                        label="Live suggestions"
                        text={
                          "Questions come from the call or your keyboard. Allow system audio and microphone access if prompted." +
                          (localLibrary || cfg.provider === "fixture"
                            ? " We search your cards on this device."
                            : "") +
                          (knowledge.token
                            ? " OpenAI receives each typed or final Call question and up to 10 sources including up to 4 pack facts. Charges apply. OpenAI may retain data. Check answers for mistakes."
                            : lunaEnabled
                              ? " OpenAI receives each typed or final Call question and up to 10 Q&A pairs to select or draft an answer. Charges apply. OpenAI may retain data. Check answers for mistakes."
                              : "")
                        }
                      />
                    </p>
                  )}
                  {showSelection &&
                    cards &&
                    (typed || cfg.mode === "device") && (
                      <button
                        className="selection-mode"
                        data-testid="selection-mode"
                        onClick={(event) =>
                          configure(
                            "suggestions",
                            selectionTarget,
                            event.currentTarget,
                          )
                        }
                      >
                        {selectionStatus}
                        {knowledge.loaded && lunaEnabled
                          ? knowledge.token
                            ? " · Pack on"
                            : " · Pack off"
                          : ""}{" "}
                        <Icon name="next" />
                      </button>
                    )}
                  {knowledge.token && !recordingGuide ? (
                    <p className="disclosure">
                      OpenAI receives each question and up to 10 sources
                      including up to 4 pack facts. Charges apply. Data may be
                      retained.
                    </p>
                  ) : (
                    lunaEnabled &&
                    !recordingGuide && (
                      <p className="disclosure">
                        OpenAI receives the question and up to 10 Q&A pairs and
                        may retain data. Charges apply. Answers may be wrong.
                      </p>
                    )
                  )}
                  {typed ? (
                    <p>
                      {!searchable
                        ? "Live search is off."
                        : review.enabled && localLibrary
                          ? "No audio · Review on"
                          : "No recording."}
                    </p>
                  ) : cfg.mode !== "device" ? (
                    <p>{audioNotice}</p>
                  ) : noSpeech && searchable ? (
                    <p>Type questions while recording.</p>
                  ) : null}
                  {cfg.provider === "connected" && (
                    <p>
                      Memora receives questions and may receive the company tag.
                      External embeddings may apply.
                    </p>
                  )}
                  {gpt && (
                    <p>
                      OpenAI receives {direct ? "" : "unmatched "}
                      {typed || noSpeech || cfg.mode === "demo"
                        ? "typed questions"
                        : cfg.mode === "replay"
                          ? "replayed Call and typed questions"
                          : "Call and typed questions"}
                      . Charges may apply.
                      {cfg.mode === "demo" &&
                        direct &&
                        " Scripted prompts stay local."}
                    </p>
                  )}
                  <button
                    className="change-input"
                    data-testid="input-summary"
                    onClick={() => configure("audio", "#audio .pick")}
                  >
                    {cfg.mode === "device"
                      ? recordingGuide
                        ? "Records system audio + mic"
                        : "System audio + mic"
                      : "Change input"}
                    <Icon name="next" />
                  </button>
                  {noSpeech && info?.speech && !speech.checking && (
                    <button onClick={() => configure("speech", "#download")}>
                      Set up speech recognition →
                    </button>
                  )}
                </div>
                {agreement}
              </div>
              {startButton}
            </>
          ) : (
            <>
              <div className="tile reader">
                <div className="sub">
                  <small title={cfg.tag}>
                    {!direct && cfg.provider !== "off" && (
                      <>{selectedTopic} · </>
                    )}
                    {(current?.language || cfg.language).toUpperCase()}
                  </small>
                  {held && (
                    <button onClick={() => hold("")}>
                      {last && held !== last.turnId
                        ? "New question"
                        : "Follow live"}
                    </button>
                  )}
                </div>
                {luna && (
                  <div
                    className="answer-sources"
                    role="tablist"
                    aria-label="Answer source"
                    onKeyDown={(e) => {
                      if (
                        !["ArrowLeft", "ArrowRight", "Home", "End"].includes(
                          e.key,
                        )
                      )
                        return;
                      e.preventDefault();
                      const next =
                        e.key === "Home"
                          ? false
                          : e.key === "End"
                            ? true
                            : !assisted;
                      chooseSource(next ? "assisted" : "local");
                      e.currentTarget
                        .querySelectorAll("button")
                        [+next].focus({ preventScroll: true });
                    }}
                  >
                    <button
                      role="tab"
                      data-testid="answer-local"
                      aria-controls="answer-panel"
                      aria-selected={!assisted}
                      tabIndex={assisted ? -1 : 0}
                      onClick={() => chooseSource("local")}
                    >
                      Local
                    </button>
                    <button
                      role="tab"
                      data-testid="answer-assisted"
                      aria-controls="answer-panel"
                      aria-selected={assisted}
                      tabIndex={assisted ? 0 : -1}
                      onClick={() => chooseSource("assisted")}
                    >
                      AI-assisted
                      {different ? (
                        <span
                          aria-label="Different answer available"
                          role="img"
                          className="answer-dot"
                        />
                      ) : luna.status === "Pending" ? (
                        <span role="img" aria-label="Preparing an answer">
                          …
                        </span>
                      ) : null}
                    </button>
                  </div>
                )}
                <div
                  data-testid="answer-panel"
                  data-turn={id}
                  id="answer-panel"
                  role={luna ? "tabpanel" : undefined}
                  aria-label={
                    luna ? (assisted ? "AI-assisted" : "Local") : undefined
                  }
                  className="reading"
                  ref={live}
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === "Escape" && showingDraft) {
                      e.currentTarget
                        .querySelector<HTMLButtonElement>(".draft aside button")
                        ?.click();
                    }
                    if (
                      id &&
                      (["PageUp", "PageDown", "Home", "End"].includes(e.key) ||
                        (e.key === " " && e.target === e.currentTarget))
                    )
                      hold(id);
                  }}
                  onWheel={() => id && hold(id)}
                  onPointerDown={() => id && hold(id)}
                  onScroll={(e) => {
                    if (
                      !tab &&
                      !settings &&
                      !e.currentTarget.querySelector(".draft aside")
                    )
                      positions.current[positionKey] =
                        e.currentTarget.scrollTop;
                  }}
                >
                  {prompt && <h2>{prompt}</h2>}
                  {ranked.length > 1 ? (
                    ranked.map((item, i) => (
                      <div className="match-row" key={cardKey(item)}>
                        <button
                          className="match"
                          aria-controls={"match-panel-" + i}
                          aria-expanded={index === i}
                          aria-disabled={index === i}
                          onClick={() => chooseMatch(i)}
                        >
                          <Icon name={index === i ? "down" : "next"} />
                          <span>{matchLabel(item, ranked)}</span>
                          {index === i && (
                            <small>
                              {i + 1}/{ranked.length}
                            </small>
                          )}
                        </button>
                        <div id={"match-panel-" + i} hidden={index !== i}>
                          {index === i && response}
                        </div>
                      </div>
                    ))
                  ) : (
                    <>
                      {card &&
                        card.question.trim() !== current?.text.trim() && (
                          <strong>{card.question}</strong>
                        )}
                      {response}
                    </>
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
                    (!question.trim() &&
                      (direct || s.turns.at(-1)?.result !== "Skipped"))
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
          <div
            ref={library}
            className="library"
            data-testid="library"
            key={JSON.stringify([
              cfg.provider,
              loadedSource?.id,
              folder?.selected,
              cfg.tag,
            ])}
          >
            {matches.length ? (
              <div className="tile">
                {matches.map((c) => (
                  // Interview titles are unique within a preparation. Its block keys are positional.
                  <details key={localFolder ? c.question : cardKey(c)}>
                    <summary>
                      {c.question}
                      <Icon name="down" />
                    </summary>
                    <article>{c.answer || "Answer not prepared"}</article>
                    {c.answer && c.senior?.trim() && (
                      <article>
                        <strong>Senior</strong>
                        {"\n"}
                        {c.senior}
                      </article>
                    )}
                    {c.answer && c.example?.trim() && (
                      <article>
                        <strong>Hypothetical example</strong>
                        {"\n"}
                        {c.example}
                      </article>
                    )}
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
                  <button
                    onClick={() =>
                      chooseTopic(
                        menu.selectedKey(
                          localFolder
                            ? interviewTag(cards?.[0]?.tags ?? [])
                            : "",
                        ),
                      )
                    }
                  >
                    All topics
                  </button>
                )}
                {!active && !filter && (
                  <button
                    onClick={
                      localFolder && !folder?.error
                        ? openInterviews
                        : () => configure("library", "#library .pick")
                    }
                  >
                    {localFolder && !folder?.error
                      ? "Find interviews"
                      : "Choose a library"}
                  </button>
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
