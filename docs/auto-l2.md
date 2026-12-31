# Automatic split and L2 on unseen questions

## Protocol

Base main 3da9c73. Follow [wide retrieval](https://github.com/MicrowaveDev/micro-trainer/pull/109). Test transfer to fresh English questions on the same frozen 120-source C pool. No external inference, credentials, audio, production edits, threshold tuning or private content in Git.

1. An isolated writer with only the source cards prepares 30 shuffled questions and admissible fact IDs. Include 12 two-source composites, six interview controls, six other singles and six unsupported challenges. Freeze both files before ranking. Check for duplicate wording against old queries and source titles. Report any reused target pairs separately. Synthetic questions on familiar sources cannot establish interview generalization.
2. Coordinator freezes the reviewed splitter before viewing cases. One Astra Medium worker executes private offline replay. Coordinator audits predictions and publishes aggregates. Run the same rule on every question using text only. Lowercase for matching. Find the first boundary consisting of a question mark, semicolon or whole word and, but, then, followed by whitespace and a whole word from who, what, when, where, why, how, which, did, do, does, is, are, was, were, can, could, would, will, have, has. Allow an optional and followed by whitespace after punctuation. Trim whitespace and edge punctuation from each side. Require at least four ASCII alphanumeric word tokens per side. Otherwise leave unchanged. No rewrites, context injection or second split.
3. Reuse desktop E5 full question-plus-answer top ten for the original and any two parts. C uses the original. J takes the first three per part then fills from the original after stable deduplication. L2 uses the original then both parts as a stable unique pool, applies the frozen BM25 function from #108 per part and alternates unseen hits to ten. All strategies preserve C on unsplit questions. Hash predictions before opening labels. No post hoc changes.
4. Score all questions, including missed splits. Report multi detections /12, false splits /12 supported singles, unsupported triggers separately, complete evidence at three and ten /24 and /12 composites, facts /36, controls /6, gains, losses and uncapped union. Separate pool misses, missed splits and reranking losses. Show changed negative lists without inferring refusal quality. Measure local overhead separately from E5. Test boundaries and determinism, validate old replay, verify exact ordered lists independently.
5. Advance only to further testing if L2 adds at least one complete case over C, loses none at ten and preserves all six controls. Compare J for a simpler alternative. No deployment decision on this small pilot.

### Frozen review decisions · #110

Use the first Python regex search with ASCII case-insensitive matching on the original text.

```regex
(?:[?;]\s+(?:and\s+)?|\b(?:and|but|then)\s+)(?=(?:who|what|when|where|why|how|which|did|do|does|is|are|was|were|can|could|would|will|have|has)\b)
```

Slice before and after the match, preserving case and the right question word. Strip only ASCII whitespace and characters in `.,?!;:` at both edges. Count tokens with `[a-zA-Z0-9]+`. If either side is short, stop without retrying. Audit semantic separation manually after freezing. A missed trigger has no observed counterfactual. Apply identical advancement criteria to J and L2, requiring the original interview ID on each control at ten. Prefer J if eligible strategies tie. Check normalized wording against the 24 prior queries, 12 manual parts, 189 historical questions and all 120 titles.

## Results · #110

Keep C as the reference. Neither challenger passed. The gain from the earlier manual splits did not recur. This pilot changed both questions and splitting method, so it cannot isolate the cause.

| Method | Complete at 3 /24 | Complete at 10 /24 | Composite at 10 /12 | Facts at 10 /36 |
| --- | ---: | ---: | ---: | ---: |
| C original | 18 | 22 | 10 | 34 |
| J split and fill | 17 | 22 | 10 | 34 |
| L2 alternating BM25 | 17 | 21 | 9 | 33 |

All three preserved six original control cards. At ten J gained and lost zero cases. L2 gained zero and lost Q12. Before trimming, the union covered 23/24, including 11/12 composites and 35/36 facts. These are retrieval results only.

### What changed

- The splitter found 7/12 composites. Manual review confirmed seven meaningful boundaries, though several second clauses needed shared context. Each of the 14 part lists included the intended source at ten. Four of the five missed composites already had complete original coverage. Q18 stayed incomplete. The effect of splitting it is unknown.
- On Q12 the required source ranked third originally and first for the second part. J moved it to fourth. L2 discarded it. On Q27 the second part recovered a missing source at position eight. Both selection methods removed it. A ranking rule can lose evidence even when the split is meaningful.
- One of 12 supported singles triggered. Three of six unsupported questions triggered and changed membership under both methods. No model generated answers or evaluated refusals.

### Independence, checks and timing

An isolated writer used the existing source collection. The 30 new questions had no normalized exact matches among the 345 prior prompts, parts and titles checked. Q08 reused a source pair from the earlier study. Excluding it left C and J at 21/23 and L2 at 20/23. This is a synthetic holdout on familiar sources.

The offline desktop harness processed 30 originals and 22 parts. Median original E5 retrieval took 4.64 ms. Two additional queries cost 5.89 ms median per trigger. Local L2 including union took 0.076 ms median. These sequential measurements exclude generation and display.

Synthetic boundary checks, the prior frozen replay and prediction digest checks passed. The coordinator independently matched 120 ordered lists across the three strategies and union. No private fixtures, application changes or paid inference. Future selection tests should track whether high-ranked evidence from each part survives, alongside the original list. Use fresh cases before drawing conclusions about live interviews.
