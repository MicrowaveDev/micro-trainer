# Stage C · Offline Luna response replay

Base 70b3bcb. Build on the [inventory](luna-fixture-ab.md) and [testing guide](luna-testing.md). Determine what the current desktop reader does with 180 original envelopes. Do not claim exact desktop replay or evaluate new model behaviour.

## Protocol

1. Coordinator freezes the four studies in chronological order. Source use 30, paired prompts 60, typed sources 60, simple format 30. Exclude reused baseline rows. One row per settled attempt. Verify request hash agreement between reservation and freeze, ordered ten distinct source IDs, unique response identity and response SHA-256 against settlement. Stop on gaps or conflicts. Never substitute, call a provider, load keys or run archived code.
2. One implementation session owns test-only Rust and a short usage section in the testing guide. Reuse decode and parse from the product with the actual candidate count. Use a small explicit private input outside Git and an ignored offline test. Compare decision kind, choice and per-claim citation positions with historical results where available. Separate archived strict flags from current reader rule and rejected envelopes. Exercise success, corruption and missing or duplicate records synthetically. No new dependencies, runtime changes, UI, replay service or general CLI.
3. Keep the study-specific input preparation local. Report only aggregates by study and variant. Retain the all-decline control, the two historical strict failures and any mismatches. Distinguish parse success from grounded answers. Do not synthesize source identities or infer exact request bytes from matching ledger hashes.
4. Coordinator verifies the diff, reruns the desktop Rust suite offline and the private replay, independently checks totals and writes results here. All 180 attempts must be accounted for. Missing or divergent results must be explained. Record limitations and next decision. Never publish personal data, raw payloads or private paths.

## Scope review · #123

Keep archive reconciliation, checksums and missing or duplicate record controls in the private preparation step. Preserve that step and independent expectations outside Git. Keep Rust to one ignored entry point in a test-only child of the contract plus a synthetic check for swapped valid citations. Read original bytes within MAX_BYTES. Do not construct fake cards for resolution. Avoid logging private data even on failure. Distinguish invalid responses, provider refusals and valid abstentions in six groups of 30. Block on archive corruption and surface unexpected decision changes as regression failures.

## Results · #123

The coordinator cross-checked the six groups against frozen records. Rows count unique responses, including multiple variants of the same questions. The 30 baseline responses reused by the simplified study count only in their original typed group.

| Historical variant | Card | Draft | Abstain | Invalid | Archived strict passes | Changed outcomes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Source use E](luna-use.md) | 10 | 8 | 12 | 0 | 30 | 0 |
| [Paired A](luna-prompt-pair.md) | 10 | 8 | 11 | 1 | 29 | 0 |
| Paired B | 10 | 10 | 10 | 0 | 30 | 0 |
| [Typed A](typed-return.md) | 16 | 5 | 9 | 0 | 30 | 0 |
| Typed B | 11 | 9 | 9 | 1 | 29 | 0 |
| [Simple C](simple-luna.md) | 0 | 0 | 30 | 0 | 30 | 0 |
| **Total** | **57** | **40** | **81** | **2** | **178** | **0** |

The desktop reader accepted 148 flat responses under strict_v1 and 30 nested responses under strict_v2. No compatibility recovery or provider refusal occurred. Paired A contained a card with a nonempty claims array. Typed B contained an abstention with a nonzero card choice. Both decisions contradict the contract and remained invalid. All accepted decisions matched the archived kind, selected position and ordered citation positions per claim.

The simplified variant reproduced 30 valid abstentions. The earlier assessment identified 21 missed opportunities in that group. A zero-difference replay can preserve that failure. The 97 card or draft decisions are not a count of correct or displayable answers.

## Decision

Keep the current reader. Use this baseline for handler changes and investigate any changed decisions before updating expectations. The next comparison should join outcomes with the frozen source eligibility and fact rubrics. Track wrong selections, omissions and false declines separately. This check does not grade sentence meaning, rebuild a desktop request, resolve real library identities, run E5 or exercise Live.

## Verification

The implementation session delivered 06976fb. The coordinator repeated the [private check](luna-testing.md#private-response-replay) and the default offline Rust suite. Replay passed with 180 distinct responses and no changes. The default suite passed 63 tests with three opt-in tests ignored, including this replay. A synthetic test detected swapped valid citation positions. Preparation controls rejected missing records, duplicate records, duplicate response identities and corruption. The reader also rechecks each settlement checksum immediately before parsing. No provider calls or archive edits.
