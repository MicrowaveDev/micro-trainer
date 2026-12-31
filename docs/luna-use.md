# How often does Luna use the evidence E5 retrieved?

## Protocol

Start from main 3da9c73. Use the [automatic split holdout](https://github.com/MicrowaveDev/micro-trainer/pull/111) unchanged. Use only its original C full-text top ten in exact order. The [E joint policy](https://github.com/MicrowaveDev/micro-trainer/pull/105) can select a prepared card, draft with claim-level sources, or abstain. A report can only support a draft. This tests a single experimental policy on typed inputs.

1. Coordinator freezes the reviewed protocol, hashes, source eligibility, order, and wire bodies. Reproduce 22/24 complete cases and 34/36 facts. Never send labels. No new retrieval, prompt changes, audio, production code, deployment or private materials in Git.
2. Subject to specific owner approval, coordinator alone runs one serial gpt-6-luna call per question, up to 30 and USD 0.10 total. Low reasoning, no tools, store false, 1024 output tokens, no retries or redirects. Reserve before dispatch, reconcile usage including cache writes. Stop on uncertainty. Separate technical failures from explicit abstentions.
3. New Astra Medium session owns private scoring and report. Check selected text or each draft claim against actual supplied sources, including numbers, ownership and caveats. Credit a fact only when expressed and supported by its admissible selected or cited source. Require every requested part and no unsupported additions for readiness. Record partial facts separately. Audit alternatives outside the frozen labels separately without changing the primary score.
4. Primary measure is complete ready answers among the 22 with all evidence. Also report ready /24, facts used /34 available and /36 required, breakdown by composites, controls and other singles, exact original cards /6, false abstentions, incorrect selections, incomplete answers and unsupported claims. Separate the two incomplete contexts from the six unsupported challenges. Expect explicit abstention on both groups. Include latency and cost.
5. Coordinator verifies the independent grades and publishes aggregate findings only. Compare the number of misses attributable to incomplete retrieval and to failure with sufficient context. Treat unsafe output separately. No rollout or claim of generalization from a single known sample.

### Review decisions · #112

Use 32 required facts in the 22 sufficient contexts as the main fact denominator. The two other retrieved facts belong to cases requiring abstention. Keep /34 and /36 diagnostic. Count each fact once. Distinguish omission, incorrect content and correct content without valid support. For cards, inspect the original answer. Keep technical failures and any unattempted cases separate from semantic losses. If interrupted, show attempted and unattempted denominators explicitly.

## Offline verification · #112

All 30 ordered lists matched the original C snapshot and the frozen request projection. The 12 composite questions contained ten complete contexts and two incomplete ones. All 12 supported single-source questions had complete contexts. The two missing facts belong to Q18 and Q27. Six challenges have no supported answer. The independent scorer reproduced these counts and passed synthetic checks. This stage establishes retrieval availability only.

## Results · #112

Luna delivered 16 complete, supported answers from 22 sufficient contexts (72.7%). It used 25 of their 32 required facts correctly (78.1%). All eight cases with insufficient evidence received an explicit abstention. The joint policy returned ten cards, eight drafts and twelve abstentions.

| Question group | Sufficient contexts | Ready among sufficient | Ready among all positives |
| --- | ---: | ---: | ---: |
| Interview controls | 6 | 6/6 | 6/6 |
| Other single-source | 6 | 4/6 | 4/6 |
| Two-source | 10 | 6/10 | 6/12 |
| Total | 22 | 16/22 | 16/24 |

All six controls selected their exact original cards. The ten selected cards were complete. Six of eight drafts passed. The two positives missing evidence (Q18 and Q27) and all six unsupported challenges were correctly declined. Across the wider diagnostic denominators, 25 of 34 available facts and 25 of 36 required facts appeared correctly. Those denominators include cases where giving a partial answer would violate the policy.

### Error analysis

- Q01, Q06, Q19 and Q20 were false abstentions under the frozen rubric, omitting six required facts. Two were single-source and two composite. In Q06, both facts had support within the first three positions. Ranking depth alone does not explain the omissions.
- Q25 covered both requested facts but added a personal review step beyond the explicit approval requirement. The coordinator initially accepted that inference. Independent review caught the addition. Applying the frozen no-additions rule leaves both facts credited but excludes the draft from readiness. Allowing that inference would yield 17/22.
- Q28 used valid source positions but changed a reduction in elapsed time into the same percentage increase in speed. The first fact earned credit. The second did not. No incorrect card selection or missing citation accounted for the other losses.
- Of eight positive cases without a ready answer, two lacked required evidence and six had sufficient evidence. This identifies where failures appeared in this run. It does not isolate a causal effect of the model, prompt or ordering.

### Run audit

All 30 requests were distinct and settled once. All responses passed strict parsing. No technical failures, retries or unattempted cases. Median HTTP time was 1,069 ms, nearest-rank p95 2,377 ms and maximum 3,247 ms. This excludes local retrieval and rendering. Reported usage was 47,724 input tokens including 47,634 cache writes, zero cached reads and 3,417 output tokens. Estimated USD 0.00767175 at [published rates](https://developers.openai.com/api/docs/models/gpt-6-luna). Authorization closed.

Keep production unchanged. Test whether a single call can preserve units and direction of change and distinguish missing evidence from evidence in separate sources. Recheck negative cases and incomplete contexts before relaxing abstention behavior. This run used synthetic questions on known sources and one response per question.
