import React, { useLayoutEffect, useRef, useState } from "react";

export type Draft = {
  claims: { sentence: string; sources: number[] }[];
  sources: Record<
    number,
    { question?: string; answer: string; background?: boolean }
  >;
};

export function DraftAnswer({
  draft,
  pin,
}: {
  draft: Draft;
  pin: (scroll: number) => void;
}) {
  const [open, inspect] = useState<{ claim: number; id: number }>();
  const opener = useRef<HTMLButtonElement>(null);
  const close = useRef<HTMLButtonElement>(null);
  const scroll = useRef(0);
  useLayoutEffect(() => {
    if (open) {
      close.current?.focus({ preventScroll: true });
      close.current?.scrollIntoView({ block: "start" });
    } else if (opener.current) {
      const reader = opener.current.closest(".reading");
      if (reader) reader.scrollTop = scroll.current;
      opener.current.focus({ preventScroll: true });
      opener.current = null;
    }
  }, [open]);
  return (
    <>
      <div className="sub source">
        <small role="status">Generated · Check sources</small>
      </div>
      <article className="draft">
        {draft.claims.map(({ sentence, sources }, claim) => (
          <div key={claim}>
            {sentence}
            {sources.map((id) => (
              <button
                key={id}
                className="citation"
                aria-label={`Source ${id} for claim ${claim + 1}`}
                aria-expanded={open?.claim === claim && open.id === id}
                onClick={(e) => {
                  if (open?.claim === claim && open.id === id) {
                    inspect(undefined);
                    return;
                  }
                  opener.current = e.currentTarget;
                  if (!open)
                    scroll.current =
                      e.currentTarget.closest(".reading")?.scrollTop ?? 0;
                  pin(scroll.current);
                  inspect({ claim, id });
                }}
              >
                [{id}]
              </button>
            ))}
            {open?.claim === claim && (
              <aside aria-label={`Source ${open.id}`}>
                <button ref={close} onClick={() => inspect(undefined)}>
                  Close source {open.id}
                </button>
                <strong>
                  {draft.sources[open.id].background
                    ? "Knowledge Pack · Background fact"
                    : draft.sources[open.id].question}
                </strong>
                {draft.sources[open.id].answer}
              </aside>
            )}
          </div>
        ))}
      </article>
    </>
  );
}
