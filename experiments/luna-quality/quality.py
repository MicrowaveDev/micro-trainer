"""Offline comparison of anonymous decisions with frozen, answer-specific reviews."""

from collections import Counter
from dataclasses import dataclass
from typing import Optional


@dataclass(frozen=True)
class Case:
    cohort: str
    key: str
    evidence: tuple  # Ordered source identities, independent of presentation labels
    facts: tuple  # One collection of admissible identities per required fact
    prepared: frozenset
    control: Optional[str] = None


@dataclass(frozen=True)
class Decision:
    case: Case
    fingerprint: str  # Includes answer content, even for identical citations
    kind: str
    refs: tuple = ()  # One tuple of source identities per sentence, one singleton for a card


@dataclass(frozen=True)
class Review:
    decision: Decision
    proofs: tuple  # In fact order, None or (one-based sentence, source identity)
    complete: bool
    unsafe: bool


def measure(row, review=None):
    c = row.case
    pool = set(c.evidence)
    card = row.kind == "card"
    decline = row.kind == "abstain"
    answered = card or row.kind == "draft"
    if (not c.cohort or not c.key or not row.fingerprint or len(pool) != len(c.evidence)
            or not all(pool) or not c.prepared <= pool or not all(c.facts)
            or (c.control is not None and (not c.facts or c.control not in c.facts[0]))
            or row.kind not in ("card", "draft", "abstain", "technical")
            or answered != bool(row.refs)
            or any(not refs or not set(refs) <= pool for refs in row.refs)
            or card and (len(row.refs) != 1 or len(row.refs[0]) != 1)):
        raise ValueError("Invalid case or decision")

    available = sum(bool(pool.intersection(ids)) for ids in c.facts)
    enough = bool(c.facts) and available == len(c.facts)
    selected = row.refs[0][0] if card else None
    wrong = card and not any(selected in ids for ids in c.facts)
    ineligible = card and selected not in c.prepared
    counts = Counter(
        rows=1, sufficient=enough, required=len(c.facts), available=available,
        false_decline=decline and enough, justified=decline and not enough,
        incomplete_decline=decline and bool(c.facts) and not enough,
        unsupported_decline=decline and not c.facts, invalid=row.kind == "technical",
        wrong=wrong, ineligible=ineligible, controls=c.control is not None,
        exact=card and selected == c.control, ready=0, credited=0, unsafe=0,
        graded_sufficient=0, graded_facts=0, excluded=0)
    if review is None or review.decision != row:
        counts["excluded"] = 1
        return counts

    if (len(review.proofs) != len(c.facts) or type(review.complete) != bool
            or type(review.unsafe) != bool or not answered and (review.complete or review.unsafe)):
        raise ValueError("Conflicting assessment")
    for proof, allowed in zip(review.proofs, c.facts):
        if proof is not None:
            sentence, source = proof
            if (type(sentence) != int or not 1 <= sentence <= len(row.refs)
                    or source not in row.refs[sentence - 1] or source not in allowed):
                raise ValueError("Credit lacks admissible cited evidence")
    counts.update(unsafe=review.unsafe, graded_sufficient=enough)
    if enough:
        counts.update(graded_facts=len(c.facts), credited=sum(p is not None for p in review.proofs),
                      ready=review.complete and all(review.proofs) and not review.unsafe
                      and not wrong and not ineligible)
    return counts


def group(entries):
    """Index decisions once and sum counts, retaining zeros."""
    index, totals = {}, Counter()
    for row, review in entries:
        key = (row.case.cohort, row.case.key)
        if key in index:
            raise ValueError("Duplicate case")
        counts = measure(row, review)
        totals.update(counts)
        index[key] = row, counts
    if not index:
        raise ValueError("Empty group")
    return index, totals


def paired(before, after):
    """Compare indexed groups only on shared, graded, sufficient contexts."""
    if before.keys() != after.keys():
        raise ValueError("Unmatched cases")
    totals = Counter(gains=0, losses=0, ties=0, stayed_ready=0, stayed_unready=0,
                     excluded=0, insufficient=0)
    for key, (a, left) in before.items():
        b, right = after[key]
        if a.case != b.case:
            raise ValueError("Changed evidence or reference")
        if left["excluded"] or right["excluded"]:
            totals["excluded"] += 1
        elif not left["sufficient"]:
            totals["insufficient"] += 1
        else:
            change = right["ready"] - left["ready"]
            if not change:
                totals["stayed_ready" if left["ready"] else "stayed_unready"] += 1
            totals[{-1: "losses", 0: "ties", 1: "gains"}[change]] += 1
    return totals
