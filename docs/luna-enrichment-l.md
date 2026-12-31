# L · Multivision H2 with enriched context

Base 34da60a. [K](https://github.com/MicrowaveDev/micro-trainer/pull/140) found ambiguous project links and unsupported action claims. Compare saved [H2](https://github.com/MicrowaveDev/micro-trainer/pull/134) with the same H2 instructions on enriched retrieval and prompt inputs. Diagnostic on known questions. No application changes, new service, permanent schema or automatic extraction.

## Protocol

1. Reproduce the 30 H2 scores and full-text E5 top ten from the frozen 120 sources. An Astra Medium session sees only those sources before ranking the enriched set. Add optional short English prefixes naming explicitly supported projects and distinguishing the candidate's actions, system behavior and capabilities. Require local evidence for each tag. No inferred project links, new credentials, metrics, personal details or rewritten answers. Leave ambiguous entries alone. Freeze before seeing cases. Keep tags out of displayed cards.
2. Run the existing E5 test once per pool. Preserve the 30 questions, source IDs, eligibility, settings and original references. Report changed top tens, losses and gains of fact support, first ranks and control coverage. K's three project gaps require explicit evidence before any credit. Separate retrieval changes from observed answer changes. The test cannot isolate prompt context from retrieval or model variation.
3. Stage E. Reuse identical requests. Coordinator alone handles any authorized calls, up to 30 serial calls and USD 0.03. At most ten approved fragments per request. No retries, redirects, tools, audio or full documents. Reserve USD 0.0037 per request and reconcile usage. Stop for uncertain delivery, recording or budget failure or three consecutive invalid results. Count isolated invalids.
4. Stage C/D. Verify response hashes and desktop reader. Shuffle answers and their own evidence together per question, hide prefixes, grade original citations and displayed cards consistently. Report end-to-end readiness on the fixed 24 positives, six necessary declines, exact controls, unsupported claims, invalids, latency and cost. Stage D requires identical ordered evidence for paired comparisons. Compare final readiness by question separately when rankings change. Report sensitivity excluding K's flagged questions and H2 disputes.
5. Advance to unseen validation only for more ready answers, fewer unsupported additions, no readiness losses, no lost evidence, no wrong cards or invalids and all six necessary declines. Exploratory targets are 21 ready and at most one unsupported. Keep all private material outside Git.

## Scope review · #141

Use short answer prefixes supported within the same source. Avoid global ownership labels for mixed roles. Check E5 truncation and request size. Track reorderings, replacements and byte-identical requests separately. Recompute eligible positions and resolve citations against each ranking. Count unsupported declines only on the six negatives. Require zero new unsupported answers. If the three missing project associations cannot be established, interpret L as highlighting existing evidence only.

## Offline results · #141

The Astra Medium session inspected the 120 sources before receiving any evaluation cases. It added 46 short prefixes (5 interview, 34 bank and 7 report entries). All 125 supporting excerpts were checked against their own source. The other 74 entries stayed unchanged. The longest prefix had 126 characters. The longest enriched passage used 357 of 512 E5 tokens. No truncation occurred.

None of K's three missing project associations could be verified from the individual source. L tests making existing context more prominent. It does not test adding independently verified metadata from other documents.

| Cutoff | Baseline facts / 45 | Enriched facts / 45 | Baseline complete questions / 24 | Enriched complete questions / 24 |
| --- | ---: | ---: | ---: | ---: |
| 1 | 31 | 31 | 14 | 14 |
| 3 | 43 | 42 | 22 | 21 |
| 5 | 44 | 43 | 23 | 22 |
| 10 | 45 | 45 | 24 | 24 |

The original E5 run reproduced all 30 ordered lists. Enrichment changed membership for 25 questions and only the order for four. Overall 260/300 source memberships persisted. Three required facts rose, three fell and 39 retained their best rank. All ten control targets remained present. These counts use frozen eligible IDs and cannot establish a missing relationship. The baseline already saturated top-ten coverage.

Q05 was byte-identical and can reuse its archived response. The other 29 requests differ. Total serialized size across all 30 grew from 289,711 to 304,324 bytes. This is a byte comparison, not a token bill. Five Rust fixtures passed and desktop replay verified the 90 archived H responses including the 30 H2 controls.

The independent check reproduced coverage and confirmed that the first result stayed identical on every question. There is no retrieval improvement on these cutoffs. The effect on answer quality requires a separate authorized comparison. No Luna requests were sent during the offline phase.
