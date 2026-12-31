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
