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

## Stage E · Opt-in capture

Run from the repository root with cached Rust dependencies. Each demo creates
a private temporary run outside Git and removes it on exit. Use a trusted
system temporary directory. The examples need no key or network.

```sh
export PATH="$HOME/.cargo/bin:$PATH" CARGO_PROFILE_TEST_DEBUG=0
(cd experiments/luna-single-call && python3 -B -m unittest -v)
python3 -B experiments/luna-single-call/capture_demo.py
python3 -B experiments/luna-single-call/capture_demo.py --rust
cargo test --locked --offline --manifest-path src-tauri/Cargo.toml luna::fixtures
cargo test --locked --offline --manifest-path src-tauri/Cargo.toml
```

[The demo](capture_demo.py) freezes four cases before injecting any response.
It rebuilds the v1 requests and ordered IDs from the original plan for fresh
reads. Expect four synthetic dispatches and four verified captures. The
optional command passes anonymous folder names, response digests, candidate
counts and independent expectations to the ignored Rust test. It requires
confirmation for all rows. The desktop reader should select card 2, cite 2
then 9 in separate claims, abstain on missing color information and reject
truncated JSON. These checks cover byte fidelity and decision structure only.

### Using capture.py in a new experiment

1. Prepare one fresh, trusted, owner-only run directory outside Git. Keep the
   independent plan and reference material private. Use one `Attempt` per
   case and variant. Supply an experiment revision, explicit `synthetic` or
   `authorized` origin, stable case and variant IDs, frozen reference bytes,
   the ordered tuple of distinct (document key, block key) pairs used to
   build the request and its final serialized bytes (at most 16,000).
   Preflight every attempt with `attempt.freeze()` before starting.
2. Call `raw = record(run, attempt, send)`. The helper exclusively reserves
   the hash of the case and variant, writes the versioned freeze and exact
   request, then calls `send(request_bytes)` once. The caller must disable
   retries and redirects, send those bytes unchanged and return the HTTP
   status and original body bytes without parsing. Keep all credentials,
   headers and error details out of inputs and logs. A 2xx body up to
   96 KiB is saved verbatim, even if malformed. The final `complete.json`
   binds the freeze and response checksums. Only then parse the result.
3. Stop on any error or interruption. An oversized body, non-2xx or transport
   exception leaves the reservation unresolved. Never replace, retry or
   recreate an attempt in another run. Use `replay(run, independent_attempt)`
   for read-only verification against the original plan. Check every planned
   row. Missing or inconsistent data must stop the study.

The helper trusts the caller's plan, private filesystem and transport. POSIX
directories use mode 0700 and files 0600. On other systems enforce access
with private ACLs. Checksums detect corruption and do not authenticate the
writer. The raw response SHA-256 covers the entire envelope. Stage D must
separately fingerprint the parsed answer at grading time, bind it to the
frozen reference and attempt, and review semantic support.

Recording grants no permission to spend. Real dispatch requires separate
authorization, a budget and an external reservation and settlement ledger.
The demo provides no provider transport. It leaves the desktop batch,
historical replay and billing controls unchanged.
