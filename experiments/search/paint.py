"""Score a single English synthetic desktop replay, including UI acknowledgement."""
import json
import math
import statistics
import sys
import wave
from pathlib import Path


def main(labels_path, log_path):
    labels = json.loads(labels_path.read_text())
    lines = log_path.read_text().splitlines()
    reports = [line.split(" ", 2) for line in lines if line.startswith("Replay ")]
    if len(reports) != 1 or len(labels) != 30:
        raise ValueError("Expected one desktop run and the 30 English speech labels")
    _, status, raw_path = reports[0]
    folder = Path(json.loads(raw_path))
    print("status", status, "bytes", sum(p.stat().st_size for p in folder.iterdir()))

    first = {}
    for line in lines:
        if not line.startswith("{"):
            continue
        event = json.loads(line)
        if "shownMs" in event:
            start = int(event["turnId"].split("-")[-1])
            first.setdefault(start // 6000, event)

    shown = {i: event for i, event in first.items() if event["key"] in labels[i]["keys"]}
    missing = [t["turnId"] for i, t in enumerate(labels) if t["keys"] and i not in first]
    print("wrong", len(first) - len(shown), "missing", missing)
    for previous, field in [
        ("reference", "finalMs"), ("finalMs", "resolvedMs"),
        ("resolvedMs", "shownMs"), ("reference", "shownMs"),
    ]:
        times = sorted(
            event[field] - (labels[i]["endMs"] if previous == "reference" else event[previous])
            for i, event in shown.items()
        )
        if times:
            print(previous, "to", field, "n", len(times), "median", statistics.median(times),
                  "p95", times[math.ceil(0.95 * len(times)) - 1], "ms")

    for name in ["Call", "Mic"]:
        with wave.open(str(folder / (name.lower() + ".wav"))) as got, \
                wave.open(str(labels_path.parent / (name + ".wav"))) as src:
            if (got.getparams() != src.getparams() or
                    got.readframes(got.getnframes()) != src.readframes(src.getnframes())):
                raise ValueError(f"{name} audio mismatch")
            print(name, got.getnframes(), "samples matched")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
