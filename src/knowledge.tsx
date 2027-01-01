import React, { useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Help } from "./settings";
import { Icon } from "./controls";

export type Pack = {
  name: string;
  revision: string;
  count: number;
  folder?: boolean;
  error?: string;
  permission?: {
    token: string;
    revision: string;
    tag: string;
    mode: "device" | "typed";
  };
};
function keyFor(revision?: string, scope?: Scope) {
  return JSON.stringify([
    revision,
    scope?.provider,
    scope?.revision,
    scope?.tag,
    scope?.mode,
  ]);
}
const withdrawal =
  "Could not confirm withdrawal. Sharing may resume after restart. Check app storage and disconnect.";
type Scope = { provider: string; mode: string; revision: string; tag: string };
function manage<T>(request: object) {
  return invoke<T>("knowledge", { request });
}
export function useKnowledge(
  scope: Scope | undefined,
  library: string,
  busy: boolean,
  wait: (on: boolean) => void,
  remembered: boolean,
  checking: boolean,
  notify: React.Dispatch<React.SetStateAction<string>>,
) {
  const [pack, setPack] = useState<Pack>();
  const [permission, setPermission] = useState<{
    key: string;
    token: string;
  }>();
  const [error, report] = useState("");
  const row = useRef<HTMLDetailsElement>(null);
  const key = keyFor(pack?.revision, scope);
  function restore(saved?: Pack) {
    if (!saved) return;
    const { permission, error, ...summary } = saved;
    setPack(summary);
    if (error) {
      report(error);
      notify(error);
    }
    if (permission)
      setPermission({
        key: keyFor(summary.revision, { provider: "folder", ...permission }),
        token: permission.token,
      });
  }
  function failedStart(reason: string) {
    if (
      !pack?.folder ||
      !permission ||
      !/Knowledge|Duplicate fact IDs/.test(reason)
    )
      return;
    setPermission(undefined);
    report(reason);
    setPack({ ...pack, count: 0 });
  }
  const token =
    !checking && permission?.key === key ? permission.token : undefined;
  useLayoutEffect(() => {
    if (permission && permission.key !== key) {
      setPermission(undefined);
      void manage({ action: "revoke", token: permission.token }).catch(() => {
        report(withdrawal);
        if (!row.current?.open) notify(withdrawal);
      });
    }
  }, [permission, key]);
  function clearNotice() {
    if (error) notify((current) => (current === error ? "" : current));
  }
  async function change(
    action: "chooseFolder" | "choose" | "remove" | "allow" | "revoke",
  ) {
    if (busy) return;
    wait(true);
    clearNotice();
    report("");
    try {
      if (action === "choose" || action === "chooseFolder") {
        const next = await manage<Pack | null>({ action });
        if (next) {
          setPack(next);
          setPermission(undefined);
        }
      } else if (action === "allow") {
        const next = await manage<string>({
          action,
          revision: pack?.revision,
          scope,
        });
        setPermission({ key, token: next });
      } else {
        await manage(
          action === "remove"
            ? { action, revision: pack?.revision }
            : { action, token },
        );
        setPermission(undefined);
        if (action === "remove") setPack(undefined);
      }
    } catch (e) {
      if (action === "revoke") {
        setPermission(undefined);
        report(withdrawal);
      } else if (action === "remove") {
        setPermission(undefined);
        report(String(e));
      } else if (action === "chooseFolder" || pack?.folder)
        report(
          (pack && action === "chooseFolder" ? "Current pack kept. " : "") +
            String(e),
        );
      else
        report(
          action === "choose"
            ? (pack ? "Current pack kept. " : "") +
                "Choose a valid v1 JSON file up to 16 MiB."
            : "Could not update sharing. Check your library and try again.",
        );
    } finally {
      wait(false);
      requestAnimationFrame(() => {
        row.current?.scrollIntoView({ block: "start" });
        row.current
          ?.querySelector<HTMLButtonElement>(
            ".pack-options button:not(.help-anchor button)",
          )
          ?.focus({ preventScroll: true });
      });
    }
  }
  return {
    token,
    restore,
    failedStart,
    loaded: !!pack,
    controls: (
      <details
        className="models requirement"
        id="knowledge"
        ref={row}
        onToggle={(e) => {
          if (e.currentTarget.open) {
            clearNotice();
            e.currentTarget.scrollIntoView({ block: "start" });
          }
        }}
      >
        <summary>
          Knowledge Pack
          <span role="status">
            {token
              ? "Enabled"
              : pack?.count === 0
                ? "Check folder"
                : pack
                  ? "Loaded · Off"
                  : "Optional"}
          </span>
          <Icon name="down" />
        </summary>
        <div className="pack-options">
          <div className="with-help">
            <small>Experimental · Draft sources only</small>
            <Help
              label="Knowledge Pack"
              text="One file stays in memory until removed or closed. A folder reconnects on launch and refreshes at Start. Use up to 32 visible v1 JSON files directly inside, 500 facts and 16 MiB total. Changing cards, topic, input or AI mode turns sharing off."
            />
          </div>
          {pack && (
            <>
              <bdi>
                {pack.folder && "Folder · "}
                {pack.name}
                {!pack.folder && (
                  <>
                    {" "}
                    · {pack.count} {pack.count === 1 ? "fact" : "facts"}
                  </>
                )}
              </bdi>
              {scope && !checking && pack.count ? (
                <>
                  <small>
                    {library} ·{" "}
                    {scope.mode === "typed" ? "Typing" : "Call and typing"}
                  </small>
                  <p className="scope">
                    OpenAI may receive up to 4 facts per question after Start.{" "}
                    {pack.folder ? (
                      <>
                        All current, new and edited JSON facts qualify
                        regardless of tags.{" "}
                        {remembered
                          ? "Sharing resumes after restart for this interview, topic and input."
                          : "Sharing lasts until quit. Only remembered interviews can keep approval."}
                      </>
                    ) : (
                      "All facts qualify regardless of tags."
                    )}{" "}
                    Charges apply.
                  </p>
                  <button
                    className={token ? "" : "primary"}
                    disabled={busy}
                    onClick={() => change(token ? "revoke" : "allow")}
                  >
                    {token ? "Turn sharing off" : "Allow for this topic"}
                  </button>
                </>
              ) : (
                <small>
                  Sharing is off.{" "}
                  {pack.count
                    ? "AI-assisted setup is required."
                    : "Reconnect or disconnect the folder."}
                </small>
              )}
            </>
          )}
          {error && <small role="alert">{error}</small>}
          {!pack?.folder && (
            <small>
              Remember a folder to reload its v1 JSON files across launches.
              Sharing starts off.
            </small>
          )}
          <div className="card-import">
            <button disabled={busy} onClick={() => change("choose")}>
              {pack ? "Replace pack…" : "Attach JSON…"}
            </button>
            <button disabled={busy} onClick={() => change("chooseFolder")}>
              {pack?.folder ? "Reconnect…" : "Remember folder…"}
            </button>
            {pack && (
              <button disabled={busy} onClick={() => change("remove")}>
                {pack.folder ? "Disconnect folder" : "Remove pack"}
              </button>
            )}
          </div>
        </div>
      </details>
    ),
  };
}
