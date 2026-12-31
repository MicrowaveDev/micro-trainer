# Final answer retrieval with paraphrases and abstention

[Question](#question) · [Protocol](#protocol) · [Execution](#execution) · [Evidence](#evidence)

## Question

[Issue #66](https://github.com/MicrowaveDev/micro-trainer/issues/66), baseline main 8becac5. Can a final local search return the intended answer more often without prompting on unsupported requests? A small voice pilot suggested both borderline lexical scores and missing synonyms. Treat those previously seen prompts as diagnostic only. This experiment evaluates complete English text queries. It does not evaluate ASR, UI latency, partial suggestions or real interview generalization. No change to production behavior.

## Protocol

1. Freeze a private snapshot of the 33 answered cards and metadata. Author three distinct new English variants per card (near, conversational, distant), preserving answerability and intent. Exclude original titles, duplicates and the eight pilot prompts. Add 66 unsupported questions, one hard neighbor per card asking for information absent from **all** answers, plus 33 unrelated controls. Label against all answer variants before scoring. No new facts, prompting clues, synthetic ID cues or service calls. Keep the 33 original titles as a separate sanity check.
2. Freeze labels, input hashes, parameters, grouping and scoring code before viewing results. Split by card into three deterministic outer folds targeting 11 groups each, keeping related intents together ahead of equal sizes. Keep all variants, paired negatives and near-duplicate intents together. All 33 cards stay in every index. Calibrate only on the remaining groups in each fold. Evaluate each query once out of fold. Never tune on held-out outcomes. Keep known pilot cases separate.
3. A uses production local_search unchanged. Verify exact order against Rust on all rows. B uses the same unthresholded lexical scores, keeps existing accepts and allows a lower floor when the lead over the runner-up is sufficiently wide. C uses local multilingual E5 small, normalized cosine with query and passage prefixes, indexing titles only. D uses the same embeddings and lexical scores together. Freeze small finite grids for B, C and D including refusal, deterministic ties and selection criteria. No model or corpus downloads. Compare the same card pool and tag. Never present unaccepted neighbors as hits.
4. Choose parameters on calibration data by maximizing correct first answers subject to no more wrong positive answers and no more false positives on each negative stratum than A. Break ties by fewer mistakes then stricter thresholds. Include an explicit fallback if infeasible. Report first-choice correct, wrong and missed out of 99, precision among accepted positives, accepted top-three recall, false accepts on 33 hard and 33 unrelated controls, per-style counts and paired gains/losses vs A. Include raw ranking separately. Record fold choices, runtime and model identity. A candidate for further testing needs at least 90/99 first-choice hits and no regression on either error type vs A. This is a screening target, not a release gate.

## Execution

- P0 · Coordinator owns this plan, docs/plan.md, snapshot, review and publication. Only generic methods and aggregate findings may enter Git. Data and executable private artifacts stay outside repositories with owner-only access.
- P1 · One implementation session owns private query set, labels and scoring harness. Read snapshot and protocol. Validate and freeze before measurement. Can prepare offline inference alongside authoring. Return paths and counts for independent checks.
- P2 · Same session runs the frozen protocol after P1. Save predictions, fold configurations, metrics, failure cases and a repeat command. No capture, product changes or exports. Coordinator verifies the data and recomputes headline results, records limitations and publishes without merging.

## Evidence

### Review decisions before measurement

- P1 must pause for independent blind review. Deliver a shuffled sheet with opaque row IDs and texts only to the reviewer, a separate private answer key, the cards and groups to the coordinator. Resolve ambiguous, partially supported or duplicate examples before freezing. Use multiword questions ending in a question mark. No scores until sign-off.
- A uses the exact Rust order (exact title, integer overlap, tag tie break, then source order). B retains A. Only if A is empty, accept a single first result if overlap is at least L and first minus second is at least G across all 33. L in {24,28,32,34,36}, G in {4,8,12,16}. L=36 reproduces A.
- C uses cosine. D adds 0.015 / rank for each accepted A hit (one-based), zero otherwise. Use the same frozen E5 vectors for both, passage prefix plus title only to compare ranking on identical fields. This differs from the Early question-and-answer index. Search all 33, stable source order on ties. For C/D use floors {0.76,0.78,...,0.96} and lead margins {0,0.005,0.01,0.02,0.04}. Reject the whole list if the top score or lead over second fails. Otherwise keep at most three rows meeting the floor. Use inclusive thresholds. Include an explicit reject-all fallback if no feasible point. Break calibration ties by total errors, then higher floor, then higher margin. Report raw ranking before cutoffs separately.
- Screen only if at most one wrong answer among positives, at most one false acceptance per negative stratum and no increase versus A in each error count, in addition to the coverage target. No winner is an acceptable outcome. Report denominators, paired regressions and uncertainty due to clustered synthetic cases. No post-test tuning.

## Results

**Decision: keep production unchanged.** No method reached the predefined screening target. E5 recovered many more paraphrases, but a strong match on topic was frequently an inadequate answer. The hybrid improved precision among accepted positives at the cost of coverage. Neither method justifies automatic display on this evidence.

### Out-of-fold outcomes

Each positive row has one intended answer. A wrong answer means the first accepted card was incorrect. A miss means the method returned nothing. Precision here is correct / (correct + wrong) on answerable questions only. Negative columns count queries receiving any suggestion.

| Method | Correct /99 | Wrong | Miss | Precision | Accepted top 3 /99 | Hard false /33 | Unrelated false /33 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A · Production | 34 | 5 | 60 | 87.2% | 35 | 19 | 1 |
| B · Adaptive floor | 34 | 5 | 60 | 87.2% | 35 | 19 | 1 |
| C · E5 | 55 | 3 | 41 | 94.8% | 56 | 17 | 0 |
| D · Hybrid | 51 | 2 | 46 | 96.2% | 52 | 16 | 0 |

| Method | Near /33 | Conversational /33 | Distant /33 | Raw first /99 | Raw top 3 /99 | Gained vs A | Lost vs A |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 28 | 4 | 2 | 52 | 70 | — | — |
| B | 28 | 4 | 2 | 52 | 70 | 0 | 0 |
| C | 33 | 16 | 6 | 82 | 94 | 23 | 2 |
| D | 33 | 14 | 4 | 82 | 94 | 18 | 1 |

All methods identified all 33 original titles first under every selected configuration. B selected (36, 16) in all folds and reproduced A. C selected (0.86, 0.02), (0.86, 0.01), (0.86, 0.02). D selected (0.88, 0), (0.88, 0.01), (0.88, 0). Pairs are floor and minimum lead. Rejecting low-confidence results lost 27 correct first choices for C. Even accepting every raw first choice would leave C eight correct answers short of 90. Its top-three set contains 94 targets, so a perfect second stage on those candidates could recover at most 94. This is an upper bound.

All four methods suggested something for the same 13 unsupported near-neighbors. Typical failures ask for a precise limit, a version, or a cost where the card describes a related process. The absence of false alarms on unrelated controls for C and D hides this failure. Near variants dominated successes. A single average cannot predict performance on a real interview.

### Audit and scope

The initial blinded review independently matched all 165 intended labels. Two prompts were clarified before the freeze without changing their labels. All 165 finalized queries were distinct from each other, original titles and prior pilot prompts under normalization. Twelve intent clusters were split into folds of 11 cards and 55 queries each. Data were synthetic and correlated within cards. This is one private library and a single language. Do not infer a population error rate, compare directly to the short voice pilot or interpret small method differences as decisive.

The offline harness used the repository parser and Rust local search with an empty tag. All cards shared the same company, so the tag could not break any ties. Scores used Xenova/multilingual-e5-small q8, revision 761b726dd34fb83930e26aab4e9ac3899aa1fa78, two CPU threads, normalized float32 vectors. Two offline runs produced identical raw scores, rankings, choices, predictions and quality metrics. The coordinator verified frozen files and model hashes, the production order on all 198 cases, and independently recomputed all 660 out-of-fold decisions from the score matrices.

On macOS arm64 in a debug harness, model load took 5.76 s and indexing took 77 ms. Median / p95 search times were 0.19 / 0.21 ms for lexical and 2.69 / 3.50 ms for E5 on the 165 cases. These figures exclude capture, speech recognition and rendering. The private directory contains the frozen data, harness, repeat script, per-row predictions and interactive review. No personal content is included here.

Across the entire fixed test mixture, correct first answers divided by all nonempty responses were 34/59 (57.6%) for A and B, 55/75 (73.3%) for C and 51/69 (73.9%) for D. These depend on the chosen proportion of unsupported questions. C removed five of A's hard false positives but introduced three new ones. D removed five and introduced two.

### Research follow-up

[Asai and Choi](https://aclanthology.org/2021.acl-long.118/) study retrieval and unanswerable questions together. [SQuAD 2.0](https://aclanthology.org/P18-2124/) provides a precedent for plausible unsupported queries. [Mass et al.](https://aclanthology.org/2020.acl-main.74/) investigate combining question and answer evidence in FAQ search. These studies motivate a test. They do not establish effectiveness on this library.

Keep the three raw E5 candidates. Compare scoring the answer body alone with a verifier that checks whether the body supports the request and can reject all candidates. For specific factual requests, test whether an extractive reader can identify a supporting span or abstain. Score explanatory answers and legitimate statements of uncertainty separately. Display only original cards. A [previous reranker experiment](early-ug-reranker.md#results) lost three timely answers even at zero simulated cost. Avoid adding a mandatory veto to live partial suggestions.

Use these 165 cases for diagnostics only. Freeze the next approach before an independent blind evaluation with fresh wording and further libraries. Compare wrong answers, false accepts on matched near-neighbors, correct coverage, memory, cold start and whole-query p95 with concurrent speech recognition. No verifier was tested in this experiment.
