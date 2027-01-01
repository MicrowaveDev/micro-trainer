import React, { useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Help } from "./settings";
import { Icon } from "./controls";

type Pack = { name: string; revision: string; count: number };
type Scope = { provider: string; mode: string; revision: string; tag: string };
function manage<T>(request: object) {
  return invoke<T>("knowledge", { request });
}
export function useKnowledge(
  scope: Scope | undefined,
  library: string,
  busy: boolean,
  wait: (on: boolean) => void,
) {
  const [pack, setPack] = useState<Pack>();
  const [permission, setPermission] = useState<{
    key: string;
    token: string;
  }>();
  const [error, report] = useState("");
  const row = useRef<HTMLDetailsElement>(null);
  const key = JSON.stringify([pack?.revision, scope]);
  const token = permission?.key === key ? permission.token : undefined;
  useLayoutEffect(() => {
    if (permission && !token) {
      setPermission(undefined);
      void manage({ action: "revoke", token: permission.token }).catch(() =>
        report("Could not confirm withdrawal. Sharing is off."),
      );
    }
  }, [permission, token]);
  async function change(action: "choose" | "remove" | "allow" | "revoke") {
    if (busy) return;
    wait(true);
    report("");
    try {
      if (action === "choose") {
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
    } catch {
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
    loaded: !!pack,
    controls: (
      <details
        className="models requirement"
        id="knowledge"
        ref={row}
        onToggle={(e) => {
          if (e.currentTarget.open)
            e.currentTarget.scrollIntoView({ block: "start" });
        }}
      >
        <summary>
          Knowledge Pack
          <span role="status">
            {token ? "Enabled" : pack ? "Loaded · Off" : "Optional"}
          </span>
          <Icon name="down" />
        </summary>
        <div className="pack-options">
          <div className="with-help">
            <small>Experimental · Draft sources only</small>
            <Help
              label="Knowledge Pack"
              text="Attach one reviewed v1 JSON file. The copy stays in memory until you remove it or quit. Replace to read edits. Reattach after reopening. Changing your library, topic, input or AI mode turns sharing off."
            />
          </div>
          {pack && (
            <>
              <bdi>
                {pack.name} · {pack.count} {pack.count === 1 ? "fact" : "facts"}
              </bdi>
              {scope ? (
                <>
                  <small>
                    {library} ·{" "}
                    {scope.mode === "typed" ? "Typing" : "Call and typing"}
                  </small>
                  <p className="scope">
                    OpenAI may receive up to 4 facts per question after Start.
                    All facts qualify regardless of tags. Charges apply.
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
                <small>Sharing is off. AI-assisted setup is required.</small>
              )}
            </>
          )}
          {error && <small role="alert">{error}</small>}
          <div className="card-import">
            <button disabled={busy} onClick={() => change("choose")}>
              {pack ? "Replace pack…" : "Attach JSON…"}
            </button>
            {pack && (
              <button disabled={busy} onClick={() => change("remove")}>
                Remove pack
              </button>
            )}
          </div>
        </div>
      </details>
    ),
  };
}
