import React, { useId, useRef, useState } from "react";
import { Icon } from "./controls";

const groups = {
  speech: ["Speech recognition", "audio"],
  audio: ["Question input", "microphone"],
  library: ["Answer source", "book"],
  suggestions: ["Suggestions", "search"],
  assistance: ["AI assistance", "chat"],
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

function Help({ label, text }: { label: string; text: string }) {
  const [shown, show] = useState(false);
  const id = useId();
  React.useEffect(() => {
    if (!shown) return;
    function dismiss(event: KeyboardEvent) {
      if (event.key === "Escape") {
        event.preventDefault();
        show(false);
      }
    }
    window.addEventListener("keydown", dismiss, true);
    return () => window.removeEventListener("keydown", dismiss, true);
  }, [shown]);
  return (
    <button
      type="button"
      className="help"
      aria-label={label + " details"}
      aria-describedby={shown ? id : undefined}
      onMouseEnter={() => show(true)}
      onMouseLeave={() => show(false)}
      onFocus={() => show(true)}
      onClick={(e) => {
        e.currentTarget.focus();
        show(true);
      }}
      onBlur={() => show(false)}
    >
      ?
      {shown && (
        <span id={id} role="tooltip">
          {text}
        </span>
      )}
    </button>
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
          ["Search", "⌘ / Ctrl F"],
          ["Live / All Q&A", "⌘ / Ctrl 1 / 2"],
          ["Answer style", "1 / 2 / 3"],
          ["Matches", "← →"],
          ["Scroll", "↑ ↓"],
          ["History", "Alt ↑ ↓"],
          ["Submit", "⌘ / Ctrl Enter"],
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
