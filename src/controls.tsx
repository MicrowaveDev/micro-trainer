import React, { useRef, useState } from "react";

const paths = {
  folder: "M3 7V5h6l2 2h10v12H3zM3 10h18",
  warning: "M12 3 2 20h20L12 3ZM12 9v5m0 3h.01",
  microphone:
    "M9 5a3 3 0 0 1 6 0v7a3 3 0 0 1-6 0zM5 10v2a7 7 0 0 0 14 0v-2M12 19v3",
  chat: "M3 4h18v13H9l-6 4zM7 9h10M7 13h6",
  keyboard:
    "M2 5h20v14H2zM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8",
  settings:
    "M4 7h3m4 0h9M4 17h9m4 0h3M7 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M13 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
  globe:
    "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M3 12h18M12 3C6 8 6 16 12 21C18 16 18 8 12 3",
  tag: "M3 4v7l10 10 8-8L11 3H4Q3 3 3 4M8 8h.1",
  down: "M6 9l6 6 6-6",
  play: "M6 4v16l13-8z",
  stop: "M5 5h14v14H5z",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6",
  check: "M5 12l5 5L20 6",
  prev: "M15 6l-6 6 6 6",
  next: "M9 6l6 6-6 6",
  close: "M6 6l12 12M6 18L18 6",
  plus: "M5 12h14M12 5v14",
  minus: "M5 12h14",
  display: "M3 4h18v13H3zM12 17v3m-5 0h10",
  audio: "M3 10v4m4-8v12m5-15v18m5-14v10m4-7v4",
  book: "M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14",
};
type IconName = keyof typeof paths;
export function Icon({ name }: { name: IconName }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      fill={["play", "stop"].includes(name) ? "currentColor" : "none"}
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={paths[name]} />
    </svg>
  );
}
export function Tool({
  icon,
  label,
  onClick,
  disabled,
}: {
  icon: IconName;
  label: string;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      className="tool"
      aria-label={label}
      title={label}
      onClick={onClick}
      disabled={disabled}
    >
      <Icon name={icon} />
    </button>
  );
}

export type Choice = {
  detail?: string;
  origin?: string;
  search?: string;
  value: string;
  label: string;
  group?: string;
  count?: number;
};
export function choices(items: Record<string, string>): Choice[] {
  return Object.entries(items).map(([value, label]) => ({ value, label }));
}
export function topics(cards: { tags: string[] }[]): Choice[] {
  const counts = new Map<string, number>();
  for (const card of cards)
    for (const tag of new Set(card.tags))
      if (tag.trim()) counts.set(tag, (counts.get(tag) ?? 0) + 1);
  const groups = ["Companies", "Roles", "Topics"];
  const tags = Array.from(counts, ([value, count]) => {
    const [, kind = "", raw = value] =
      value.match(/^#?(company|role|topic)[:/_.-]+(.+)$/i) ?? [];
    const group =
      groups[["company", "role"].indexOf(kind.toLowerCase())] ?? "Topics";
    const label = raw.replace(/^#/, "").replace(/[_-]+/g, " ").trim() || value;
    return {
      value,
      count,
      group,
      label: label.charAt(0).toUpperCase() + label.slice(1),
    };
  });
  return [
    { value: "", label: "All topics", count: cards.length },
    ...tags.sort(
      (a, b) =>
        groups.indexOf(a.group) - groups.indexOf(b.group) ||
        a.label.localeCompare(b.label),
    ),
  ];
}
export function Picker({
  label,
  value,
  items,
  onOpen,
  icon,
  onChange,
  hint,
  children,
  disabled,
}: {
  label: string;
  value: string;
  items: Choice[];
  onOpen?: () => void;
  icon: IconName;
  onChange: (v: string) => void;
  hint?: string;
  children?: React.ReactNode;
  disabled?: boolean;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const [query, filter] = useState("");
  const selected = items.find((i) => i.value === value)?.label ?? value;
  const [expanded, expand] = useState(false);
  const visible =
    icon === "tag" && !expanded
      ? []
      : items.filter((i) =>
          (i.label + " " + (i.search ?? i.value))
            .toLowerCase()
            .includes(query.trim().toLowerCase()),
        );
  React.useLayoutEffect(() => {
    const dialog = ref.current;
    if (!dialog?.open || icon !== "tag") return;
    if (!dialog.contains(document.activeElement))
      dialog.querySelector("input")?.focus();
    else if (document.activeElement?.matches("button"))
      document.activeElement.scrollIntoView({ block: "nearest" });
  }, [items, icon]);
  function open(e: React.MouseEvent) {
    const dialog = ref.current!,
      rect = e.currentTarget.getBoundingClientRect();
    expand(true);
    dialog.showModal();
    onOpen?.();
    function position() {
      dialog.style.left =
        Math.max(8, Math.min(rect.left, innerWidth - dialog.offsetWidth - 8)) +
        "px";
      dialog.style.top =
        Math.max(
          8,
          Math.min(rect.bottom + 5, innerHeight - dialog.offsetHeight - 8),
        ) + "px";
    }
    position();
    const observer = new ResizeObserver(position);
    observer.observe(dialog);
    dialog.addEventListener("close", () => observer.disconnect(), {
      once: true,
    });
    (
      dialog.querySelector<HTMLElement>("input") ??
      dialog.querySelector<HTMLElement>("[aria-pressed=true]")
    )?.focus();
  }
  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        className={"pick " + icon}
        disabled={disabled}
        aria-label={label}
        title={label + " · " + selected}
        onClick={open}
      >
        <Icon name={icon} />
        <span>{selected}</span>
        <Icon name="down" />
      </button>
      <dialog
        className={icon === "tag" ? "topic-menu" : undefined}
        ref={ref}
        aria-label={label}
        onClose={() => {
          filter("");
          expand(false);
        }}
        onClick={(e) => {
          if (e.target !== e.currentTarget) return;
          const r = e.currentTarget.getBoundingClientRect();
          if (
            e.clientX < r.left ||
            e.clientX > r.right ||
            e.clientY < r.top ||
            e.clientY > r.bottom
          )
            e.currentTarget.close();
        }}
        onKeyDown={(e) => {
          if (e.key === "Escape") {
            e.preventDefault();
            e.currentTarget.close();
            return;
          }
          if (!["ArrowUp", "ArrowDown"].includes(e.key)) return;
          e.preventDefault();
          const buttons = Array.from(
            e.currentTarget.querySelectorAll<HTMLButtonElement>(
              "button:not(:disabled)",
            ),
          );
          const i = buttons.indexOf(
            document.activeElement as HTMLButtonElement,
          );
          if (!buttons.length) return;
          const step = e.key === "ArrowUp" ? -1 : 1;
          buttons[
            ((i < 0 && step < 0 ? 0 : i) + step + buttons.length) %
              buttons.length
          ].focus();
        }}
      >
        <strong>{icon === "tag" ? "Interviews and topics" : label}</strong>
        {icon === "tag" && (
          <input
            type="search"
            placeholder="Company, date, role or topic"
            aria-label="Find topic"
            value={query}
            onChange={(e) => filter(e.target.value)}
          />
        )}
        <div className="options">
          {visible.map(
            ({ value: v, label: title, count, group, detail, origin }, i) => (
              <React.Fragment key={v}>
                {group && group !== visible[i - 1]?.group && (
                  <small>{group}</small>
                )}
                <button
                  type="button"
                  aria-pressed={v === value}
                  title={
                    detail ? title + " · " + detail : (visible[i].search ?? v)
                  }
                  aria-label={
                    origin
                      ? [
                          title,
                          origin,
                          detail,
                          count === undefined
                            ? ""
                            : count + (count === 1 ? " card" : " cards"),
                        ]
                          .filter(Boolean)
                          .join(" · ")
                      : undefined
                  }
                  data-testid={
                    origin
                      ? count === undefined
                        ? "available-topic"
                        : "active-topic"
                      : undefined
                  }
                  onClick={() => {
                    onChange(v);
                    ref.current?.close();
                  }}
                >
                  <span>
                    {title}
                    {detail && <small className="preparation">{detail}</small>}
                  </span>
                  {count != null && <small>{count}</small>}
                  {v === value && <Icon name="check" />}
                </button>
              </React.Fragment>
            ),
          )}
          {!visible.length && <p>No matching topics.</p>}
        </div>
        {children}
        {hint && <p>{hint}</p>}
      </dialog>
    </>
  );
}
export function elapsed(ms: number) {
  const s = Math.floor(ms / 1000),
    h = Math.floor(s / 3600);
  return (
    (h ? h + ":" : "") +
    [Math.floor(s / 60) % 60, s % 60]
      .map((n) => String(n).padStart(2, "0"))
      .join(":")
  );
}
