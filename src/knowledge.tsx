import React, { useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Help } from "./settings";
import { Icon } from "./controls";

type Scope = { provider: string; mode: string; revision: string; tag: string };
export type Pack = {
  name: string;
  revision?: string;
  count: number;
  folder?: boolean;
  scoped?: boolean;
  policy?: "automatic" | "off" | "legacy";
  error?: string;
  permission?: Omit<Scope, "provider"> & { token: string };
};
function keyFor(scope?: Scope) {
  return JSON.stringify([
    scope?.provider,
    scope?.revision,
    scope?.tag,
    scope?.mode,
  ]);
}
type Action =
  "adopt" | "enable" | "disable" | "chooseFolder" | "choose" | "remove";
function manage(request: object) {
  return invoke<Pack | null>("knowledge", { request });
}
export function useKnowledge(
  scope: Scope | undefined,
  busy: boolean,
  wait: (on: boolean) => void,
  checking: boolean,
  canShare: boolean,
  notify: React.Dispatch<React.SetStateAction<string>>,
) {
  const [pack, setPack] = useState<Pack>();
  const [permission, setPermission] = useState<{
    key: string;
    token: string;
  }>();
  const [error, report] = useState("");
  const [retryWithdrawal, setRetryWithdrawal] = useState(false);
  const row = useRef<HTMLDetailsElement>(null);
  const key = keyFor(scope);
  const automatic = pack?.policy === "automatic";
  const off = pack?.policy === "off";
  const token =
    !checking && permission?.key === key ? permission.token : undefined;
  const attached = !!(pack?.folder || pack?.name);
  const broaden = canShare && !automatic && !retryWithdrawal;
  function restore(saved?: Pack) {
    if (!saved) return;
    const { permission, error, ...summary } = saved;
    setPack(summary);
    if (error) {
      report(error);
      if (summary.policy !== "automatic") notify(error);
    }
    if (permission)
      setPermission({
        key: keyFor({ provider: "folder", ...permission }),
        token: permission.token,
      });
  }
  useLayoutEffect(() => {
    if (permission && permission.key !== key) {
      setPermission(undefined);
      void manage({ action: "revoke", token: permission.token }).catch(() => {
        const message =
          "Sharing may resume after restart. Check app storage and disconnect.";
        report(message);
        if (!row.current?.open) notify(message);
      });
    }
  }, [permission, key]);
  async function started() {
    if ((!automatic && !token) || (attached && !pack?.folder)) return;
    try {
      const current = await manage({ action: "status" });
      if (!current) return;
      setPack(current);
      report(current.error || "");
      if (current.error || current.scoped === false) setPermission(undefined);
    } catch {
      report("Could not check the folder. Reopen Suggestions and retry.");
    }
  }
  async function change(action: Action) {
    if (busy) return;
    wait(true);
    try {
      const next = await manage(
        action === "remove" ? { action, revision: pack?.revision } : { action },
      );
      if (!next) return;
      if (error) notify((current) => (current === error ? "" : current));
      setRetryWithdrawal(false);
      report(next.error || "");
      setPack(next);
      setPermission(undefined);
    } catch (e) {
      if (action === "disable" || action === "remove") {
        setPermission(undefined);
        setRetryWithdrawal(true);
        setPack((old) => ({ name: "", count: 0, ...old, policy: "off" }));
      }
      report(String(e));
      if (action === "adopt" && !row.current?.open) notify(String(e));
    } finally {
      wait(false);
      if (action !== "adopt" || row.current?.open)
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
    automatic,
    off,
    restore,
    started,
    async failedStart(reason: string) {
      await started();
      if (token && reason.includes("Knowledge settings changed")) {
        setPermission(undefined);
        report(reason);
      }
    },
    adopt: () => {
      if (!off) void change("adopt");
    },
    loaded: attached,
    controls: (
      <details
        className="models requirement"
        id="knowledge"
        ref={row}
        onToggle={(e) => {
          if (e.currentTarget.open) {
            if (error) notify((current) => (current === error ? "" : current));
            e.currentTarget.scrollIntoView({ block: "nearest" });
          }
        }}
      >
        <summary>
          Knowledge Pack
          <span role="status">
            {automatic
              ? "Automatic"
              : token
                ? "This topic"
                : off
                  ? "Off by choice"
                  : "Off"}
            {error && (retryWithdrawal ? " · Retry" : " · Check setup")}
          </span>
          <Icon name="down" />
        </summary>
        <div className="pack-options">
          <div className="with-help">
            <small>
              {attached
                ? pack?.folder
                  ? "Folder"
                  : "Temporary file"
                : "~/MicroTrainer/knowledge"}
            </small>
            <Help
              label="Knowledge Pack"
              text="Start checks up to 32 visible v1 JSON files directly in the folder, 500 facts and 16 MiB total. Facts stay fixed during a session. A single file replaces the folder and stays in memory until removed or closed. Removing a source leaves sharing off."
            />
          </div>
          {attached && (
            <bdi>
              {pack?.name} · {pack?.count}{" "}
              {pack?.count === 1 ? "fact" : "facts"}
            </bdi>
          )}
          {error && <small role="alert">{error}</small>}
          {token && (
            <small>Only this interview, topic and input are approved.</small>
          )}
          {(broaden || (automatic && canShare)) && (
            <small id="pack-scope">
              OpenAI may receive current, new and edited facts across all
              interviews and topics, regardless of tags.
            </small>
          )}
          {broaden && (
            <button
              disabled={busy}
              aria-describedby="ai-disclosure pack-scope"
              onClick={() => change(off ? "enable" : "adopt")}
            >
              {off
                ? "Use facts with AI-assisted"
                : "Use facts for all interviews"}
            </button>
          )}
          {(retryWithdrawal || automatic || permission || (!off && error)) && (
            <button disabled={busy} onClick={() => change("disable")}>
              {retryWithdrawal
                ? "Retry turning sharing off"
                : "Turn sharing off"}
            </button>
          )}
          <div className="card-import">
            <button disabled={busy} onClick={() => change("choose")}>
              {attached ? "Replace pack…" : "Attach JSON…"}
            </button>
            <button disabled={busy} onClick={() => change("chooseFolder")}>
              {pack?.folder ? "Reconnect…" : "Remember folder…"}
            </button>
            {attached && (
              <button disabled={busy} onClick={() => change("remove")}>
                {pack?.folder ? "Disconnect folder" : "Remove pack"}
              </button>
            )}
          </div>
        </div>
      </details>
    ),
  };
}
