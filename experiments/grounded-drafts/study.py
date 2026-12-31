"""Offline-only experiment. Run in a private directory outside the checkout."""
import argparse
import hashlib
import json
import math
import os
import statistics
import subprocess
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
STAGES = ("title", "full")
INPUTS = ("cards.json", "cases.json")
OUTPUTS = ("ranks.json", "timing.json")


def require(ok):
    if not ok:
        raise ValueError("Invalid fixture, ranking or digest")


def digest(root, names):
    return "".join(f"{hashlib.sha256((root / n).read_bytes()).hexdigest()} {n}\n" for n in names)


def load(root, name):
    return json.loads((root / name).read_bytes())


def nonempty(value):
    return isinstance(value, str) and bool(value.strip())


def validate(cards, cases):
    require(len(cards) == 33)
    titles = set()
    for i, card in enumerate(cards, 1):
        require(type(card["id"]) is int and card["id"] == i)
        require(nonempty(card["question"]) and nonempty(card["answer"]))
        titles.add(card["question"].strip().casefold())
    require(Counter(c["kind"] for c in cases) == {"direct": 6, "composite": 9, "negative": 9})
    ids, used = set(), set()
    for case in cases:
        key, question = case["id"], case["question"]
        require(nonempty(key) and key not in ids and nonempty(question))
        ids.add(key)
        title = question.strip().casefold()
        require(title not in titles)
        titles.add(title)
        sources, facts = case["sources"], case["facts"]
        require(isinstance(sources, list) and isinstance(facts, list))
        require(all(type(s) is int and 1 <= s <= 33 for s in sources))
        require(len(set(sources)) == len(sources) and used.isdisjoint(sources))
        used.update(sources)
        require(len(sources) == {"direct": 1, "composite": 2, "negative": 0}[case["kind"]])
        require(bool(facts) == bool(sources) and all(map(nonempty, facts)))


def evaluate(cases, ranks, timing):
    require(len(cases) == len(ranks))
    report = {"load_us": timing["load_us"]}
    for stage in STAGES:
        samples = timing[stage]["query_us"]
        require(len(samples) == len(cases) and all(type(t) is int and t > 0 for t in samples))
        stats = report[stage] = {
            "build_us": timing[stage]["build_us"],
            "n": len(samples),
            "median_us": statistics.median(samples),
            "p95_us": sorted(samples)[math.ceil(.95 * len(samples)) - 1],
        }
        for case, rank in zip(cases, ranks):
            require(case["id"] == rank["id"])
            hits = rank[stage]
            require(isinstance(hits, list) and all(type(h) is int and 1 <= h <= 33 for h in hits))
            require(len(hits) == len(set(hits)) == 10)
            if case["kind"] == "negative":
                continue
            group = stats.setdefault(case["kind"], {"complete": 0, "total": 0})
            group["total"] += 1
            group["complete"] += set(case["sources"]).issubset(hits)
    return report


def offline_env():
    return {k: v for k, v in os.environ.items()
            if not k.startswith(("OPENAI_", "MT_LUNA_"))}


def rank(root, pack):
    build = root / "build"
    build.mkdir()
    with subprocess.Popen(
        ["git", "archive", "HEAD", "contracts", "crates", "src-tauri"],
        cwd=REPO, stdout=subprocess.PIPE, env=offline_env(),
    ) as archive:
        subprocess.run(["tar", "-xf", "-", "-C", build], stdin=archive.stdout, check=True, env=offline_env())
        require(archive.wait() == 0)
    with (build / "src-tauri/src/e5.rs").open("ab") as module:
        module.write((HERE / "rank.rs").read_bytes())
    subprocess.run(
        ["cargo", "test", "--locked", "--offline", "--manifest-path", "src-tauri/Cargo.toml",
         "--features", "whisper-cpu", "--", "--exact", "e5::grounded_rank", "--ignored"],
        cwd=build, check=True,
        env=dict(offline_env(), MT_STUDY=str(root), MT_E5_PACK=str(pack.resolve()),
                 CARGO_PROFILE_TEST_DEBUG="0", CARGO_NET_OFFLINE="true"),
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--rank", type=Path, metavar="PACK")
    args = parser.parse_args()
    root = args.root.resolve()
    os.umask(0o077)
    require(root != REPO and REPO not in root.parents and not root.stat().st_mode & 0o077)
    frozen = digest(root, INPUTS)
    cases = load(root, "cases.json")
    validate(load(root, "cards.json"), cases)
    if args.rank:
        require(not any((root / n).exists() for n in (*OUTPUTS, "outputs.sha256")))
        with (root / "inputs.sha256").open("x") as out:
            out.write(frozen)
        rank(root, args.rank)
    require(frozen == (root / "inputs.sha256").read_text() == digest(root, INPUTS))
    report = evaluate(cases, load(root, "ranks.json"), load(root, "timing.json"))
    if args.rank:
        with (root / "outputs.sha256").open("x") as out:
            out.write(digest(root, OUTPUTS))
    require((root / "outputs.sha256").read_text() == digest(root, OUTPUTS))
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
