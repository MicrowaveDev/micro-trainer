# Match and Draft strategies

## T1 · Coordinator and plan review

Base main 3da9c73 after [B–D](luna-bcd.md). Keep the 24 known typed cases, fixed gold and ranking snapshots. No new retrieval, live devices, historical calls, production integration, registry or UI. Determine whether splitting selection and drafting adds useful complete answers, or just cost and conflicting suggestions. Freeze before spending.

- E Joint uses C full-text top ten. One typed request can choose a prepared answer, draft from explicit evidence or abstain. Mark each item prepared or evidence. Never allow report IDs as prepared selections.
- Match only selects one complete interview card or abstains. Use the existing interview title top ten, with no bank or reports. Draft only composes from C full-text top ten or abstains. Same typed items, grounding rules and budget as E. Keep every claim tied to actual request positions. Do not feed one result to another.
- G sends Match and Draft concurrently. Measure actual wall time to both. Keep Match as default if valid, otherwise Draft. Report additional useful alternatives, disagreement and incomplete or wrong suggestions on either path. No oracle selection for primary metrics.
- F replays Match followed by Draft only on explicit abstention. H replays Match with optional Draft. Model no clicks, clicks only on abstention and all clicks. Delay from user action is unknown. Show per-strategy cost and estimated latency, separating simulated and measured results. Never auto-fallback from a technical failure. Alternate E first and G first by question.

## T2 · Coordinator only

One operator, one exclusive ledger. Owner approved these 24 questions with up to ten selected interview, approved bank or reviewed C fragments per request. At most 72 unique calls and USD 0.20, no retries, redirects, audio, other interviews or full documents. Verify hashes, eligibility, wire scope and distinctness. gpt-6-luna, low reasoning, no tools, store false, 1024 output tokens. Reserve both before dispatch of a pair, include cache writes, reconcile both before next group. Stop on transport, usage, budget or ambiguous delivery errors. Do not publish private assets.

## T3 · New Astra Medium session

Private offline evaluation only. Check frozen inputs and rankings, build one small replay scorer using the existing evidence mappings. No credentials, ledger writes, external calls or changes to product repositories. Inspect each returned answer, claim and citation against the actual supplied fragments. Reuse earlier check conventions and synthetic tests. Return a per-case private assessment, disagreements, marginal value, timing assumptions and aggregate findings. Coordinator independently verifies T3.

## T4 · Decision and handoff

For each strategy report complete supported and displayable answers /18, exact control selections /6 and explicit valid abstentions /6. Require the frozen facts, including the mechanism in M1 and both checks in M3. Do not credit partial claims, fabricated ownership, unsupported assertions, invalid citations or raw report choices. Track source presence, false abstention, incomplete answers and technical failure separately. Distinguish correction of a false premise from inventing facts. Compare with B–D as historical observations only. Prefer the least complex approach that preserves all six controls and six abstentions and improves ready answers. If none meets both gates, do not recommend rollout. Coordinator documents aggregate results here and links docs/plan.md, keeps private logs locally and opens a documentation PR only.

### Review decisions before execution

Compare whole strategies. Match has a different pool and ranking. Break out paired gains and losses where both inputs contain all required facts. For F and G a structurally valid Match selection stays primary even if wrong. Only explicit Match abstention allows Draft to take over. Measure G to primary and to both, counting unsafe alternatives even behind correct cards. H availability says nothing about actual user choices. Enforce source type and permitted positions after parsing. A mode violation is technical. Model F/H waits using the observed concurrent call durations.

## Results · #104

The joint call and the automatic split both produced 10 complete primary answers on 18 supported questions. Draft alone produced 11 in the same sample. Match blocked a correct draft with a related but insufficient card. Keep the product unchanged.

| Strategy | Ready /18 | Exact cards /6 | Valid refusals /6 | Calls | USD | Median / p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| E joint | 10 | 5 | 6 | 24 | 0.005966 | 889 / 1977 |
| Match or H without clicks | 3 | 3 | 6 | 24 | 0.005096 | 769 / 1755 |
| Draft alone | 11 | 0 | 6 | 24 | 0.006053 | 886.5 / 1254 |
| F sequential or H on every refusal | 10 | 3 | 6 | 44 | 0.010070 | 1625.5 / 3293 |
| G concurrent | 10 | 3 | 6 | 48 | 0.011149 | 919.5 / 2503 |
| H always request Draft | 10 | 3 | 6 | 48 | 0.011149 | 1656.5 / 3293 |

H always shows the wait through the optional second response with zero human delay. Its primary score retains Match priority. H on refusal includes all negative cases. A click makes an alternative available without proving it was used. Draft cannot select a card. It answered five controls correctly in prose, as did the split strategies counting both formats.

### Paired review

- E and Draft received complete evidence on 14/18 cases. Match received 4/18, all controls. The four shared cases yielded three correct answers in each arm and one missed answer (I3). The two controls absent from Match were recovered by Draft. The union contained 15/18, but M2 required combining inputs across calls, which no arm did.
- E and the split shared eight successes. The split gained R3 and M3 and lost R5 and R6. E missed half of M3. Match selected an insufficient card on R6 even though Draft covered it. On the other three Match selections, Draft was also correct. No unsafe draft was observed behind a correct selection. With both outputs visible, 11/18 had at least one complete answer.
- E abstained despite sufficient sources on I3, R1 and R3. Draft did so on I3, R1 and R5. Each also abstained on all four retrieval misses. Both covered the mechanism previously missing on M1. No mode or citation violations, unsupported negative answers or technical failures were observed.
- Historical C delivered 7/18 ready answers and 5/6 valid refusals. Prompt and schema changed together. Reuse of these known cases and one observation per input preclude attributing the difference to one change or claiming a general improvement.

### Measurement and decision

E and G alternated order. Timings cover dispatch through HTTP response, excluding ranking, parsing and display. G waits for Match and waits for Draft only after an explicit refusal. Its time to both had the same median and nearest-rank p95 as its primary time, although Match delivered earlier on two selections. Individual mode timings come from concurrent requests. F and H are arithmetic replays of those timings and observed token charges. Rows reuse calls and should never be summed.

All 72 distinct reservations reconciled to 72 successful strict parses with no retries. Usage totaled 110,457 input tokens including 110,241 cache writes, zero cached reads and 6,626 output tokens. Estimated USD 0.017114725 at [published rates](https://developers.openai.com/api/docs/models/gpt-6-luna). Authorization closed. Only aggregate findings are public.

No strategy met both six-of-six gates. Retain E as the simpler baseline. Before proposing two calls, test whether one combined candidate list can preserve interview coverage and supply missing facts on independent questions. Investigate false refusals separately from retrieval misses.

One attribution is borderline. We credited the M1 draft because the source describes setting the rule and coordinating its enforcement. If personal enforcement requires explicit hands-on implementation, Draft falls to 10/18 and F/G to 9/18. The decision holds.
