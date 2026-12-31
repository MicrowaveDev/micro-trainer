# Flat Luna contract with compatibility reading · 189-case diagnostic

Base 18d54f5 on PR #85. No product or deployment changes. Keep the [flat request](../experiments/luna-single-call/contract.py), the [reader](../experiments/luna-single-call/compat.py), existing tests and prior evidence frozen. Use the same library snapshot and title top ten, ordered as previously recorded. This measures a typed branch on known cases, not independent generalization or live display.

## Design

Use 99 single-card paraphrases (three per card), 33 hard and 33 unrelated unsupported queries from the earlier selection comparison and all 24 cases from [the single-call study](luna-single-call.md) including six direct, nine composite and nine insufficient. Freeze old IDs, exact candidate order, input and rubric hashes. Check duplicates and mappings before spending. Start with the 24 in their original order, then the 165 in original offline order. Do not feed labels, expected facts or any previous output to Luna. Repeat each case once in the new run. Score strict V1 and compatibility on the same raw responses. Compare the earlier selector on 165 and the historical two-stage run on 24 separately.

## S · Implementation session

Own only new offline evaluation files and instructions under experiments/luna-single-call. Build a reusable paired scoring tool with synthetic tests. Use only synthetic fixtures. Separate correct card, wrong card, draft, abstention and technical failure. Verify position mapping and tally parser rescues, disagreements and unsafe changes. No outside calls, private data, keys or application changes. Commit locally and return the evidence.

## C · Coordinator

Own the plan, integration, private runner and scoring. Explicit fresh permission required. At most 189 serialized requests, one per question, up to 10 Q&A pairs each, USD 0.50 total. No redirects, concurrent sends, retries or repairs. Check current rates, exact payload sizes and candidate revision. Reserve USD 0.007 before each call against actual spend and open reservations in one private ledger. Settle from confirmed token counts before proceeding. Require a serialized body under 16,000 bytes, input allowance 25,000 tokens, max 1024 output tokens, and double-rate headroom. The ceiling may stop the run early. Stop at any ambiguity, technical failure, uncertain billing, invalid output after compatibility or limit. Stop for three consecutive false abstentions on direct cases. Never count failures as abstentions. Record missing cases separately.

Evaluate direct questions strictly by exact expected card. Any draft on a direct case is a routing miss even if helpful. Require both sources and every expected fact for strict composite success. Manually check all drafted claims, alternate selections and recoveries against the scoped sources. Any non-abstention on negatives is a false acceptance. Compare identical pairs with HTTP median and nearest-rank p95, token usage, cost, strict and tolerant yield, paired wins and regressions. Report full denominators. Only consider a larger independent evaluation with all cases attempted, no unsupported claims, false accepts, wrong selections or unhandled errors, at least 102/105 exact direct cards and at least 8/9 strictly complete composites. Keep private materials out of Git. No merge.

## Preflight review · #86

Lock the 33 hard negatives under their historical labels. Check whether any have a plausible multi-card answer and report separately without changing the primary score. Join O and P once per ID and verify ten ordered positions. Use apiMs rather than application-state timings. Check every recovered card for completeness. Count consecutive direct abstentions on the direct subsequence ignoring other groups. Reserve one call at a time against the USD 0.50 grant. An up-front reservation for all calls would exceed it. No second call until settlement and validation of the first.
