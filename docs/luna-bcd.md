# Answer support across retrieval pools

## L1 · Protocol and simplicity review

Base main 73d290b, product clean. Use the private frozen artifacts of [study #100](https://github.com/MicrowaveDev/micro-trainer/pull/101). The 24 source-aware typed questions include six interview controls, six report questions, six two-source and six unsupported challenges. B adds a reviewed bank to an interview. C adds reviewed project extracts. D replaces C extracts with concise evidence. Hold full-text top-ten IDs and order fixed per arm. No priority replay, new ranking, model tuning, product code or storage changes.

## L2 · Coordinator only after review

One private operator and ledger. Owner approved these 24 questions and ten selected pairs per request from the frozen B/C/D pools only. Up to 53 unique requests, USD 0.20 total, no retries. No other interviews, raw documents, audio, metadata or labels. Verify hashes, eligibility and exact payloads before sending. Use the prior V1 builder, compatibility reader, gpt-6-luna, low reasoning, store false, 1024 output tokens, no tools. Freeze the 72 mappings and reuse only identical request bytes. Exclusive ledger, reserve before each send, reconcile usage and timings, stop on ambiguous delivery, errors or cap. Never publish private content. Do not mix the separate offline check into billed traffic.

## L3 · New Astra Medium session, isolated files only

Use the historical 189 frozen typed cases offline. Check original-to-current answer identity. Use the existing desktop E5 test and one temporary build to compare full-text A/B/C/D at ten for supported cases. Report missing, changed and unmappable separately. Distinguish two-source coverage and record any interview displacement. For old negatives, inspect new supporting evidence or traps without assuming historical labels still apply. No external calls, live input, credentials, product changes or edits to L2. Return verified private artifacts and aggregate findings. This cannot establish regression-free generated answers.

## L4 · Scoring and handoff

For each arm score complete and supported answers over 18, plus correct refusals over six. Keep technical failures distinct. Report wrong or partial answers, false abstentions when support is present, and missing evidence separately. A prepared answer must cover the question. A report ID is evidence only and cannot count as a ready-to-show card. Report such selections separately, including factual coverage. A draft requires every requested fact and support for every claim in the actual cited texts. Inspect citations by immutable position, qualifications and project boundaries. Report paired gains and losses and latency on unique requests only. Prefer simpler B unless C improves useful supported answers with no new unsupported acceptance or control loss. D needs a demonstrated advantage over C. Coordinator verifies the independent work, records aggregate results here and links docs/plan.md. No deployment or merge.

## L1 review decisions · #102

- Keep V1 unchanged, with the compatibility reader from 18d54f5. A single correct report selection is compatible with the untyped prompt. Count it for factual support only, never silently turn it into a draft. Score citations against the actual arm and one-based positions. Require both sources on composites, track exact control selection and compare the common supported subset.
- Frozen support at ten is B 7, C 14, D 13. Only explicit valid abstention passes a negative. Separate abstentions with and without sufficient evidence. Shared payloads are paired observations, never independent samples. Reserve one request at a time including cache-write headroom. No redirects, retries or resumption of ambiguous calls.
- Historical diagnostic uses 105 direct, 9 composite and 75 previously unsupported cases. Reconcile 33 to 34 by question and main answer. Compare displacement to current full A. Preserve original labels and inspect potential changes separately. No historical generation claims.

## Results · #102

L1 frozen at 24a922a. The coordinator ran L2 and independently reviewed L3 and L4. A separate Astra Medium session ran L3 and independently scored L4. These are source-aware diagnostic questions with a single observation per distinct payload. No audio, live UI, or deployment. Personal examples, IDs, answers and the operator journal remain private.

### Typed response quality

| Outcome | B bank | C extracts | D evidence |
| --- | ---: | ---: | ---: |
| All required sources in ten /18 | 7 | 14 | 13 |
| Complete factual support in output, including report picks /18 | 6 | 12 | 11 |
| Complete, displayable answers /18 | 6 | 7 | 7 |
| Exact prepared interview card /6 | 6 | 5 | 5 |
| Complete interview answer including draft /6 | 6 | 5 | 6 |
| Correct report selection without a displayable answer | 0 | 5 | 4 |
| Complete composite draft /6 | 0 | 2 | 1 |
| Incomplete drafts | 1 | 1 | 2 |
| Wrong card on a positive | 1 | 0 | 0 |
| Abstained despite sufficient support | 0 | 1 | 0 |
| Abstained with missing support on a positive | 10 | 4 | 5 |
| Explicit correct abstentions on unsupported questions /6 | 6 | 5 | 4 |

The first two rows are distinct from display readiness. V1 treats every item as a possible prepared answer. It selected a source on every supported report-only case. This satisfies its card instruction but fails the planned user-facing boundary. Do not silently display a report or relabel it as a generated answer.

- C gained M3 and M4 over B but lost I3 to a false abstention. D gained M4 over B, recovered I3 as a draft relative to C and omitted a required check in M3. All arms omitted the required mechanism in M1 despite valid citations. The seven commonly supported questions yielded 6, 5 and 6 displayable answers.
- In B, 10 positives lacked facts in the pool and one was a ranking miss. The wrong card on R6 was related but incomplete. C and D contained all expected sources, with four and five retrieval misses respectively. None of those misses was rescued by generation.
- C and D selected a passage contradicting U3's premise. D also chose a passage explicitly disclaiming a measurement for U2. These are failures to abstain under the frozen rule, not evidence that the model invented the premise. No retries or technical failures.

### Historical offline check

All four desktop ranking processes completed 189 cases. All 33 historical question titles map uniquely to the 34-card interview. Only 15 main answers are unchanged. Of 105 direct cases, 49 have identical text and 56 rely on edited sources. All nine composites involve at least one edit. The historical 75 negatives were kept out of the positive denominator.

| Original IDs represented within full-text top ten | Current A | B | C | D |
| --- | ---: | ---: | ---: | ---: |
| Unchanged direct /49 | 48 | 46 | 46 | 46 |
| Edited direct, title identity only /56 | 54 | 53 | 53 | 53 |
| Both original sources, title identity only /9 | 9 | 5 | 5 | 5 |

Seven previously covered cases lost an original source on expansion, all already in B. This measures displacement, not whether an alternative answer would work. As an exploratory replay, placing three title-ranked interview hits before C full-text candidates preserved 103/105 direct IDs and 7/9 composite pairs. The same replay retained 14/18 complete source sets on the new pilot. The current interview-only title reference retains 105/105 and 9/9 historical target identities. No historical questions were sent to the model in this replay. A qualitative check found no clearly sufficient new answers for the 75 historical negatives. All 75 acquired new neighbors, including a new first hit in 33 cases per expansion. This cannot measure refusal quality.

### Audit and decision

All 53 unique reservations reconciled to successful responses and strict parses for 72 arm-case observations. Nineteen observations shared identical wire inputs. Median HTTP time was 1,021 ms, nearest-rank p95 2,035 ms and maximum 3,435 ms. No local ranking or display time is included. Reported usage was 81,458 input tokens including 81,299 cache writes, zero cached reads and 5,288 output tokens. Estimated USD 0.012822275 including cache writes at [published rates](https://developers.openai.com/api/docs/models/gpt-6-luna). The estimate is not an invoice. Authorization closed.

Keep the production path unchanged. C warrants a follow-up because it recovered the most evidence, but it failed both the control and abstention gates. D gave no net display gain over C. Preserve interview retrieval as a separate path. In a new experiment distinguish prepared answers from evidence-only inputs, disallow selecting a report as a card in both the prompt and reader, and test whether a single grounded draft or explicit abstention suffices. Validate on independent questions before integration.
