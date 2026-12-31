import React, { useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import { Icon } from "./controls";
import { Location } from "./settings";

type Files = { model: string; silero: string };
const total = 147951465 + 885098;

export function useSpeech(apply: (pair: Files) => void) {
  const [installed, mark] = useState<Files>();
  const [message, report] = useState("");
  const [progress, update] = useState<number>();
  const [checking, check] = useState(false);
  const downloading = progress !== undefined;
  async function restore() {
    report("");
    check(true);
    try {
      const pair = await invoke<Files | null>("speech_files");
      mark(pair ?? undefined);
      if (pair || installed) apply(pair ?? { model: "", silero: "" });
    } catch (e) {
      mark(undefined);
      if (installed) apply({ model: "", silero: "" });
      report(String(e));
    } finally {
      check(false);
    }
  }
  async function install() {
    report("");
    update(0);
    const channel = new Channel<number>();
    channel.onmessage = update;
    try {
      const pair = await invoke<Files>("install_speech", { progress: channel });
      mark(pair);
      apply(pair);
    } catch (e) {
      report(String(e));
    } finally {
      channel.onmessage = () => {};
      update(undefined);
    }
  }
  async function clear(files: Files) {
    if (!managed(files) && (files.model || files.silero)) {
      apply(installed ?? { model: "", silero: "" });
      return;
    }
    check(true);
    try {
      await invoke("forget_speech");
      mark(undefined);
      report("");
      apply({ model: "", silero: "" });
    } catch (e) {
      report(String(e));
    } finally {
      check(false);
    }
  }
  function managed(files: Files) {
    return (
      installed?.model === files.model && installed.silero === files.silero
    );
  }
  return {
    restore,
    managed,
    checking,
    downloading,
    message,
    controls(files: Files, choose: (key: keyof Files) => void) {
      return (
        <>
          {!checking && !managed(files) && (
            <>
              {files.model && files.silero && (
                <b role="status">Files selected · Checked at Start</b>
              )}
              <small>149 MB · Hugging Face</small>
            </>
          )}
          {message && <small role="alert">{message}</small>}
          {checking ? (
            <small>Checking files…</small>
          ) : downloading ? (
            <>
              <progress
                value={progress}
                max={total}
                aria-label="Speech download"
              />
              <div className="download-status">
                <small role="status">
                  {progress === total
                    ? "Testing models…"
                    : Math.floor((progress! * 100) / total) + "% downloaded"}
                </small>
                <button
                  onClick={() =>
                    invoke("cancel_speech").catch((e) => report(String(e)))
                  }
                >
                  Cancel
                </button>
              </div>
            </>
          ) : (
            <>
              {managed(files) ? (
                <b role="status">Ready offline</b>
              ) : (
                <button className="primary" id="download" onClick={install}>
                  {message ? "Retry download" : "Download & set up"}
                </button>
              )}
              {message && !files.model && !files.silero && (
                <button onClick={restore}>Recheck local speech files</button>
              )}
              <details className="models" id="advanced">
                <summary>
                  Advanced <Icon name="down" />
                </summary>
                <small>
                  Use two trusted GGML files until quit. Auto and Russian
                  require multilingual Whisper.
                </small>
                <OpenModels />
                <Location
                  label="Speech model"
                  id="whisper"
                  hint="The download uses multilingual Whisper base to convert speech to text."
                  path={files.model}
                  choose={() => choose("model")}
                />
                <Location
                  label="Pause detection"
                  id="silero"
                  hint="The download uses Silero v6.2 to detect when a spoken question ends."
                  path={files.silero}
                  choose={() => choose("silero")}
                />
              </details>
              {(files.model ||
                files.silero ||
                message.includes("missing or damaged")) && (
                <button onClick={() => clear(files)}>
                  {managed(files)
                    ? "Remove downloaded models"
                    : installed
                      ? "Use downloaded models"
                      : "Clear files"}
                </button>
              )}
            </>
          )}
        </>
      );
    },
  };
}

export function OpenModels() {
  const [error, setError] = useState("");
  return (
    <>
      <button
        onClick={() => {
          setError("");
          void invoke("open_models").catch((e) => setError(String(e)));
        }}
      >
        Open models folder
      </button>
      {error && <small role="alert">{error}</small>}
    </>
  );
}
