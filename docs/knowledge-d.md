# D · How much evidence fits alongside interview cards? (#149)

[Stage C](knowledge-plan.md) produced four background facts. The desktop currently searches titles inside the selected topic. This offline experiment asks whether general sources add useful evidence while keeping the original answer cards available. No desktop change.

## Frozen protocol

1. **Producer and evidence reviewer (Astra Medium).** Start with the four C candidates. Look for up to ten additional nonredundant facts across the same three projects and one networking case. Prefer the seven historical report fragments as leads. Require a traceable current report block per new fact, explicit actor, scope of any metric and no invented ownership. Keep partial evidence separate from complete support. Exclude anything uncertain. Record a private source map. The coordinator independently checks it, reproduces C with local simulated grants using producer 662416f and validates the fresh pack with the public checker. No real approval changes or external transfer.
2. **Freeze before ranking.** Reuse the 30 diagnostic questions from H–M with the original 45 fact labels for 24 positives, six unsupported controls, 34 interview cards and 79 bank cards. Map each fact to all admissible new evidence IDs before inspecting ranks. Do not equate older report IDs with a new paraphrase automatically. Keep originals for the two card pools. Add a small independent set after pack freeze, score separately. Save hashes, revision, labels and eligibility privately.
3. **Coordinator and execution session.** Use the existing offline native E5 study on desktop base ae3979a. Compare T (ten interview titles), B (six interview plus four bank titles), C (six interview plus four from bank and pilot), D (same with expanded pack). Rank the combined secondary pool together. Hold the six interview slots fixed. Only interview and bank items qualify as prepared answers. Include full-text ranking with the same allocation as a sensitivity check. No tuning on results.
4. **Report.** Count gold facts and fully covered positive questions, changes per pair, control card loss, evidence use and displacement, unresolved actor/project ambiguity, build time and query median/p95. Check that negative controls still lack a complete source, without calling retrieval an abstention. Report the two-index timings separately from Live latency. Recompute from saved results and check independently. Keep the public report aggregate.
5. **Decision.** Require D to improve full coverage over B and the four-fact C pilot, preserve baseline control cards and lose no previously complete positives. Review novel cases independently. Stop on lost controls, unsupported claims in facts or scope violations. If the gate passes, plan separately authorized paired Luna grading on unseen cases with checked sources and one request per variant. No transfer or rollout under this protocol. A failed gate returns to retrieval design.

Review amendments before execution: title D vs C is primary. Require at least one additional complete diagnostic positive against each of B and C, no lost complete positive from T/B/C and no lost top-ten T control card. Derive T@6 to isolate quota cost. Finish the offline comparison even on failure. Full text cannot rescue a failed title gate. Sum query times per pair before percentiles. Review joint project, actor and condition support separately from source-ID recall. Inspect negatives for accidental support and never count empty labels as hits. After pack freeze the coordinator adds four positive and two unsupported unseen formulations before ranking. These are a separate small sanity check, not a population estimate.

## Conditional paired check

After the title gate passed and separate authorization was received, freeze B vs D title candidates for the six new formulations only. Use identical H2 instructions with source types, prepared-only choices and the strict V1 reader. Alternate the leading arm. No evidence selection as a card. Reserve each serial attempt, no retries, stop on delivery uncertainty, three consecutive technical failures in an arm or exhausted budget (12 calls, USD 0.015). Grade label-shuffled outputs for complete, cited support of each required detail, correct actor and project, extra claims and necessary declines. A technically valid refusal to answer a supported question is a miss. Keep false claims, missing sources and technical failures distinct. This small check cannot establish generalization.

## Results and decision

**Retrieval passed. The answer safety check failed.** Keep desktop behavior unchanged. The additional evidence helped on this diagnostic set, but a version label from a search title entered one of four generated drafts.

### Inputs and verification

The pilot grew from four to fourteen facts. Ten additions covered the seven historical report leads and three further actions or behaviors. Each addition was checked against a current source block. Two exports with reversed order were byte-identical and passed the public validator. Source grants were simulated locally. Authorization for the six-pair check did not approve the library for general use. No old report entries were counted as part of the 79-card bank.

The private input manifest was frozen before four runs of the native [rank study](../experiments/grounded-drafts/rank.rs). The study ran on Apple silicon with whisper-cpu and local E5. Five Luna fixtures passed. A second scoring implementation agreed with the coordinator. The curator who mapped sources also performed this second count and the later masked grading. This was independent scoring of the same data, not a fully independent benchmark.

### Historical diagnostic set

Complete means at least one labeled source for every requested fact among the ten retrieved positions. It does not certify the generated answer or establish every project link. Times are local milliseconds for one run. Build excludes model load. Two-index timings sum the two measured stages per question, including two query embeddings. T6 truncates the saved T results.

| Pool | Title facts /45 | Title complete /24 | Full-text facts /45 | Full-text complete /24 | Title build ms | Title query median / p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| T · interview | 24 | 11 | 26 | 11 | 83 | 4.33 / 5.43 |
| T6 · quota control | 24 | 11 | 26 | 11 | 83 | 4.33 / 5.43 |
| B · add bank | 29 | 13 | 31 | 13 | 268 | 8.40 / 10.88 |
| C · bank plus pilot | 28 | 13 | 31 | 13 | 278 | 8.29 / 10.81 |
| D · bank plus expanded pack | 40 | 20 | 45 | 24 | 327 | 8.78 / 10.95 |

- D retained all ten control cards and all complete positives from T, B and C. Title gains over both B and C were Q11, Q12, Q14–16, Q20 and Q22. Examples include distinguishing a direct audit discussion from a team activity and separating retained UI state from server checks.
- D evidence occupied 36 of the 120 secondary slots across 30 questions, including 11 on unsupported controls. Of 25 positions on positive questions, 12 matched frozen labels. Q19 exchanged a component-reuse fact for a calculation fact. The missing evidence ranked fifth in a four-slot pool. Q13, Q18 and Q21 also lacked required facts.
- Full-text D recovered these four cases. Index build rose to 1,643 ms, query median/p95 was 8.01/10.38 ms. This sensitivity run changes both indexes. It cannot identify which index drove the gain or demonstrate a latency advantage.
- Q07 still does not identify a script author. Q20 and Q24 rely on contextual links between generic cards and named projects. A related project fact cannot prove personal execution. All eight negative cases across both sets lacked complete support after inspection. Retrieval still returned neighbors.

### New formulations and paired answers

The coordinator wrote four positive questions and two missing-detail controls after the pack was frozen, before ranking. They exercise known projects and were chosen with knowledge of the pack. In both search modes, T, B and C covered 0/4 positives and D covered 4/4. The paid comparison used **title retrieval only**, with six interview and four secondary slots. The 30 diagnostics were never sent in this run.

| Variant | Ready /4 | Unsupported extra /4 | Declined positives /4 | Correct negative declines /2 | Median API ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| B | 0 | 0 | 4 | 2 | 832 |
| D | 3 | 1 | 0 | 2 | 1,344 |

All four B declines on positives were appropriate given the retrieved inputs. D produced four cited drafts. Three fully supported answers covered an audit, a booking and a worker check. N02 correctly described the restored state but added a version present only in the title. The instructions permit titles for context only. Both reviewers rejected the unsupported qualifier. No evidence was selected as a card. Masked labels were shuffled per question, although the additional sources can reveal the variant.

Stage E capture recorded 12 settled requests with no retries. Stage C replay verified all 12 strict V1 outcomes through the desktop reader (8 declines, 4 drafts). Stage D checked the saved grades against the original response bytes and ordered candidates. The estimated cost was USD 0.002928475 using [Luna token rates](https://developers.openai.com/api/docs/models/gpt-6-luna). Authorization closed. No audio, Live latency or UI was evaluated.

**Next experiment.** Keep N02 as a regression case. Compare a retrieval-only title with an answer payload that omits evidence titles, preserving prepared questions, ranks and source IDs. Check unsupported qualifiers and lost context on fresh cases before E. Separately isolate full-text secondary retrieval with the interview index held fixed.
