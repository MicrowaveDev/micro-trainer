import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Icon } from "./controls";
import { Help, Switch } from "./settings";

export type Review =
  | { status: "saved"; count: number }
  | { status: "empty" }
  | { status: "failed" };

export function useReview() {
  const [enabled, setEnabled] = useState(() => {
    try {
      return localStorage.getItem("sessionReview") === "on";
    } catch {
      return false;
    }
  });
  const [warning, warn] = useState("");
  function change(on: boolean) {
    setEnabled(on);
    try {
      localStorage.setItem("sessionReview", on ? "on" : "off");
      warn("");
    } catch {
      warn("This change lasts until you quit. Check the switch next time.");
    }
  }
  return {
    enabled,
    controls: (
      <>
        <div className="with-help">
          <Switch label="Save session reviews" on={enabled} change={change} />
          <Help
            label="Session review"
            text="For typed and final Call questions with Local JSON or interviews. Includes interrupted searches, topics, timing and source hashes. Drafts can retain facts after pack removal. Turning this off keeps past reviews in ~/MicroTrainer/review. Your system may sync files."
          />
        </div>
        {warning && <p role="alert">{warning}</p>}
        <small>
          Stop saves missed questions, answers and AI drafts locally until you
          delete the session folder.
        </small>
        <Access current={false} />
      </>
    ),
  };
}

function Access({ current }: { current: boolean }) {
  const [error, setError] = useState(false);
  return (
    <>
      <button
        className={current ? "open-recording" : undefined}
        onClick={async () => {
          setError(false);
          try {
            await invoke("open_review", { current });
          } catch {
            setError(true);
          }
        }}
      >
        <Icon name="folder" /> Open review folder
      </button>
      {error && (
        <p role="alert">
          Couldn’t open reviews. Check that ~/MicroTrainer/review exists and you
          have access.
        </p>
      )}
    </>
  );
}

export function ReviewResult({ review }: { review: Review }) {
  if (review.status === "failed")
    return (
      <p role="alert">
        Review wasn’t saved. Check home folder permissions and free space before
        the next session.
      </p>
    );
  if (review.status === "empty") return <p>Nothing to review.</p>;
  return (
    <>
      <Access current />
      <small>
        {review.count} {review.count === 1 ? "question" : "questions"} saved in
        suggestions.jsonl. Delete this session’s review folder to discard it.
        Your library stays unchanged.
      </small>
    </>
  );
}
