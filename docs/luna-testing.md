# Testing Luna changes

Run these checks from the repository root with cached Rust dependencies. They use synthetic inputs and need no key, model or provider.

```sh
cargo test --locked --offline --manifest-path src-tauri/Cargo.toml luna::fixtures
cargo test --locked --offline --manifest-path src-tauri/Cargo.toml
```

## Choose the evidence

- **Suggestion bug** — Reproduce it in [fixtures.rs](../src-tauri/src/luna/fixtures.rs) before fixing it. Freeze the question, candidate order and expected effect independently of the simulated reply. Expect a card or per-claim sources by (document key, block key), or a justified decline. Check the original text at each one-based request position. The all-decline control must flag both supported cases and accept the unsupported one.
- **Response handler** — Cover valid and malformed envelopes in the [contract tests](../src-tauri/src/luna/contract.rs) and verify resolved effects in the fixtures. For Live changes, also run the [mock IPC checks](../README.md#verify) for late results and visibility. A historical envelope alone can test the reader. [Exact replay](luna-fixture-review.md#when-to-add-real-replay) also requires verified request identity, ordered source mapping and independent expectations. Report gaps without fetching replacements.
- **Retrieval** — Measure coverage and rank against frozen relevant sources in the [offline study](../experiments/grounded-drafts/README.md). Its pool differs from desktop search. The [dry typed batch](../README.md#offline-typed-comparison) checks desktop wiring with a fixed first choice.
- **Prompt or model** — Follow the [paired study](luna-prompt-pair.md). Freeze questions, ordered evidence, acceptable answers, unsupported controls and scoring rules before viewing outputs. Only fresh, separately authorized runs can test changed instructions. The operator masks and shuffles variants. An independent reviewer checks completeness and support for each claim before unmasking.

## Private response replay

For [stage C](luna-replay-c.md), set `MT_REPLAY_DIR` to the authorized private directory containing the local preparation script. Run both steps together so failed verification stops the replay.

```sh
export PATH="$HOME/.cargo/bin:$PATH" CARGO_PROFILE_TEST_DEBUG=0
python3 -I "${MT_REPLAY_DIR:?}/prepare.py" &&
MT_LUNA_REPLAY="$MT_REPLAY_DIR/manifest.json" cargo test --locked --offline --manifest-path src-tauri/Cargo.toml luna::contract::replay::historical_responses -- --ignored --exact --nocapture
```

Preparation checks frozen request hashes, ordered source ID lists, unique settlements and response checksums. The private JSON contains six arrays of 30 rows in study order (E, A/B, A/B, C). Each row supplies the original file path, settlement SHA-256 as 32 bytes, candidate count, archived strict flag and expected outcome. Rust rechecks the bytes before decoding and compares decisions, choices and ordered citations per claim. Report the reader rule separately from archived strictness. Acceptance alone establishes neither exact desktop replay nor factual support.

## Offline answer quality

Run the [stage D](luna-quality-d.md) synthetic controls from the repository root with Python 3.9 or later.

```sh
python3 -B -m unittest discover -s experiments/luna-quality
```

For an authorized historical comparison, first complete both private replay commands above. Set `MT_QUALITY_DIR` to the separate private directory containing the retained adapter and its verification pins. Run from the same repository root.

```sh
python3 -IB "${MT_QUALITY_DIR:?}/compare.py"
```

The adapter verifies the recorded mappings and supplies anonymous objects to [quality.py](../experiments/luna-quality/quality.py). Bind each review to its original decision, including the answer fingerprint, question set, case, frozen facts and ordered evidence. Keep source identity stable across presentation label changes. Supply one proof per credited fact as a one-based sentence number and admissible source identity. Use `None` for a denied fact or omit the entire review for an ungraded response.

`group` returns an index and totals. Missing or changed reviews increment `excluded`. Use `graded_sufficient` and `graded_facts` as denominators. A technical failure with a recorded rejection counts as a failed outcome. A report can earn credit but cannot be displayed as a card. `paired` compares two indexes and rejects mismatched cases or evidence. Count a reused baseline once and compare its reviews separately.

Fact credit and unsupported claims come from saved judgments. Where a separate completeness judgment is absent, require credit for every fact. Check computed readiness against the archived outcome. Neither citation checks nor matching totals establish entailment independently.

## Report

Give revisions, check or study, evidence type and case counts. Include expected and observed effects for synthetic failures. For comparisons report paired gains and losses, false declines, justified declines, unsupported answers, technical failures and missing evidence separately. State what remains unverified. Keep private questions, sources, captures, mappings and individual scores outside Git. Share only aggregates for private studies.

## Authorized experiment replay

After private capture verification, use a trusted run directory containing a private rows.json array with folder, sha256 (32 byte values), candidates and expected decision per attempt. Verify completeness against the independent ledger beforehand. The ignored test checks authorized origin, response bytes and decision structure. Check experiment-specific source eligibility and semantic support separately. This offline command makes no requests.

```sh
MT_LUNA_AUTHORIZED="${RUN_DIR:?}" cargo test --locked --offline --manifest-path src-tauri/Cargo.toml luna::contract::replay::authorized_capture -- --ignored --exact --nocapture
```

## Knowledge Pack ranking

On a supported macOS arm64 build, set `MT_E5_PACK` to an already verified local E5 directory. Run this one ignored test in a fresh process. It ranks fictional sources through E5, inspects the request locally and returns a synthetic cited draft through a fake transport. It needs no credentials. Check the process exit code after teardown. This cannot measure provider answer quality.

```sh
cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --features whisper-cpu luna::worker::knowledge_offline_rank -- --ignored --exact
```
