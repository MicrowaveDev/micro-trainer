import React, { useEffect, useRef, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { Icon } from "./controls";

const total = 215_410_370;
export function useSuggestions(restore: boolean) {
  const [installed, mark] = useState("");
  const [manual, select] = useState("");
  const [damaged, damagedFiles] = useState(false);
  const [message, report] = useState("");
  const [progress, update] = useState<number>();
  const [removing, remove] = useState(false);
  const [checked, markChecked] = useState(false);
  const checking = restore && !checked;
  const [expanded, expand] = useState(false);
  const [detach, confirmDetach] = useState(false);
  const requested = useRef(false);
  const downloading = progress !== undefined;
  const busy = downloading || removing;
  useEffect(() => {
    if (!restore || requested.current) return;
    requested.current = true;
    invoke<string | null>("suggestion_files")
      .then((path) => mark(path ?? ""))
      .catch((e) => {
        damagedFiles(true);
        report(String(e));
      })
      .finally(() => markChecked(true));
  }, [restore]);

  async function install() {
    report("");
    expand(true);
    update(0);
    const channel = new Channel<number>();
    channel.onmessage = update;
    try {
      const path = await invoke<string>("install_suggestions", {
        progress: channel,
      });
      mark(path);
      select("");
      confirmDetach(false);
      damagedFiles(false);
    } catch (e) {
      report(String(e));
    } finally {
      channel.onmessage = () => {};
      update(undefined);
      requestAnimationFrame(() =>
        document
          .querySelector<HTMLButtonElement>("#suggestion-setup button")
          ?.focus(),
      );
    }
  }
  async function clear() {
    remove(true);
    try {
      const removed = await invoke<boolean>("remove_suggestions", { detach });
      if (!removed) {
        mark("");
        damagedFiles(true);
        confirmDetach(true);
        report(
          "Cannot verify ownership. Forgetting this setup leaves the files untouched.",
        );
        return;
      }
      confirmDetach(false);
      if (manual === installed) select("");
      mark("");
      damagedFiles(false);
      report("");
    } catch (e) {
      mark("");
      damagedFiles(true);
      report(String(e));
    } finally {
      remove(false);
    }
  }
  function removal(locked: boolean) {
    return (
      (installed || damaged) && (
        <button disabled={locked || busy} onClick={clear}>
          {removing
            ? "Removing…"
            : detach
              ? "Forget suggestion setup"
              : "Remove suggestion files"}
        </button>
      )
    );
  }
  return {
    management(locked: boolean) {
      if (!installed && !damaged) return null;
      return (
        <div className="pack-options">
          <small>
            Live suggestions · {damaged ? "Check files" : "Downloaded"}
          </small>
          {message && <small role="alert">{message}</small>}
          {removal(locked)}
        </div>
      );
    },
    checking,
    path: manual || installed,
    busy,
    select,
    controls(
      eligible: boolean,
      locked: boolean,
      choose: () => void,
      label = "During speech setup",
    ) {
      if (!eligible && !installed && !manual && !damaged && !busy) return null;
      if (downloading)
        return (
          <>
            <progress
              value={progress}
              max={total}
              aria-label="Suggestion download"
            />
            <div className="download-status">
              <small role="status">
                {progress === total
                  ? "Checking files…"
                  : Math.floor((progress! * 100) / total) + "% downloaded"}
              </small>
              <button
                autoFocus
                onClick={() =>
                  invoke("cancel_suggestions").catch((e) => report(String(e)))
                }
              >
                Cancel
              </button>
            </div>
            {message && <small role="alert">{message}</small>}
          </>
        );
      return (
        <details
          className="models"
          id="suggestion-setup"
          open={expanded}
          onToggle={(event) => {
            const target = event.currentTarget;
            expand(target.open);
            if (target.open) target.scrollIntoView({ block: "nearest" });
          }}
        >
          <summary>
            {label} <Icon name="down" />
          </summary>
          <div className="pack-options">
            {checking && <small role="status">Checking local files…</small>}
            {message && <small role="alert">{message}</small>}
            {(installed || manual) && (
              <small>
                {manual
                  ? "Local folder selected · Checked at Start"
                  : "Downloaded · Checked again at Start"}
              </small>
            )}
            {eligible && !checking && !manual && (!installed || message) && (
              <>
                <small>
                  215.4 MB · E5 from Hugging Face and ONNX Runtime from npm.
                  Start runs the verified runtime locally.
                </small>
                <button
                  className="primary"
                  disabled={locked || busy}
                  onClick={install}
                >
                  {message ? "Retry download" : "Download & enable"}
                </button>
              </>
            )}
            {removal(locked)}
            {(eligible || manual) && (
              <details
                className="models"
                onToggle={(event) => {
                  if (event.currentTarget.open)
                    event.currentTarget.scrollIntoView({ block: "nearest" });
                }}
              >
                <summary>
                  Advanced <Icon name="down" />
                </summary>
                <div className="pack-options">
                  <small>
                    Choose a trusted folder with ort.dylib and the e5 model and
                    tokenizer.
                  </small>
                  {manual && <small>{manual}</small>}
                  {manual && installed && (
                    <small>Clear the folder to use the download again.</small>
                  )}
                  <button
                    id="early-pack"
                    disabled={locked || busy}
                    onClick={choose}
                  >
                    {manual
                      ? "Change offline E5 pack"
                      : "Choose offline E5 pack"}
                  </button>
                  {manual && (
                    <button
                      disabled={locked || busy}
                      onClick={() => select("")}
                    >
                      Clear pack
                    </button>
                  )}
                </div>
              </details>
            )}
          </div>
        </details>
      );
    },
  };
}
