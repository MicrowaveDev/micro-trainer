import React, { useLayoutEffect, useRef, useState } from "react";
import { Help } from "./settings";
import { Icon } from "./controls";

export type LunaKey = {
  source: "none" | "runtime" | "file" | "keychain" | "broken";
  available: boolean | null;
  runtime?: boolean;
};
export type KeyAction = "save" | "remove" | "file" | "runtime";

export function Selection({
  knowledge,
  credential,
  preferred,
  busy,
  blocker,
  choose,
  retry,
  update,
}: {
  knowledge: {
    loaded: boolean;
    token?: string;
    automatic: boolean;
    off: boolean;
  };
  credential: LunaKey;
  preferred: boolean;
  busy: boolean;
  blocker: string;
  choose: (mode: "local" | "assisted") => void;
  retry: () => void;
  update: (action: KeyAction, value?: string) => Promise<boolean>;
}) {
  const [pane, show] = useState(preferred);
  const [edit, setEdit] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [error, report] = useState("");
  const keyRow = useRef<HTMLDetailsElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const modes = useRef<HTMLDivElement>(null);
  const { source, available } = credential;
  const editing = edit || source === "none";
  function reset() {
    report("");
    setEdit(false);
    setConfirm(false);
    if (input.current) input.current.value = "";
  }
  function select(ai: boolean) {
    if (pane !== ai) reset();
    show(ai);
    choose(ai ? "assisted" : "local");
  }
  useLayoutEffect(() => {
    modes.current?.closest(".group")?.scrollIntoView({ block: "start" });
  }, [pane, source]);
  async function change(action: KeyAction) {
    if (busy) return;
    report("");
    const field = input.current;
    try {
      if (
        await update(
          action,
          action === "save" ? field?.value.trim() : undefined,
        )
      ) {
        reset();
        if (keyRow.current) keyRow.current.open = false;
        if (action === "remove") show(false);
        const target = modes.current;
        requestAnimationFrame(() =>
          target
            ?.querySelector<HTMLButtonElement>("[aria-pressed=true]")
            ?.focus(),
        );
      }
    } catch (reason) {
      report(
        reason === "keyRemovedPreferenceFailed"
          ? "Key deleted. Could not clear the preference. Check app folder access and retry removal."
          : reason === "Invalid API key"
            ? "Paste a single OpenAI key starting with sk-."
            : reason === "Cannot access the private key file preference."
              ? "Cannot update the key preference. Check app folder access and reopen the app."
              : action === "file"
                ? "Choose a readable file containing OPENAI_KEY."
                : action === "save" || source === "keychain"
                  ? "Could not access Keychain. Unlock it and try again."
                  : "Could not update the key preference. Try again.",
      );
      field?.focus();
    }
  }
  return (
    <>
      <div
        className="answer-sources"
        ref={modes}
        role="group"
        aria-label="Card selection"
      >
        <button
          data-testid="mode-local"
          disabled={busy}
          aria-pressed={!pane}
          onClick={() => select(false)}
        >
          Local
        </button>
        <button
          data-testid="mode-assisted"
          aria-describedby="ai-disclosure fact-disclosure"
          disabled={busy}
          aria-pressed={pane}
          onClick={() => select(true)}
        >
          AI-assisted
        </button>
      </div>
      <div className="with-help">
        <p className="scope" id="ai-disclosure">
          AI-assisted sends typed or final Call questions to OpenAI with up to
          10{" "}
          {knowledge.off
            ? "Q&A pairs."
            : "sources including up to 4 pack facts."}{" "}
          Charges apply. OpenAI may retain data.
        </p>
        <Help
          label="AI-assisted answers"
          text="Local matches cards on this device. OpenAI can select a prepared answer or draft one with references. Answers may be wrong. Start checks your knowledge folder. Each session keeps a fixed copy."
        />
      </div>
      <small id="fact-disclosure">
        {knowledge.off ? (
          "Fact sharing is off."
        ) : (
          <>
            {pane &&
              !knowledge.automatic &&
              (knowledge.token
                ? "Only this topic is approved. Select AI-assisted again for all interviews. "
                : "Facts are off. Select AI-assisted again to use them. ")}
            All current, new and edited facts{" "}
            {knowledge.loaded
              ? "from your source"
              : "in ~/MicroTrainer/knowledge"}{" "}
            qualify across topics and interviews, regardless of tags.
          </>
        )}
      </small>
      {pane && blocker && <small role="status">Local only · {blocker}</small>}
      {pane && (
        <details
          className="models requirement"
          name="prerequisite"
          id="key-setup"
          ref={keyRow}
          open={available === false}
          onToggle={(e) => {
            if (!e.currentTarget.open) reset();
          }}
        >
          <summary>
            OpenAI key
            <span
              className={available === false ? "needed" : ""}
              role={
                source === "keychain" && available === false
                  ? "alert"
                  : "status"
              }
            >
              {source === "none"
                ? "Add key"
                : source === "broken"
                  ? "Key preference unreadable"
                  : source === "file"
                    ? available
                      ? "Saved file"
                      : "Key file unavailable"
                    : source === "runtime"
                      ? "Runtime key"
                      : available === null
                        ? "Checking Keychain…"
                        : available
                          ? "Keychain"
                          : "Keychain key unavailable"}
            </span>
            <Icon name="down" />
          </summary>
          <div className="pack-options">
            {editing ? (
              <>
                <div className="key-entry">
                  <input
                    id="luna-input"
                    aria-label="OpenAI API key"
                    ref={input}
                    type="password"
                    autoComplete="new-password"
                    spellCheck={false}
                    autoCapitalize="none"
                    disabled={busy}
                    autoFocus={edit}
                    placeholder="Paste key"
                    onKeyDown={(e) => {
                      if (e.key === "Enter" && !e.nativeEvent.isComposing) {
                        e.preventDefault();
                        void change("save");
                      }
                      if (e.key === "Escape" && edit) {
                        e.preventDefault();
                        reset();
                        modes.current
                          ?.querySelector<HTMLButtonElement>(
                            "[aria-pressed=true]",
                          )
                          ?.focus();
                      }
                    }}
                  />
                  <button
                    className="primary"
                    data-testid="save-key"
                    disabled={busy}
                    onClick={() => change("save")}
                  >
                    Save key
                  </button>
                </div>
                <div className="card-import">
                  <small>Stored in macOS Keychain when saved</small>
                  {edit && (
                    <button disabled={busy} onClick={reset}>
                      Cancel
                    </button>
                  )}
                </div>
              </>
            ) : confirm ? (
              <>
                <p>
                  {source === "keychain"
                    ? "Delete the key from Keychain and switch to Local?"
                    : "Switch to Local and forget this source? External files and environment stay unchanged."}
                </p>
                <div className="card-import">
                  <button autoFocus disabled={busy} onClick={reset}>
                    Cancel
                  </button>
                  <button
                    disabled={busy}
                    data-testid="confirm-remove"
                    onClick={() => change("remove")}
                  >
                    Remove key
                  </button>
                </div>
              </>
            ) : (
              <div className="card-import">
                {source === "keychain" && available === false && (
                  <button
                    data-testid="retry-key"
                    disabled={busy}
                    onClick={() => {
                      report("");
                      retry();
                    }}
                  >
                    Retry
                  </button>
                )}
                <button
                  data-testid="replace-key"
                  disabled={busy}
                  onClick={() => {
                    reset();
                    setEdit(true);
                  }}
                >
                  Replace key
                </button>
                <button
                  data-testid="remove-key"
                  disabled={busy}
                  onClick={() => {
                    reset();
                    setConfirm(true);
                  }}
                >
                  {source === "file" ? "Forget file" : "Remove key"}
                </button>
              </div>
            )}
            {error && <small role="alert">{error}</small>}
            {!confirm && !edit && source !== "keychain" && (
              <details
                className="models"
                onToggle={(e) => {
                  if (e.currentTarget.open)
                    e.currentTarget.scrollIntoView({ block: "nearest" });
                }}
              >
                <summary>
                  Advanced key options <Icon name="down" />
                </summary>
                <div className="pack-options">
                  <small>
                    Choose a file with OPENAI_KEY. Only its path is saved. Press
                    ⌘⇧. to show hidden files.
                  </small>
                  <button
                    data-testid="choose-luna-file"
                    disabled={busy}
                    onClick={() => change("file")}
                  >
                    {source === "file"
                      ? "Change key file…"
                      : "Choose key file…"}
                  </button>
                  {credential.runtime && (
                    <button disabled={busy} onClick={() => change("runtime")}>
                      Use runtime key
                    </button>
                  )}
                </div>
              </details>
            )}
          </div>
        </details>
      )}
    </>
  );
}
