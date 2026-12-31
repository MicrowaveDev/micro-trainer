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

## Verification

The coordinator checked the earlier input hashes, one fixed 33-card projection, all historical candidate lists, and the 24 previous single-call request hashes. No normalized duplicate question was found. All required sources appeared in their respective top ten. The 33 hard cases ask for specific details absent from the approved cards. No labels were changed. The 24 pilot requests reproduced the exact earlier V1 bodies. The old selection phases O and P were disjoint, with 165 unique IDs and identical rankings. The 99 supported cases cover all 33 targets once per style.

The [offline scoring tool](../experiments/luna-single-call/SCORE189.md) was developed separately from the private runner. The frozen V1, V2 and compatibility modules were left unchanged. Both readers received identical raw bytes. The coordinator independently mapped positions and reviewed draft support against the original answers. The test did not evaluate Local arbitration, live speech or the visible result in the native window.

### Pilot observations

The 24-case pilot returned six correct prepared cards, eight complete two-source drafts and nine correct abstentions. All 16 drafted claims were supported. On Q14, both expected cards were among the candidates at positions 10 and 1, but the model abstained. On the same request the earlier single-call pilot had covered both requirements. The old two-stage run had stopped at a partial match. Q19 included the formerly missing detail. Q20, the historical mixed-output failure, now returned the correct prepared card directly. The old mixed response remains a regression fixture.

### Paired results

All 189 new responses passed strict V1. Compatibility returned identical normalized results on all 189, with zero rescues, changes or losses. The earlier recovery of Q20 does not establish a measurable advantage on this run. All 24 offline unit tests passed. Every ledger entry was reconciled with the frozen request hash, raw response, token counts, both parsers and the original position mapping.

| Cohort | Correct / attempted | Historical median / p95 ms | New median / p95 ms |
| --- | ---: | ---: | ---: |
| Near paraphrases | 33/33 | 865 / 1327 | 850 / 1328 |
| Distant paraphrases | 33/33 | 983 / 1276 | 1061 / 2211 |
| Conversational | 33/33 | 961 / 1216 | 1001 / 1570 |
| Hard unsupported | 33/33 | 1013 / 2417 | 805 / 1186 |
| Unrelated | 33/33 | 885 / 1406 | 854 / 1093 |
| Pilot direct | 6/6 | 822.5 / 1955 | 1602.5 / 2118 |
| Pilot composite | 8/9 | 2090 / 3046 | 1543 / 2035 |
| Pilot insufficient | 9/9 | 1574 / 3246 | 892 / 2186 |
| All | 188/189 | 961 / 2181 | 878 / 1916 |

Exact direct selections 105/105. Complete drafts 8/9. Correct abstentions on unsupported queries 75/75. One false abstention, no wrong cards or unsupported claims. Compared with the historical selector on 165 cases and two stages on 24, there was one strict gain (Q19), 188 ties and no strict regressions. Q14 failed in different ways. Against the 20 earlier single-call attempts, Q14 regressed and Q20 improved on raw strict scoring. With compatibility applied retrospectively, Q20 was already correct.

HTTP timing includes completed responses and excludes local retrieval and display. New responses were faster on 112 pairs with median paired change −54 ms. The 165-case median dropped from 939 to 871 ms while p95 rose from 1327 to 1570 ms. The 24-case median dropped from 1597 to 1169 ms and p95 from 3046 to 2118 ms. Comparisons are historical and use different tasks and prompts. They cannot isolate model or network variability.

All 189 requests settled with no retries, 257,516 uncached input tokens and 11,105 output tokens. Estimated USD 0.0313041 using [standard rates](https://developers.openai.com/api/docs/models/gpt-6-luna). Historical cost was USD 0.0211165 for selection and 0.0062581 for the two-stage pilot, USD 0.0273746 combined. The new pilot cost less at USD 0.0044866 but the 165 selection cases cost more at USD 0.0268175. The combined estimate rose about 14%. No invoice check. Authorization closed.

### Decision

The run meets the predeclared criteria for independent evaluation only. Keep the compatibility reader as a guard for known formats. Test fresh two-part questions, especially when one source ranks last, alongside deliberately unsupported variants. Include natural speech and verify the actual displayed result with Local arbitration before rollout. No changes to application behavior.
