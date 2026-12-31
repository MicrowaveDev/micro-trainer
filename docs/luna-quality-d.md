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
