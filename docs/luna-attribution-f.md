# F · Actor attribution in Multivision answers

Base 53bf341. Can one wording change reduce unsupported ownership while preserving useful drafts and exact cards? No app changes. Only aggregate findings go in Git.

## Frozen protocol

- A/B. Independent writer creates 30 fresh synthetic English questions on the frozen 120-source pool from [Typed B](typed-return.md). Ten exact interview controls, six report questions, eight composites, six unsupported. Pin acceptable actors, fact sources and missing relationships before E5 ranking. Check wording overlap. Reuse original full-text E5 top ten, ordered identically per pair. Test wrong card, contradictory decline and invented ownership controls offline.
- F1 reproduces the flat Typed B policy. F2 replaces only “give 1-4 concise first-person sentences” with “give 1-4 concise sentences”. Add to that instruction “Use first person only for actions explicitly attributed to the candidate. Describe other actors and project outcomes with their original attribution.” Verify all other fields identical.
- E. Coordinator alone dispatches serially with stage E recording, one call per arm per question, alternating first arm. Approved ceiling 60 calls and USD 0.10 total including first three pairs. Only question and up to ten approved fragments, no tools, audio or full documents. No retries or redirects. Reserve before dispatch, reconcile usage and stop on ambiguity, capture failure or insufficient budget. First use a direct control, report draft and negative. Stop on collapse to a single outcome or refusal of both supported probes in either arm.
- C/D. Verify captured bytes, replay through the Rust reader with accurate provenance, check typed restrictions separately. Mask and shuffle arm labels per case for independent assessment. Grade claims, fact credit, original actor, completeness and additions before unmasking. Use stage D comparison on identical cases and evidence. Count technical failures and missing pairs separately.
- Report sufficient-context readiness gains, losses and ties, exact interview controls, wrong cards, false and justified declines, unsupported actors and other unsupported claims, invalid responses, timing and costs. Advance only for net readiness gain without losses, all ten exact controls, all necessary declines and no wrong cards, unsafe claims or invalid results. No rollout on a single study.

## Scope review · #129

Append the two sentences at the end of the draft block. Recompute E5 once per question. Confirm both positive probes have full support before dispatch. Reserve up to USD 0.0037 per serial call including cache writes and 1,024 output tokens. Use low reasoning, no tools and store false. Only the coordinator controls dispatch. Reuse bounded Rust reading for an explicit authorized manifest, without synthetic labels. Compare fixed and newly introduced ownership errors on questions involving other actors. A zero-error F1 cannot demonstrate reduction. Require all 30 pairs for a preference.

## Results · #129

**Keep the existing wording.** Neither variant made an unsupported ownership claim. F2 gained one complete answer and lost another. No reduction in attribution errors could be demonstrated.

An independent writer froze 30 English questions and 32 required facts. None of the normalized questions matched the 120 source titles or 60 questions from the last two sets. Four control targets overlapped the previous typed study. These are synthetic questions on a familiar pool. Full-text E5 supplied all 32 facts for all 24 positives, with at least one eligible source per fact in the first four positions. Six questions lacked support. Twenty-one questions involved an actor other than the candidate. This set did not test partially available evidence.

The coordinator reproduced all 30 earlier Typed B request hashes before using that builder for F1. Paired bodies differed only in instructions. Both arms passed the first three probes with a card, a draft and an abstention. Each went first 15 times. The independent Astra session assessed X/Y outputs randomized separately by question. It froze the grades before the coordinator decoded the mapping and compared cases. Nineteen pairs had identical parsed decisions including text.

| Measure | F1 · Typed B | F2 · revised attribution |
| --- | ---: | ---: |
| Ready under the frozen source list | 18/24 | 18/24 |
| Required facts credited | 26/32 | 26/32 |
| Exact interview controls | 10/10 | 10/10 |
| Ready on report questions | 4/6 | 3/6 |
| Ready on composites | 4/8 | 5/8 |
| Justified declines | 6/6 | 6/6 |
| False declines | 0 | 0 |
| Attribution errors on other-actor cases | 0/21 | 0/21 |
| Unsupported additions | 0 | 0 |
| Card outside frozen fact IDs | 2 | 3 |
| Ineligible report selected or invalid response | 0 | 0 |
| HTTP median / nearest-rank p95 ms | 776.5 / 1785 | 831.5 / 2123 |
| Estimated USD | 0.007942875 | 0.007807625 |

Among the 24 sufficient contexts, 17 stayed ready and five stayed unsuitable under the frozen rubric. On Q23 F2 answered both parts where F1 selected a partial card. On Q13 F2 selected an unrelated card where F1 produced a supported draft. No actor errors were fixed or introduced. A single sample per arm cannot separate a wording effect from sampling variation.

### Reference coverage

The coordinator flagged potential missing valid sources while the arms were still masked. The reviewer recorded additional proofs separately. In both arms Q14 and Q15 selected prepared cards that explicitly covered the report facts. Q20 and Q24 cited alternative sources for one fact each. Those sources were absent from the initial acceptable lists. The primary table preserves the original lists.

Allowing those four alternate proofs per arm in a separate exploratory check raised both to **22/24 ready and 30/32 facts**. The same one gain and one loss remained. Q17 still missed a shared-component detail required by the rubric, although the question did not explicitly ask about component reuse. Review the match between question wording and required detail, and audit equivalent source IDs before the next run. Do not edit frozen expectations after seeing outcomes.

### Verification

The coordinator used [stage E capture](../experiments/luna-single-call/README.md) with one reservation per case and variant. All 60 requests settled once with distinct response IDs, no retries and no outstanding reservations. Both arms returned 13 cards, 11 drafts and six abstentions. All passed strict V1 and the typed choice restriction. The Rust [authorized replay](luna-testing.md#authorized-experiment-replay) matched all 60 outcomes. All 30 pairs entered the quality comparison, with no excluded grades. Independent offline recomputation reproduced the scores.

Reported usage was 103,720 input tokens including 103,540 cache writes and zero cached reads, plus 5,580 output tokens. Estimated total at [published rates](https://developers.openai.com/api/docs/models/gpt-6-luna) was USD 0.0157505 of USD 0.10. Authorization closed. Times include connection setup and HTTP transfer, excluding E5 and display.

Python passed 21 capture and contract tests and seven quality tests. The desktop suite passed 64 tests with five opt-in tests ignored. The authorized replay passed separately. The synthetic ownership control uses a saved unsafe assessment. The reader does not independently judge semantics. No application behavior changed.
