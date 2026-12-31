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

## Results · #108

L2 kept all 14 original successes and recovered M2, qualifying for independent testing. L1 produced no complete-case gain. Neither strategy has been tested here for answer quality or live use.

| Strategy | Complete at 3 /18 | Complete at limit /18 | Composites at limit /6 | Facts at limit /24 |
| --- | ---: | ---: | ---: | ---: |
| C original | 13 | 14 | 3 | 19 |
| J three from each part, then fill | 12 | 14 | 3 | 20 |
| L1 rank fusion | 12 | 14 | 3 | 19 |
| L2 alternating BM25 | 11 | 15 | 4 | 21 |
| Uncapped union, 17–20 per composite | — | 16 | 5 | 22 |

The limit was ten for every deployable comparison. The union is an availability bound. The 24 required facts belong to the 18 positives. Six unsupported questions had no required facts and did not enter those denominators.

- **M2** gained both required sources within five positions with L2. One had been absent from C. L1 missed it.
- **M6** had both in the pool but both rerankers discarded one. **M5** lacked one source even in the pool. L2 retained the other. **R4** stayed outside the split path and lacked the required source.
- **M3 and M4** lost complete coverage at three under L2. Their last required sources moved to positions six and seven. No previous complete case was lost at ten. An interface using only the first three would see a regression.
- All six direct controls remained covered. All 18 unsplit lists, including six unsupported cases, stayed identical by construction. This gives no new evidence on erroneous suggestions or refusal quality.

### Verification and decision

The original and split-fill lists matched the earlier replay. Predictions were frozen before scoring. The coordinator corrected an average document length error in the independent checker and then matched all 120 ordered lists, including the uncapped union. The worker's frozen rankings never changed.

Synthetic checks covered ties, duplicates, zero scores, lexical scoring, partial evidence and determinism. In one local Python replay over six pools, median merge time was about 0.001 ms, L1 ranking 0.008 ms and L2 ranking 0.081 ms. Building lexical statistics once took about 2.5 ms. The previous E5 run measured another 7.05 ms median for the pair of subqueries. These measurements exclude automatic decomposition and live application overhead.

Test L2 next on new composite questions with a frozen automatic splitting rule. Include unsplit controls and unsupported questions that might trigger splitting. Compare at the actual display depth before considering integration. Do not infer a better generated answer from better source coverage.
