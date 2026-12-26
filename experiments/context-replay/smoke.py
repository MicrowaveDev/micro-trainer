"""Offline macOS WebView smoke using synthetic speech and scripted selector replies."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import wave


def fixture(d, whisper, silero):
    (d / "whisper.bin").symlink_to(whisper.resolve())
    (d / "silero.bin").symlink_to(silero.resolve())
    cards = Path(__file__).resolve().parents[2] / "contracts/cards.json"
    (d / "cards.json").write_text(json.dumps(json.loads(cards.read_text())[:8]))
    (d / "replay").mkdir()
    subprocess.run(["say", "-v", "Samantha", "-o", "sample.aiff", "What is a cache?"],
                   cwd=d, check=True, timeout=15)
    subprocess.run(["afconvert", "-f", "WAVE", "-d", "LEI16@16000", "-c", "1",
                    "sample.aiff", "sample.wav"], cwd=d, check=True, timeout=15)
    with wave.open(str(d / "sample.wav")) as audio:
        speech = audio.readframes(audio.getnframes())
    segment = (bytes(32000) + speech).ljust(32000 * 6, b"\0")
    for channel in ("Call", "Mic"):
        with wave.open(str(d / "replay" / (channel + ".wav")), "wb") as track:
            track.setparams((1, 2, 16000, 0, "NONE", ""))
            track.writeframes((segment * 3 if channel == "Call" else bytes(len(segment) * 3)) + bytes(96000))


def smoke(app, d):
    with subprocess.Popen([app, "--synthetic-replay", d, "whisper.bin", "--selector"],
                          env=dict(os.environ, MT_REPLAY_PIPE="1", MT_TEST_LANGUAGE="en"),
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as proc:
        watchdog = threading.Timer(45, proc.kill)
        watchdog.start()
        events = []
        calls = []
        try:
            for line in proc.stdout:
                if not line.startswith("MT "):
                    continue
                event = json.loads(line[3:])
                events.append(event)
                if event["event"] == "speech" and event["turn"]["channel"] == "Call":
                    t = event["turn"]
                    calls.append(t["turnId"])
                    reply = dict(turnId=t["turnId"], revision=t["revision"],
                                 choice="1", indices=list(range(5)))
                    if len(calls) == 1:
                        proc.stdin.write(json.dumps(reply) + "\n")
                    elif len(calls) == 2:
                        proc.stdin.write(json.dumps(dict(reply, turnId=calls[0])) + "\n")
                        proc.stdin.write(json.dumps(dict(reply, choice="SKIP")) + "\n")
                    proc.stdin.flush()
                if event["event"] == "expired":
                    proc.stdin.write(json.dumps(reply) + "\n")
                    proc.stdin.flush()
            assert proc.wait(timeout=5) == 0
        finally:
            watchdog.cancel()
            if proc.poll() is None:
                proc.kill()
    assert len(calls) == 3
    assert [v["status"] for v in events if "status" in v] == [
        "show", "stale", "skip", "timeout", "stale"], events
    assert [(v["data"]["turnId"], v["data"]["blockKey"])
            for v in events if v["event"] == "shown"] == [(calls[0], "b0")]
    print("Native synthetic replay passed")


if __name__ == "__main__":
    app, whisper, silero = map(Path, sys.argv[1:])
    with tempfile.TemporaryDirectory() as tmp:
        fixture(Path(tmp), whisper, silero)
        smoke(app, Path(tmp))
