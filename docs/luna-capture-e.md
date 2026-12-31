# Stage E · Standard recording for new Luna experiments

Base 7f0ae47 including stage C. Stage D is pending in #126. Supply a reusable opt-in recording path for future experiment scripts. No provider calls, keys, private archives, live app logging, new dependencies or separate service. Keep the existing desktop batch, historical 6×30 replay and billing controls intact.

## Protocol

1. Reuse an existing experimental request builder and the stage C Rust reader. The session owns a small Python standard-library recorder with tests under experiments, a test-only Rust bridge if needed and usage in the experiment README. Coordinator owns this plan, links, integration and publication.
2. Before dispatch, freeze version, experiment revision, synthetic versus authorized origin, case and variant, reference fingerprint, ordered stable source identities and exact request body bytes. Reserve once in a new private location outside Git. Store the original successful HTTP response body bytes before parsing, plus checksums and a completion marker. Keep credentials, headers, raw error logs and private material out of Git and console output. Leave interrupted attempts unresolved. Never retry, replace, synthesize missing data or silently spend. External authorization, ledger and budget remain mandatory for actual calls.
3. Demonstrate a runnable offline example through that recording path with injected synthetic responses for card, cited draft and decline. Verify fresh reads against independent request bytes and ordered IDs. Detect changed inputs, duplicate attempts, missing or altered files and interrupted capture. Replay a small variable-sized capture through the Rust reader using existing decision checks. Keep expected effects independent of outputs. Retain the link to frozen references and answer fingerprint for D. No new quality scorer or second parser.
4. Coordinator verifies both success and failure cases, runs focused tests and desktop tests, records counts and limits. Use temporary synthetic data only. Do not claim production capture, provider validation or fresh semantic grades.

## Scope review · #127

Reserve a case/variant exclusively per run before invoking the injected byte transport, even if a later request differs. Use owner-only storage on POSIX. Pass exactly the saved request bytes. Write completion last, even for an invalid 2xx payload. Suppress sensitive exception details. Count dispatches and demonstrate interruption without retry. Include a fourth malformed response and changed reference and source-order controls. Share bounded checksum reading and observe in Rust, keeping the six historical groups unchanged. Do not invent strict labels. The raw response checksum proves file integrity only. Stage D still requires a separately bound answer and semantic review.

## Results · #127

Astra Medium delivered becf3ea after the scope review. The coordinator repeated the [offline demo and checks](../experiments/luna-single-call/README.md). Four synthetic dispatches produced four verified captures. Independent rereads recovered the exact request and response bytes. The Rust reader matched all four frozen expectations.

| Input | Observed reader outcome |
| --- | --- |
| Prepared answer | Card at position 2 |
| Two claims | Draft with separate citations to positions 2 and 9 |
| Missing detail | Valid abstention |
| Truncated JSON in a successful transport response | Completed capture, rejected by the reader |

- Python passed 21 tests including eight recording checks. The desktop suite passed 63 tests with four opt-in checks ignored. The new Rust replay passed separately. Formatting and whitespace checks passed.
- A separate race with eight contenders for one case and variant in one run reached the synthetic transport once. Changes to revision, origin, reference, source order or request failed verification and could not trigger another dispatch. A timeout, HTTP error or response over 96 KiB left an unresolved reservation.
- The previous reader accepted a synthetic manifest of six groups of 30 and rejected a missing group and altered bytes. No personal archives were opened. No paid calls occurred.

## Adoption

Use the helper explicitly in future experiment scripts. Keep the independent plan, grading references and spending ledger outside Git. Only a verified capture can be reused. For D, bind a separate assessment to the parsed answer fingerprint and the original evidence. The demo proves capture and reader behavior with an injected transport. It does not validate provider behavior, request equivalence with Live, or semantic quality. The existing typed batch does not automatically record these files.
