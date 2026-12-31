"""Offline compatibility reader for the frozen Luna single-call experiments."""

import json

import contract as v1


class ResponseError(ValueError):
    """The provider response did not contain a successful output message."""


def parse(raw_bytes):
    """Return (flat outcome, rule) for a successful HTTP response body."""
    if type(raw_bytes) is not bytes:
        raise ResponseError("expected response bytes")
    try:
        response = v1._load(raw_bytes.decode("utf-8"))
        text = v1._output(response)
    except ValueError:
        raise ResponseError("invalid or unsuccessful response") from None

    payload = v1._load(text)
    wrapped = isinstance(payload, dict) and payload.keys() == {"result"}
    result = payload["result"] if wrapped else payload
    if not isinstance(result, dict) or not result.keys() <= {"kind", "choice", "claims"}:
        raise ValueError("invalid result fields")

    choice = result.get("choice", 0)
    if type(choice) is not int or not 0 <= choice <= 10:
        raise ValueError("invalid choice")
    mixed = result.get("kind") == "draft" and choice != 0

    # As in contract_v2, validate the local normalized copy with frozen V1.
    # A mixed draft must pass every draft check before comparing citations.
    candidate = {"choice": 0, "claims": [], **result}
    if mixed:
        candidate["choice"] = 0
    try:
        response["output"][-1]["content"][0]["text"] = json.dumps(candidate)
        normalized = v1.parse(json.dumps(response).encode("utf-8"))
    except RecursionError:
        raise ValueError("excessive nesting") from None

    if mixed:
        if any(claim["sources"] != [choice] for claim in normalized["claims"]):
            raise ValueError("conflicting draft evidence")
        return {"kind": "card", "choice": choice, "claims": []}, "mixed_draft_to_card"

    if wrapped:
        required = {"card": {"kind", "choice"}, "draft": {"kind", "claims"},
                    "abstain": {"kind"}}
        rule = "strict_v2" if result.keys() == required[normalized["kind"]] else "nested_defaults"
    else:
        rule = "strict_v1" if result.keys() == normalized.keys() else "flat_omissions"
    return normalized, rule
