# Wide retrieval with a ten-source limit

## Protocol

Base main 3da9c73. Follow [I–K](https://github.com/MicrowaveDev/micro-trainer/pull/107) and [the retrieval study](knowledge-ad.md). Can the extra sources survive reranking at ten? This is a known-case offline test of retrieval only. No new queries to external services, model downloads, audio, production edits or raw material in Git.

1. Coordinator freezes the reviewed protocol. One Astra Medium worker owns a private replay and report. Coordinator independently checks ordered outputs, documents aggregate outcomes and opens a documentation PR.
2. Reuse 120 C rows and the saved full E5 rankings of 24 questions and 12 frozen manual parts. Verify hashes, IDs and order. Reproduce C and J. For six composites only, union the original, first and second part lists in that order. Deduplicate by ID. Report uncapped availability separately. Leave the other 18 unchanged.
3. **L1 · Rank fusion.** For every candidate sum 1/(60 + one-based rank) across the three lists, giving zero for absence. Sort descending, break ties by first occurrence in the union. Keep ten.
4. **L2 · Lexical reranking.** Score all union members for each part separately by BM25 over the 120 question-plus-answer documents. Lowercase ASCII alphanumeric tokens, unique query terms, no stemming or stop list, k1=1.2, b=0.75, IDF ln(121/(df+0.5)). Break ties by union order. Alternate the two ordered lists from part one, skipping duplicates until ten. No parameter tuning.
5. Freeze predictions before applying gold. Compare complete fact sets at ten /6 composites and /18 positives, individual facts /24, first-three coverage, paired losses and gains, retained controls and unchanged negatives. Separate missing candidates from selection losses. Measure reranking overhead separately from prior E5 timings. Advance to independent testing only for at least one new complete case with no losses at ten. Prefer L1 on ties. No rollout.

### Review decisions · #108

Each L2 turn takes the next unseen ID from that list. Duplicates consume no turn. Include zero scores. Use sorted unique query terms for deterministic summation. Hash the ordered lists before reading gold labels. Both strategies must retain all 14 C successes and add at least one. Compare whole strategies since only L1 scores the original question as well. First-three results are diagnostic. Check exact equality to C on all 18 untouched lists as an implementation invariant. Reuse existing rankings without new inference.
