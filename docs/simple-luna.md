# A simpler response with typed sources

## Protocol

Base main c0b7bfb. Compare the saved B arm in [the source-type study](https://github.com/MicrowaveDev/micro-trainer/pull/117) with a new response shape. Preserve original questions, ordered E5 inputs, source labels, revised policy, model, reasoning effort and output limit. Keep the 21 sufficient contexts, three incomplete and six unsupported challenges. No retrieval rerun, substitution, product changes or private data in Git.

1. Coordinator verifies the prior ledger, inputs, contract and source identities. Reuse [the offline V2 contract](../experiments/luna-single-call/contract_v2.py). Keep the existing source policy and revision suffixes. Only replace format-specific instructions and schema. In the result object accept card with a prepared position, draft with one to four cited claims, or abstain with no other fields. Preserve source numbering. Reject selecting evidence, malformed combinations and invalid citations. Record strict and compatibility results separately.
2. Subject to specific approval, coordinator alone runs 30 serial gpt-6-luna calls at most, capped at USD 0.10 total. One attempt per case, no retries, redirects, tools, audio or other documents. Low reasoning, store false, 1024 output tokens. Reserve before dispatch, reconcile usage, stop on ambiguous delivery.
3. New Astra Medium session independently grades both arms with random labels per pair, normalized output shapes and no metadata. Freeze grades before decoding. Reuse the fact rubric. Credit each fact once with explicit support. Require all facts, accurate attribution and units, and no unsupported additions for readiness. Check saved-arm grades against the previous review and disclose disagreements.
4. Primary comparison is ready /21. Also compare ready /24, facts /26, controls /10, report questions /6, complete composites /5, refusals /3 and /6, unsupported claims, wrong cards, format failures, latency and cost. Track every gain and loss, especially the previous technical failure and wrong selection. Count unattempted cases separately. Coordinator independently verifies and publishes aggregates.
5. Advance to fresh testing only with no invalid outputs, all ten exact controls, nine correct abstentions, net improvement, no lost ready cases and no new unsupported claims. These known cases and nonconcurrent single samples cannot isolate model variation. No rollout.

### Review decisions · #118

Use each arm's strict reader for primary outcomes. Run the compatibility reader on both sets as a separate diagnostic. Never promote a recovered parse into the strict gate. Restrict card positions in the schema and after either reader while allowing all ten draft citation positions. Check typed input bytes for equality. Grade identical normalized answers once per question. Distinguish technical recovery from a supported answer on Q03 and Q13.

## Results · #118

**Reject the nested format in this configuration.** All 30 new responses returned the same explicit abstention. The strict format error disappeared but so did every previously usable answer.

| Outcome | Saved flat B | Nested C |
| --- | ---: | ---: |
| Strictly valid responses | 29/30 | 30/30 |
| Additional compatibility recoveries | 0 | 0 |
| Ready given sufficient evidence | 18/21 | 0/21 |
| Ready among all positives | 18/24 | 0/24 |
| Credited facts in sufficient contexts | 24/26 | 0/26 |
| Exact interview controls | 10/10 | 0/10 |
| Ready on report questions | 4/6 | 0/6 |
| Ready on complete composites | 4/5 | 0/5 |
| False abstentions | 0 | 21 |
| Correct refusals, incomplete contexts | 3/3 | 3/3 |
| Correct refusals, unsupported questions | 6/6 | 6/6 |
| Unsupported personal claims | 1 | 0 |
| Incorrect prepared selections | 1 | 0 |
| Technical failures | 1 | 0 |

No gains, 18 losses. The remaining three sufficient cases also failed. Q03 moved from an inconsistent refusal with a nonzero choice to a valid but unnecessary refusal. Q13 moved from a wrong card to a false abstention. Q01 no longer added an unsupported attribution because it gave no answer. The nine correct refusals provide no evidence of discrimination when the model always declines.

### Diagnostic checks

The coordinator verified saved request hashes, ordered input equality, eligibility across all 300 positions and the returned schema against each request. The 30 new response IDs were distinct and all statuses completed. Each raw text was exactly `{"result":{"kind":"abstain"}}`. Both parsers agreed. Replacing the result text in local test copies with a valid prepared choice or cited draft passed strict validation. Invalid combinations failed. No extra inference was used. The contract test suite passed 24 checks.

Grades were frozen before decoding the masked pairs. The regraded baseline matched the previous decisions for readiness, fact credit, unsafe content and controls. The failure occurred before local parsing. This run cannot separate the effects of the schema, format instructions and changes between runs. It does not show that structured responses in general fail.

### Execution and decision

The saved baseline had median HTTP time 801.5 ms and nearest-rank p95 1,502 ms. The new run measured 735.5 and 1,532 ms. The output mix makes a speed comparison uninformative. All 30 new calls settled once. Usage was 54,095 input tokens including 54,005 cache writes, zero cached reads and 2,007 output tokens. Estimated USD 0.007763125 at [published rates](https://developers.openai.com/api/docs/models/gpt-6-luna). Authorization closed.

Keep the flat typed format as an experimental reference. Before any further full run, test a few synthetic controls that require each outcome and stop if valid outputs collapse to one class. No runtime changes.
