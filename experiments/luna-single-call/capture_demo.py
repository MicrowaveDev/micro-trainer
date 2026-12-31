"""Offline v1 capture with frozen effects and an optional desktop reader check."""
import argparse
import os
import subprocess
import tempfile
from hashlib import sha256
from pathlib import Path

from capture import Attempt, encode, record, replay
from contract import build


def plan():
    cards = [{"question": f"What did you paint in room {i}?",
              "answer": f"I painted door {i}."} for i in range(1, 11)]
    sources = tuple(("rooms", f"door-{i}") for i in range(1, 11))
    for case, question, expected in (
        ("one", "What did you paint in room 2?", {"Card": 2}),
        ("two", "What did you paint in rooms 2 and 9?", {"Draft": [[2], [9]]}),
        ("unknown", "What color was door 2?", "Abstain"),
        ("broken", "What did you paint in room 3?", "Invalid"),
    ):
        reference = encode([question, sources, expected])
        yield Attempt("rooms-v1", "synthetic", case, "flat", reference, sources,
                      encode(build(question, cards))), expected


def replies():
    for decision in (
        {"kind": "card", "choice": 2, "claims": []},
        {"kind": "draft", "choice": 0, "claims": [
            {"sentence": "I painted door 2.", "sources": [2]},
            {"sentence": "I painted door 9.", "sources": [9]}]},
        {"kind": "abstain", "choice": 0, "claims": []},
    ):
        message = {"type": "message", "role": "assistant", "status": "completed",
                   "content": [{"type": "output_text", "text": encode(decision).decode()}]}
        yield encode({"status": "completed", "output": [message]}) + b"\r\n"
    yield b'{"status":'


def demonstrate(run):
    frozen = list(plan())
    for attempt, _ in frozen:
        attempt.freeze()
    bodies = replies()
    sent = []

    def send(data):
        sent.append(data)
        return 200, next(bodies)

    for attempt, _ in frozen:
        record(run, attempt, send)
    if sent != [a.request for a, _ in frozen]:
        raise ValueError("unexpected dispatches")
    rows = []
    rebuilt = list(plan())
    if rebuilt != frozen:
        raise ValueError("changed synthetic plan")
    for attempt, expected in rebuilt:
        raw = replay(run, attempt)
        rows.append(dict(folder=attempt.directory(run).name, sha256=list(sha256(raw).digest()),
                         candidates=len(attempt.sources), expected=expected))
    print(f"origin=synthetic dispatches={len(sent)} verified={len(rows)}", flush=True)
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust", action="store_true")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as run:
        rows = demonstrate(run)
        if args.rust:
            result = subprocess.run([
                "cargo", "test", "--locked", "--offline", "--manifest-path",
                "src-tauri/Cargo.toml", "luna::contract::replay::synthetic_capture",
                "--", "--ignored", "--exact", "--nocapture",
            ], cwd=Path(__file__).resolve().parents[2], check=True,
                stdout=subprocess.PIPE, text=True,
                env=dict(os.environ, MT_LUNA_SYNTHETIC=run,
                         MT_LUNA_SYNTHETIC_ROWS=encode(rows).decode()))
            print(result.stdout, end="")
            if f"synthetic capture verified={len(rows)}" not in result.stdout.splitlines():
                raise SystemExit("missing Rust replay confirmation")
