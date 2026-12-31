# Stage D · Comparing historical answer quality

Base 7f0ae47 including [stage C](luna-replay-c.md). Compare 180 unique settled decisions in six groups of 30 against frozen references and saved human or agent assessments. No new model evaluation. No new calls, dependencies, desktop changes, archive edits, general framework or public private-data fixtures.

## Protocol

1. Coordinator freezes the scope and checks published baselines. The implementation session reuses the C preparation and reader test. Work offline. Use a private adapter outside Git to join frozen cases, required facts, source order, result rows and archived grades. Verify digests when available, unmask via the recorded maps, compare graded answers to the originals, and reject missing, duplicate or mismatched rows. Record limits of provenance. Never execute archived study code. Retain the private adapter for reproducibility.
2. Add a small standard-library Python comparison and synthetic tests under experiments plus usage in docs/luna-testing.md. Keep the public input anonymous. Compute answerability from reference facts and available evidence where possible. Derive false and justified declines, technical failures and source eligibility separately from judgments of completeness, unsupported claims and factual credit. Use saved grades only for the same answer and evidence. Flag ungraded or changed content for review. Never infer support from citation presence.
3. Report per group readiness among sufficient contexts, credited facts, abstentions, wrong or ineligible cards, unsupported additions and invalid results where verifiable. Compare paired prompt A→B, typed A→B and typed B→simple C by matching cases and evidence within each pair. Count gains, losses and ties. Count the reused baseline once and check for grade drift. Do not mix the two question sets or impose a shared rubric across experiments.
4. Verify synthetic controls including valid but wrong source, missing evidence, unsupported addition, changed content, mismatched pairs and all-decline. Independently reconcile aggregate results against prior reports. Investigate discrepancies without modifying expectations. Coordinator owns publication of aggregate results here and command links. Publish no private paths, identifiers, answers or row-level grades.

## Reviewed acceptance · #125

Keep one comparison module and its synthetic tests. Leave Rust unchanged. Pair on question set, case and ordered evidence, allowing intentional type-label changes. Exclude ungraded rows from graded comparisons and count them explicitly. A relevant report chosen as a card can earn fact credit while remaining ineligible for display. Compare reused baseline grades separately.

Frozen published checks in study order are 16/22, 14/22, 19/22, 13/21, 18/21 and 0/21 ready. Paired gains/losses among sufficient cases are 5/0, 6/1 and 0/18. Expect two technical errors and 21 false versus nine justified declines in Simple C. These are comparison targets, never inputs to scoring.

## Results · #125

The [reader replay](luna-replay-c.md) matched all 180 decisions again. These are six groups of 30 responses on two sets of 30 questions. A sufficient case has at least one required fact and a supporting candidate for every required fact. Readiness and credited facts use sufficient contexts only. The control column counts exact original cards among interview controls.

| Study and variant | Ready | Facts | Exact controls | False declines | Justified declines | Technical errors |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Source use E](luna-use.md) | 16/22 | 25/32 | 6/6 | 4 | 8 | 0 |
| [Prompt A](luna-prompt-pair.md) | 14/22 | 24/32 | 5/6 | 3 | 8 | 1 |
| Prompt B | 19/22 | 29/32 | 4/6 | 2 | 8 | 0 |
| [Untyped A](typed-return.md) | 13/21 | 25/26 | 10/10 | 0 | 9 | 0 |
| Typed B | 18/21 | 24/26 | 10/10 | 0 | 9 | 1 |
| [Simple C](simple-luna.md) | 0/21 | 0/26 | 0/10 | 21 | 9 | 0 |

| Within-study comparison | Became ready | Lost readiness | Stayed ready | Stayed unsuitable |
| --- | ---: | ---: | ---: | ---: |
| Prompt A → B | 5 | 0 | 14 | 3 |
| Untyped A → typed B | 6 | 1 | 12 | 2 |
| Typed B → simple C | 0 | 18 | 0 | 3 |

The simplified study reused 30 typed B answers. The coordinator compared both assessments after unmasking. All readiness decisions, fact credits, sentence references and source references agreed. Explanations differed for 25 facts and notes differed on 20 responses. These wording changes had no scoring impact. The baseline contributes once to the 180 responses.

## Error attribution and decision

| Group | Wrong card | Ineligible report as card | Unsupported content |
| --- | ---: | ---: | ---: |
| Source use E | 0 | 0 | 2 |
| Prompt A | 0 | 1 | 2 |
| Prompt B | 0 | 1 | 0 |
| Untyped A | 0 | 6 | 1 |
| Typed B | 1 | 0 | 1 |
| Simple C | 0 | 0 | 0 |

Counts are per response. A wrong card lacks a match to any required fact. A report excerpt may support the answer but cannot be displayed as a prepared card. Unsupported content follows each study's saved rubric. The source-use review includes a change in the meaning of a measurement.

Prompt B gained five ready answers but lost one exact control. Typed B improved display readiness while losing one previously ready case and one credited fact. Simple C removed the invalid result by declining every question. Keep the desktop policy unchanged. For the next study, require separate checks for exact controls, previously ready cases, unsupported claims and invalid decisions before considering a rollout.

## Verification and limits

Astra Medium delivered 355b83d after review. The coordinator independently checked reference coverage, grade mappings, paired transitions and the reused baseline, repeated the private replay and ran the [comparison and seven synthetic tests](luna-testing.md). All 180 decisions matched stage C. All six groups matched published readiness, with zero excluded rows. The desktop suite passed 63 tests with three opt-in tests ignored. No paid calls.

The private adapter verifies captured decisions and review mappings. Credit requires a saved judgment and a matching sentence and admissible cited source. Later reviews lack a separate completeness field, so the adapter uses full fact credit and checks the final result against saved readiness. This recomputes historical scores without independently judging new wording. Missing or changed reviews require a new assessment. The retained local files are necessary to repeat the historical run. Only synthetic tests and aggregate findings are public.
