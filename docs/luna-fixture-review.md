# Testing Luna suggestions with fixtures

## Decision

The [synthetic Rust suite](../src-tauri/src/luna/fixtures.rs) checks two things. Can the application interpret the response? Does the user get the expected answer with the right sources?

[Experiment #118](https://github.com/MicrowaveDev/micro-trainer/issues/118) shows why both matter. All 30 responses passed the format check. Luna declined all 30, including 21 questions with sufficient evidence. Nine abstentions were appropriate. The flat baseline produced 18 ready answers on the 21 supported questions. A parser-only check would have missed the entire regression.

## What transfers from Beauty Bot

| Observed practice | Adaptation for Micro Trainer |
| --- | --- |
| A scenario identifies initial state, ordered inputs and expected effects. A recorded reply is separate from the expectation. | Freeze the question, ordered candidates and expected outcome before inspecting replies. Use stable source IDs in expectations. |
| Replay rebuilds the request and runs the recorded response through product code. A scenario name alone cannot establish a match. | Exercise the [Rust contract](../src-tauri/src/luna/contract.rs) from request construction through decoding, parsing and resolution. Reserve exact request matching for recorded replies. |
| Missing, stale and conflicting recordings remain visible. A failed prerequisite blocks dependent turns. | Report replay coverage separately. Fail a required replay with missing evidence. Continue independent questions. |
| Recording is a separate, explicitly authorized operation with spending controls. | Keep CI offline. Never refresh a fixture on a miss or retry an uncertain paid request automatically. |

App Master provides generic lookup, blocking and summary rules. Beauty Bot owns request identity, response equivalence and checks of actual effects. Keep those decisions in Rust here. Single-question cases need no conversation simulator, database, shared Node dependency or recording service.

## Offline checks in #120

The suite uses three entries from [the sample library](../contracts/cards.json) in request order b2, b0, b1. Expectations and synthetic responses are separate. The tests call the same request builder, decoder, parser and resolver as the desktop app.

| Case | Simulated reply | Expected effect |
| --- | --- | --- |
| retry-policy | Choose position 3 | Resolve the exact original b1 card. |
| cache-and-retry | Cite positions 2 and 3 in successive claims | Preserve the text and resolve b0 then b1. |
| unknown-budget | Decline | Return No match. |

The reordered case moves b1 to position 1. The expected effects stay the same. The suite also checks a wrong in-range card, an answer to the unsupported question, repeated or unrelated evidence, and a citation beyond the request. The all-abstention negative control passes only when both supported cases are flagged and the unsupported case succeeds. This checks how a failure is detected when supplied to the test. It cannot predict the next response from Luna.

The duplicate case uses identical text and block keys from two documents. The chosen position must resolve to the expected document and block for both a card and a draft citation.

Run the five checks without credentials, E5, audio or a provider connection after caching the Rust dependencies.

```sh
cargo test --locked --offline --manifest-path src-tauri/Cargo.toml luna::fixtures
```

The existing [desktop CI](../.github/workflows/check.yml) runs them with the full Rust suite. Keep [UI tests](../tests/luna.mjs) focused on visibility, tab changes and late responses. The dry batch's fixed first choice checks wiring. The [research harness](../experiments/grounded-drafts/README.md) evaluates retrieval separately. Its wider source pool differs from the application's topic-scoped title search.

## Priorities for follow-up

| Priority | Check | Pass condition |
| --- | --- | --- |
| Next prompt experiment | Three authorized synthetic probes before the full batch | Exact original, complete cited draft and justified decline. Stop for review on a wrong outcome, invalid shape or missing evidence. |
| When reusing captures | Offline exact request replay against the production reader | Every required row matched. Report missing, ambiguous, stale and failed effects separately. |
| Before changing Live | Session and UI tests with synthetic events | No stale answer after a new question, library change or Stop. Local answers remain available during provider errors. |
| Before rollout | Frozen independent questions plus a manual claim audit | Report paired gains and losses, false declines, unsupported additions and timing separately. Preserve control cards and justified declines. |

## When to add real replay

1. For a prompt or model change, freeze answerable and unsupported controls. With explicit authorization, try a small live sample before spending the full budget. Stop if every supported control declines.
2. Keep private captures outside Git. Match the exact request body including model, instructions, schema and ordered candidates, plus the position-to-ID mapping. Exclude credentials. Treat changed inputs as stale and conflicting replies as ambiguous.
3. Compare paired outcomes on identical questions. Count supported answers, missed answers, appropriate declines, unsupported answers and technical failures separately. Review claim support manually. A valid citation can still point to unrelated evidence.

Synthetic tests detect application regressions. Historical replay tests a new handler against old outputs. Only fresh responses can show how Luna behaves under changed instructions. Use independent questions before generalizing beyond the original sample.

## Verification for #120

The five synthetic checks passed in the full Rust run (62 passed, 2 ignored). The all-decline control identified both missed answers and accepted the unsupported question's decline. The three Beauty Bot scenario adapter tests passed separately. This review used no private captures or paid requests.
