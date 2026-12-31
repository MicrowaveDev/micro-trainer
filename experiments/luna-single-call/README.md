# Luna single-call diagnostic

Run `python3 -B -m unittest -v` here with the standard library. The module
only builds a request and parses a response. This synthetic example runs offline.

```python
import json
from contract import build, parse

cards = [{"question": f"What did you paint in room {i}?",
          "answer": f"I painted door {i}."} for i in range(1, 11)]
request = build("What did you paint in rooms 2 and 9?", cards)
payload = json.dumps(request, ensure_ascii=False, sort_keys=True,
                     separators=(",", ":")).encode("utf-8")
if len(payload) > 16000:
    raise ValueError("request exceeds study limit")

draft = {"kind": "draft", "choice": 0, "claims": [
    {"sentence": "I painted door 2.", "sources": [2]},
    {"sentence": "I painted door 9.", "sources": [9]}]}
for outcome in (draft, {"kind": "card", "choice": 2, "claims": []},
                {"kind": "abstain", "choice": 0, "claims": []}):
    message = {"type": "message", "role": "assistant", "status": "completed",
               "content": [{"type": "output_text", "text": json.dumps(outcome)}]}
    raw = json.dumps({"status": "completed", "output": [message]}).encode()
    assert parse(raw) == outcome
```

These fixtures demonstrate structure only. Selecting room 2 alone would fail
the two-room question. Positions always refer to the supplied order, starting
at 1. Keep the mapping to original IDs outside the request.

Both functions raise `ValueError` on invalid input. Check HTTP success before
passing the original body bytes to `parse`. Provider metadata and optional
leading reasoning items are allowed. The final assistant message must contain
one output text. The parser enforces exact result and claim fields, exclusive
outcomes and unique citations within each claim. Review meaning, first-person
style, source support and completeness separately.

Follow the [study protocol](../../docs/luna-single-call.md) for all coordinator
checks, including preflight of every final serialized payload, usage accounting
and stopping on errors. Never retry or convert a failure to abstention.

## Proposed v2 • offline only

Use `import contract_v2 as v2` in this directory. The proposed
`v2.build(question, cards)` changes the instructions and schema. Its required
`result` uses nested `anyOf` with three disjoint shapes. Example output texts
before inclusion in a Responses message are shown below.

```json
{"result":{"kind":"card","choice":2}}
```
```json
{"result":{"kind":"draft","claims":[{"sentence":"I painted door 2.","sources":[2]}]}}
```
```json
{"result":{"kind":"abstain"}}
```

`v2.parse(raw_bytes)` checks the wrapper and exact branch fields before
supplying the absent defaults for the frozen validator. It returns the same
flat dictionary as v1 on success. A draft with any choice, an empty draft,
or unexpected fields fails even if the extra values look harmless.

The synthetic suite checks schema structure and local parsing only. Provider
acceptance, generation reliability, factual accuracy, latency and cost remain
untested. This proposal cannot repair or replace any observation from the
frozen study. Keep the two protocols separate.

## Compatibility reader

For the [V2 experiment](../../docs/luna-v2-reader.md), call
`normalized, rule = compat.parse(raw_bytes)` after checking HTTP success.
The result always has the V1 fields `kind`, `choice` and `claims`. Record
the rule separately. Run the frozen controls independently on the same bytes.

| Rule | Accepted output text | Action |
| --- | --- | --- |
| `strict_v1` | Flat object with all three valid V1 fields | Preserve the outcome |
| `strict_v2` | Sole `result` wrapper with exactly the V2 branch fields | Fill unused fields |
| `flat_omissions` | Flat object missing one or more unused fields | Fill unused fields |
| `nested_defaults` | Sole `result` wrapper with one or more explicit unused defaults | Preserve defaults and fill any missing ones |
| `mixed_draft_to_card` | Flat or nested draft with choice 1–10 and every claim citing exactly that choice alone | Return the prepared card with empty claims and count a recovery |

Only integer `0` and an empty array `[]` are neutral for unused choice and
claims respectively. A card requires choice 1–10. An ordinary draft requires
1–4 claims and no selection. Abstention requires explicit `kind` and no
selection or claims. Each claim needs a nonblank sentence and 1–10 distinct
integer positions from 1–10. Positions can recur across claims. All claims
must pass validation even when their text will be discarded.

Catch `compat.ResponseError` (a `ValueError` subclass) first for malformed
response bodies, unsuccessful envelopes, refusals or missing output text.
Other `ValueError` failures indicate invalid or ambiguous output text.
Neither failure returns an abstention. Stop without retrying. The reader
accepts the same provider metadata as V1 and rejects duplicate JSON keys,
prose wrappers, extra answer fields, null defaults and conflicting evidence.

This offline policy checks structure only. Agreement on a position cannot
establish source support or full coverage. Review the selected original card
against the question and keep any recovery separate from historical results.
The reader cannot verify HTTP status, billing or the position-to-card mapping.
