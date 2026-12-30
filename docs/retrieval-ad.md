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
