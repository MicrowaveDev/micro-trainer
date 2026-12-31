import React, { useId, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Icon } from "./controls";

const groups = {
  speech: ["Speech recognition", "audio"],
  audio: ["Question input", "microphone"],
  library: ["Answer source", "book"],
  suggestions: ["Suggestions", "search"],
  assistance: ["Answer tools", "chat"],
  appearance: ["Appearance", "display"],
} as const;
export type Group = keyof typeof groups;

export function Section({
  name,
  status,
  open,
  expand,
  locked,
  children,
}: {
  name: Group;
  status: string;
  open: Group | null;
  locked: boolean;
  expand: (group: Group | null) => void;
  children: React.ReactNode;
}) {
  const [label, icon] = groups[name];
  const expanded = name === open;
  return (
    <section className="group">
      <button
        className="group-title"
        data-testid={"section-" + name}
        disabled={locked}
        aria-expanded={expanded}
        aria-controls={name}
        onClick={(e) => {
          const target = e.currentTarget;
          expand(expanded ? null : name);
          if (!expanded)
            requestAnimationFrame(() =>
              target.parentElement?.scrollIntoView({ block: "nearest" }),
            );
        }}
      >
        <Icon name={icon} />
        {label}
        <small>{!expanded && status}</small>
        <Icon name={expanded ? "down" : "next"} />
      </button>
      <div id={name} hidden={!expanded} className="fields">
        {children}
      </div>
    </section>
  );
}

type Tip = { id: string; pinned: boolean };
const HelpContext = React.createContext<{
  active?: Tip;
  set: React.Dispatch<React.SetStateAction<Tip | undefined>>;
} | null>(null);

export function SettingsHelp({ children }: { children: React.ReactNode }) {
  const [active, set] = useState<Tip>();
  return (
    <HelpContext.Provider value={{ active, set }}>
      <section className="settings">{children}</section>
    </HelpContext.Provider>
  );
}

export function Help({ label, text }: { label: string; text: string }) {
  const group = React.useContext(HelpContext);
  const [single, setSingle] = useState<Tip>();
  const { active, set } = group ?? { active: single, set: setSingle };
  const id = useId();
  const shown = active?.id === id;
  const trigger = useRef<HTMLButtonElement>(null);
  const bubble = useRef<HTMLSpanElement>(null);

  function dismiss() {
    set((current) => (current?.id === id ? undefined : current));
  }
  React.useLayoutEffect(() => {
    if (!shown) return;
    const button = trigger.current!;
    const tip = bubble.current!;
    function position() {
      const rect = button.getBoundingClientRect();
      const bounds = button
        .closest(".settings, .setup")!
        .getBoundingClientRect();
      if (
        !rect.height ||
        rect.bottom <= bounds.top ||
        rect.top >= bounds.bottom
      ) {
        dismiss();
        return;
      }
      const above = rect.top > innerHeight - rect.bottom;
      tip.style.maxHeight =
        (above ? rect.top : innerHeight - rect.bottom) - 8 + "px";
      tip.style.left =
        Math.max(
          8,
          Math.min(
            innerWidth - tip.offsetWidth - 8,
            rect.left + (rect.width - tip.offsetWidth) / 2,
          ),
        ) + "px";
      tip.style.top =
        (above ? rect.top - tip.offsetHeight : rect.bottom) + "px";
    }
    function outside(e: Event) {
      if (!button.contains(e.target as Node) && !tip.contains(e.target as Node))
        dismiss();
    }
    function key(e: KeyboardEvent) {
      if (e.key === "Escape") e.preventDefault();
      if (e.key === "Escape" || e.key === "Tab") dismiss();
    }
    position();
    window.addEventListener("keydown", key, true);
    window.addEventListener("pointerdown", outside, true);
    window.addEventListener("focusin", outside, true);
    window.addEventListener("scroll", position, true);
    window.addEventListener("resize", position);
    return () => {
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("pointerdown", outside, true);
      window.removeEventListener("focusin", outside, true);
      window.removeEventListener("scroll", position, true);
      window.removeEventListener("resize", position);
    };
  }, [shown, id, text]);
  return (
    <span
      className="help-anchor"
      onMouseEnter={() => {
        if (!active?.pinned) set({ id, pinned: false });
      }}
      onMouseLeave={() => {
        if (!active?.pinned && document.activeElement !== trigger.current)
          dismiss();
      }}
    >
      <button
        ref={trigger}
        type="button"
        className="help"
        aria-label={label + " details"}
        aria-describedby={shown ? id : undefined}
        onFocus={() => set({ id, pinned: false })}
        onClick={(event) => {
          event.currentTarget.focus();
          if (shown && active.pinned) dismiss();
          else set({ id, pinned: true });
        }}
      >
        {group ? (
          "?"
        ) : (
          <svg
            aria-hidden="true"
            width="15"
            height="15"
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
          >
            <circle cx="10" cy="10" r="8" />
            <path d="M10 9v5M10 5.5v1.8" />
          </svg>
        )}
      </button>
      {shown &&
        createPortal(
          <span ref={bubble} id={id} role="tooltip" className="settings-tip">
            {text}
          </span>,
          document.body,
        )}
    </span>
  );
}

export function Location({
  label,
  path,
  id,
  hint,
  choose,
  folder = false,
}: {
  label: string;
  path: string;
  id: string;
  hint: string;
  choose: () => void;
  folder?: boolean;
}) {
  const action = path ? "Change" : folder ? "Choose folder" : "Choose file";
  return (
    <div className="location">
      <div>
        <span>{label}</span>
        <Help label={label} text={[hint, path].filter(Boolean).join(" • ")} />
        {path && (
          <small>{path.split(/[\\/]/).filter(Boolean).at(-1) || path}</small>
        )}
      </div>
      <button id={id} aria-label={action + " · " + label} onClick={choose}>
        {action}
      </button>
    </div>
  );
}

export function Switch({
  label,
  on,
  change,
}: {
  label: string;
  on: boolean;
  change: (on: boolean) => void;
}) {
  return (
    <button
      className="switch"
      role="switch"
      aria-checked={on}
      onClick={(event) => {
        const fields = event.currentTarget.closest(".fields");
        change(!on);
        if (!on)
          requestAnimationFrame(() =>
            fields?.scrollIntoView({ block: "nearest" }),
          );
      }}
    >
      {label}
    </button>
  );
}

export function Shortcuts() {
  const mac = navigator.platform.includes("Mac");
  const mod = mac ? "⌘ " : "Ctrl + ";
  const ref = useRef<HTMLDialogElement>(null);
  return (
    <>
      <button className="shortcuts" onClick={() => ref.current?.showModal()}>
        <Icon name="keyboard" />
        Keyboard shortcuts
      </button>
      <dialog ref={ref} className="keys" aria-label="Keyboard shortcuts">
        <b>Keyboard shortcuts</b>
        {[
          ["Choose in menu", "↑ ↓ Enter"],
          ["Close menu or Settings", "Esc"],
          ["Search", mod + "F"],
          ["Live / All Q&A", mod + "1 / 2"],
          ["Answer style", "1 / 2 / 3"],
          ["Matches", "← →"],
          ["Scroll", "↑ ↓"],
          ["History", mac ? "⌥ ↑ ↓" : "Alt ↑ ↓"],
          ["Submit", mod + "Enter"],
        ].map(([label, key]) => (
          <div key={label}>
            {label}
            <kbd>{key}</kbd>
          </div>
        ))}
        <button onClick={() => ref.current?.close()}>Close</button>
      </dialog>
    </>
  );
}
