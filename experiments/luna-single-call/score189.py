"""Offline, paired scoring of the frozen 189-case Luna diagnostic."""

import json
import sys
from collections import Counter
from pathlib import Path

import compat
import contract


PILOT = {"direct": 6, "composite": 9, "negative": 9}
STYLES = ("near", "distant", "conversational")
GROUPS = {**PILOT, **dict.fromkeys((*STYLES, "hard", "unrelated"), 33)}
FIELDS = {"id", "group", "candidates", "expected", "raw"}
EXPECTED_SIZE = {"negative": 0, "direct": 1, "composite": 2}


def category(group):
    if group in STYLES:
        return "direct"
    if group in ("hard", "unrelated"):
        return "negative"
    return group


def valid_ids(ids, size):
    return (type(ids) is list and len(ids) == size
            and all(type(i) is int and 1 <= i <= 33 for i in ids)
            and len(set(ids)) == size)


def validate(rows):
    if type(rows) is not list or len(rows) != 189:
        raise ValueError("expected 189 cases")
    for number, row in enumerate(rows, 1):
        if (type(row) is not dict or row.keys() != FIELDS
                or row["id"] != f"q{number:03d}"
                or type(row["group"]) is not str or row["group"] not in GROUPS
                or (number <= 24) != (row["group"] in PILOT)
                or not valid_ids(row["candidates"], 10)
                or not valid_ids(row["expected"], EXPECTED_SIZE[category(row["group"])])
                or not (row["raw"] is None or type(row["raw"]) is str)):
            raise ValueError(f"invalid row {number}")
    if Counter(row["group"] for row in rows) != GROUPS:
        raise ValueError("invalid cohort sizes")
    for style in STYLES:
        if len({r["expected"][0] for r in rows if r["group"] == style}) != 33:
            raise ValueError("duplicate paraphrase target")


def read_pair(raw):
    try:
        body = raw.encode("utf-8")
    except UnicodeError:
        return None, None, "invalid_response"
    try:
        strict = contract.parse(body)
    except ValueError:
        strict = None
    try:
        tolerant, rule = compat.parse(body)
    except compat.ResponseError:
        tolerant, rule = None, "invalid_response"
    except ValueError:
        tolerant, rule = None, "invalid_output"
    return strict, tolerant, rule


def classify(row, result):
    if result is None:
        return {"outcome": "technical_invalid"}
    expected, candidates = row["expected"], row["candidates"]
    if result["kind"] == "abstain":
        return {"outcome": "false_abstention" if expected else "correct_abstention"}
    if result["kind"] == "card":
        card = candidates[result["choice"] - 1]
        outcome = "exact_card" if expected == [card] else "wrong_card"
        return {"outcome": outcome if expected else "false_card", "card": card}
    citations = [[candidates[i - 1] for i in claim["sources"]] for claim in result["claims"]]
    return {"outcome": "draft" if expected else "false_draft", "citations": citations,
            "missing_expected": sorted(set(expected).difference(*citations))}


def counts():
    return Counter(dict.fromkeys((
        "total", "unsent", "attempted", "valid", "technical_invalid", "exact_card",
        "wrong_card", "false_card", "draft", "false_draft", "correct_abstention",
        "false_abstention", "false_accept", "drafts_for_review", "composite_both_cited",
    ), 0))


def tally(bucket, decision, kind):
    bucket["total"] += 1
    outcome = decision["outcome"]
    bucket[outcome] += 1
    if outcome == "unsent":
        return
    bucket["attempted"] += 1
    bucket["valid"] += int(outcome != "technical_invalid")
    bucket["false_accept"] += int(outcome in ("false_card", "false_draft"))
    if "citations" in decision:
        bucket["drafts_for_review"] += 1
        if kind == "composite" and not decision["missing_expected"]:
            bucket["composite_both_cited"] += 1


def score(rows):
    validate(rows)
    reports = {name: {"all": counts(), "groups": {}, "categories": {}}
               for name in ("strict_v1", "compat")}
    paired = Counter(dict.fromkeys(("both_invalid", "agree_valid", "rescued",
                                    "changed_valid", "lost_valid", "unsafe_changes",
                                    "unsafe_rescues"), 0))
    rules, review = Counter(), []
    for row in rows:
        group = row["group"]
        kind = category(group)
        if row["raw"] is None:
            first = second = {"outcome": "unsent"}
        else:
            strict, tolerant, rule = read_pair(row["raw"])
            rules[rule] += 1
            first, second = classify(row, strict), classify(row, tolerant)
            if strict is None:
                pair = "both_invalid" if tolerant is None else "rescued"
            elif tolerant is None:
                pair = "lost_valid"
            else:
                pair = "agree_valid" if strict == tolerant else "changed_valid"
            paired[pair] += 1
            if pair in ("lost_valid", "changed_valid"):
                paired["unsafe_changes"] += 1
            if pair == "rescued" and second["outcome"] in ("wrong_card", "false_card", "false_draft"):
                paired["unsafe_rescues"] += 1
            if pair != "agree_valid" or first["outcome"] not in ("exact_card", "correct_abstention"):
                review.append({"id": row["id"], "rule": rule, "pair": pair,
                               "strict_v1": first, "compat": second})
        for name, decision in (("strict_v1", first), ("compat", second)):
            report = reports[name]
            tally(report["all"], decision, kind)
            tally(report["groups"].setdefault(group, counts()), decision, kind)
            tally(report["categories"].setdefault(kind, counts()), decision, kind)
    return {**reports, "paired": paired, "compat_rules": rules, "review": review}


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: python3 -B score189.py INPUT.json")
    try:
        rows = contract._load(Path(sys.argv[1]).read_text(encoding="utf-8"))
        report = score(rows)
    except (OSError, ValueError):
        sys.exit("Cannot read or validate the private 189-case input.")
    print(json.dumps(report, sort_keys=True))


if __name__ == "__main__":
    main()
