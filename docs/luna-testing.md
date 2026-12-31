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

## Report

Give revisions, check or study, evidence type and case counts. Include expected and observed effects for synthetic failures. For comparisons report paired gains and losses, false declines, justified declines, unsupported answers, technical failures and missing evidence separately. State what remains unverified. Keep private questions, sources, captures, mappings and individual scores outside Git. Share only aggregates for private studies.
