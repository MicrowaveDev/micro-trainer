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
