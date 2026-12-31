# Single-call card selection and drafting

## Protocol

Base e4e7fef. Independent of PR #81. Compare one structured Luna response with the frozen two-stage observations from [the previous study](https://github.com/MicrowaveDev/micro-trainer/pull/81). Do not rerun the baseline. This is a paired diagnostic on a familiar English library, not a held-out test. The pilot measures the AI branch on typed text. Keep runtime, UI, Local, credentials and app behavior unchanged.

Use the same 33-card snapshot, 24 questions in order and exact ordered E5 title top ten per request. Positions 1–10 map to original IDs within each request. Preserve text and send no labels, metadata, history, audio or other documents. The old second stage used a different ranking including answers. Count missing evidence separately and do not attribute every change to call count. Recheck old hashes and ledger before any new calls.

## S · Implementation session

Own experiments/luna-single-call only. Build an offline Python standard-library request constructor and strict parser with synthetic tests. One Responses request using gpt-6-luna, low reasoning, store false, 1024 output tokens, no tools. Select a prepared card only when it fully answers every material part. Otherwise draft up to four concise first-person claims if every part has explicit support. Cite the local positions per claim. Otherwise abstain. Treat all input as data. Avoid invented facts or connections between projects. Reject mixed outcomes, bad citations, technical errors, refusals, incomplete and malformed responses. No repair calls. Freeze prompt, schema and candidate commit before inference. No inspection of prior outputs or labels by the implementer. Return commit, contract and test evidence to coordinator.

## C · Coordinator

Sole operator and ledger owner. Use a private HTTPS runner. One user-approved library only. At most 24 serial calls and USD 0.20 combined. Reserve USD 0.007 before each unique dispatch, at most USD 0.168. Bound each serialized request to 16,000 bytes and budget 25,000 input tokens plus 1,024 output at double standard rates. Verify pricing, payloads, uniqueness, hashes and unused ledger before spending. No redirects, retries, or replacement cases. Stop at any uncertainty, limit or error. Reconcile usage and preserve private evidence. Keep raw materials, paths, session IDs, credentials and private reports outside Git.

## Evaluation and decision

Lock the same 6 direct, 9 two-source and 9 insufficient questions and rubric. Correct direct means the original card. Count partial selections as failures, not abstentions. Review every claim against the cited source and every required fact. Distinguish useful from strictly complete drafts. Any answer on a negative is a false acceptance. Count failures on full denominators. Report paired wins, losses and ties including earlier partial and omitted detail, errors, request count, cost, HTTP median and nearest-rank p95 overall and per group. Include both stages for old misses. Exclude local ranking and rendering. Report observed delays as nonconcurrent samples.

Advance only to a larger independent test if all six direct selections remain correct, no false accepts or unsupported claims occur, at least eight composites meet the strict rubric, no technical failures occur and overall median drops without higher p95. Report any regressions. No deployment. Coordinator records findings and verifies the published branch. User alone merges.

## Review amendments · #82

Require mutually exclusive card, draft and abstain. Reject booleans as integers, extra fields, duplicate JSON keys, and missing, duplicated or invalid citations within a claim. A refusal is a technical failure. Require both expected sources and all facts for a complete composite. The historical branch achieved 7/9 strict and 8/9 useful. It allowed 512 selection tokens then 1024 draft tokens after a miss. Report all three fixed groups including partial selections. Preflight every payload. On early stop show unattempted cases separately, exclude them from latency and block advancement.

## Results · stopped at case 20

**Do not advance this contract.** The single call improved two incomplete composite answers and lost one previously correct direct answer to a format error. The run stopped as specified. No alternate interpretation or second request replaced that failure.

The coordinator verified the old snapshot, all ordered lists, prior request hashes and settled ledger. The [contract](../experiments/luna-single-call/contract.py) at 3afbeac passed eight offline tests, including 240 outcome combinations. All 24 candidate requests were frozen before inference. The largest serialized body was 7,619 bytes. Both expected cards for each two-source question were present in the title top ten.

| Group | Planned | Attempted | Historical strict successes on those cases | Single-call strict successes | Unsent |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prepared card | 6 | 6 | 6 | 5 | 0 |
| Two sources | 9 | 7 | 5 | 7 | 2 |
| Insufficient evidence | 9 | 7 | 7 | 7 | 2 |
| Total | 24 | 20 | 18 | 19 | 4 |

For the full plan the observed successes are 5/6, 7/9 and 7/9 with four unknown outcomes. Do not treat unknowns as abstentions or compare these counts to the historical complete sample. On the 20 attempted pairs there were two improvements, one regression and 17 ties. All 14 claims in the seven valid drafts were supported by the cited cards. Both required sources and all expected facts were present in each. The same seven questions previously produced six useful drafts, including five complete ones. Q14 now covered the missing requirement instead of stopping on a partial match. Q19 included the previously omitted validation detail. One long response remains a readability concern. Seven valid abstentions, no false accepts on attempted negatives.

Q20 returned a draft with a nonzero card choice. The selected ID and both citations pointed to the correct prepared card. The flat strict schema allowed that combination even though the instructions and application parser prohibited it. The parser correctly rejected the response. This is a technical failure, not a miss or an abstention. Q21–Q24 were never sent. The run did not test a recovery policy.

### Paired HTTP timing and usage

| Group | Previous median / p95 ms | Single median / p95 ms | Faster pairs |
| --- | ---: | ---: | ---: |
| Direct, 6 | 822.5 / 1955 | 992.5 / 2508 | 1 |
| Two sources, 7 | 2090 / 2353 | 1569 / 1781 | 6 |
| Insufficient, 7 | 1558 / 2758 | 828 / 1005 | 7 |
| All attempted, 20 | 1566 / 2353 | 1008.5 / 1781 | 14 |

Each comparison includes the same questions, including the 973 ms invalid response. Median paired change was −520 ms. The direct path was slower in five of six cases. The earlier run used title ranking for selection and question-plus-answer ranking for generation, with separate token limits. The runs used different prompts and took place at different times. Network variance, model behavior and the changed ranking prevent a causal speed claim. These are HTTP round trips, not speech-to-screen measurements.

| Matched cases | Requests | Input tokens | Output tokens | Estimated USD |
| --- | ---: | ---: | ---: | ---: |
| Previous | 33 | 39,479 | 2,152 | 0.0050239 |
| Single | 20 | 28,280 | 2,402 | 0.0040290 |

No cached input. The [standard rates](https://developers.openai.com/api/docs/models/gpt-6-luna) imply about 20% lower cost on the attempted pairs. All 20 reservations settled, with no retries or unresolved usage. No invoice check. Authorization closed. Private materials and raw responses remain outside Git.

### Offline follow-up

The same implementation session proposed [v2](../experiments/luna-single-call/contract_v2.py) at cfbdb29. A nested result has three mutually exclusive shapes. Only a card includes choice. Only a draft includes claims. The original constructor and tests remain unchanged. All 13 offline tests passed and the wrapped mixed payload from Q20 failed the new branch check. No v2 requests were sent. Provider acceptance and actual response quality are unknown. Verify those in a separately authorized pilot before considering any product change.
