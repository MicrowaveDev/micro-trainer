# Stage C · Offline Luna response replay

Base 70b3bcb. Build on the [inventory](luna-fixture-ab.md) and [testing guide](luna-testing.md). Determine what the current desktop reader does with 180 original envelopes. Do not claim exact desktop replay or evaluate new model behaviour.

## Protocol

1. Coordinator freezes the four studies in chronological order. Source use 30, paired prompts 60, typed sources 60, simple format 30. Exclude reused baseline rows. One row per settled attempt. Verify request hash agreement between reservation and freeze, ordered ten distinct source IDs, unique response identity and response SHA-256 against settlement. Stop on gaps or conflicts. Never substitute, call a provider, load keys or run archived code.
2. One implementation session owns test-only Rust and a short usage section in the testing guide. Reuse decode and parse from the product with the actual candidate count. Use a small explicit private input outside Git and an ignored offline test. Compare decision kind, choice and per-claim citation positions with historical results where available. Separate archived strict flags from current reader rule and rejected envelopes. Exercise success, corruption and missing or duplicate records synthetically. No new dependencies, runtime changes, UI, replay service or general CLI.
3. Keep the study-specific input preparation local. Report only aggregates by study and variant. Retain the all-decline control, the two historical strict failures and any mismatches. Distinguish parse success from grounded answers. Do not synthesize source identities or infer exact request bytes from matching ledger hashes.
4. Coordinator verifies the diff, reruns the desktop Rust suite offline and the private replay, independently checks totals and writes results here. All 180 attempts must be accounted for. Missing or divergent results must be explained. Record limitations and next decision. Never publish personal data, raw payloads or private paths.

## Scope review · #123

Keep archive reconciliation, checksums and missing or duplicate record controls in the private preparation step. Preserve that step and independent expectations outside Git. Keep Rust to one ignored entry point in a test-only child of the contract plus a synthetic check for swapped valid citations. Read original bytes within MAX_BYTES. Do not construct fake cards for resolution. Avoid logging private data even on failure. Distinguish invalid responses, provider refusals and valid abstentions in six groups of 30. Block on archive corruption and surface unexpected decision changes as regression failures.
