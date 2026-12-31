# Interview retrieval with reusable answers and evidence · #100

## K1 · Scope and review

Base main 73d290b, clean product. Related [single library evaluation](ai-assisted-v1.md) cannot establish generalization. Decide whether project evidence adds useful support under a ten-item budget. This is a local retrieval diagnostic. No production, UI, server, registry, sync, approvals, network inference, real keys, audio or new model. No claim about generated answers.

## K2 · Astra Medium after independent review

One private study outside Git. Read the current selected interview and its metadata, the existing reviewed English bank and reviewed project material only. No raw CV, correspondence, secrets, other interview files or unreviewed sources. Read-only snapshot. Preserve the active answered projection and reconcile counts. Record hashes and stable source mappings privately.

- A uses the current interview alone.
- B adds approved reusable bank Q&A. Drop normalized duplicates of A and document ambiguous variants.
- C adds 10–20 reviewed project excerpts with source attribution. Prefer the reviewed pilot manifest plus approved, unchanged project sections. Verify approval and source validity and exclude overlapping or unsafe material. Report actual eligible N even if smaller.
- D replaces each C excerpt with a concise evidence record from the same material. Preserve project, period, contribution, outcome and caveats where present. No invented facts or question-derived keywords. Prepare D before authoring queries.
- Freeze source pools, judgments and 24 fresh English questions before ranking. Six interview controls, six facts available only in the reports, six requiring two distinct sources, six unsupported near misses including scope or ownership traps. Include bank needs among composites. Map admissible source IDs per required fact, allowing alternatives. Verify against all pools. No duplicating titles. If suitable evidence is lacking report gaps. Do not silently substitute synthetic questions scored as real evidence.
- Reuse the desktop E5 pack, experiments/grounded-drafts/rank.rs and study.py build procedure. Adapt only a private runner for dynamic sizes and scoring. Same full text index and top ten across A–D for controlled comparison. Report title-only A as the current Luna retrieval reference, distinct from full-text A. Preserve deterministic tie order with interview first. This tests pooled ranking, not a deployed cascade.
- For each positive measure all required facts represented at 1/3/10, separate missing support in corpus from ranking misses. Report interview source displacement, per-case gains and losses. Inspect unsupported hits for traps. No threshold or abstention claims from forced ranking. Report build, warm query median and nearest-rank p95 separately by arm. Verify no truncated supporting passage gets automatic credit. Record errors, cohort overlaps and practical limits. Only recommend further testing if support improves over B without losing interview controls. Prefer C on ties.
- Return frozen inputs, mappings, hashes, raw ranks and timings, runnable scoring script and a private report to coordinator. No private text or absolute paths in public commits. No push or workspace edits by worker outside private study.

## K3 · Coordinator

Review protocol, independently verify hashes, recompute metrics and inspect failures. Record aggregate evidence and limits here and link from docs/plan.md. Keep all private inputs and examples out of Git. Push only sanitized study documentation for owner review. No merge.

## K1 decisions after simplicity review

1. Use preparation::parse from a private test for A. For B use the existing version-approved bank snapshot and collect.answer_fields for primary answers. No collect, validate or sync CLI. For C use reviewed project blocks in memory/materials.json after review.sha256 and memory.build(project_rows, check_sources=True). They are curated report extracts, not whole documents. If sufficient, stop there. Only check source anchors or exact approved versions locally. No unapproved text in the study.
2. Keep the same IDs, language and titles between C and D. Preserve the supported facts and verify each against both bodies, accounting for losses. Use distinct sources for composites, @1 inapplicable there. Do not equate addition of deliberately missing facts with success in natural traffic.
3. Reuse rank.rs unmodified in one temporary build for four MT_STUDY runs. The 33-card study validator is inapplicable. Use private aggregate scoring. Report 24 sequential queries per arm without separate warm-up (supersedes warm timing above). Check token lengths against the 512-token window.
4. Calculate a simple priority comparison from saved ranks only. Keep the first three A full-text hits then fill to ten unique IDs from each full-text pool in order. Separate original interview retention from equivalent fact recall. This approximates a priority rule, not conditional fallback.

## Results · #100

K1 review was integrated at 3e8f5b3. K2 ran in a separate Astra Medium session on the same product tree. K3 independently checked frozen hashes, source membership, nesting, query order, unique rankings, fact positions and timings. The private run journal retains the session, paths, scripts and exact source mappings. No personal text or weights are required in Git.

### What ran

One local macOS arm64 build used the desktop preparation parser and the unchanged [E5 test](../experiments/grounded-drafts/rank.rs). All four ignored ranking tests completed and exited normally. The existing offline harness passed its four synthetic tests. One interview contributed 34 answered cards. Of 103 approved bank entries, 23 matched both normalized title and answer and one shared a title with a different answer. We kept the interview version in each case. The bank added 79 cards. Eleven curated project blocks passed manifest digest and source anchor checks. Four repeated existing facts and were excluded before query design, leaving seven rather than the target ten or more. D used concise rewrites with the same IDs and titles. This tests that particular rewrite, not all structured representations. All measured passages fit the 512-token window.

### Complete source coverage

Six questions per positive group. A hit requires an admissible source for every required fact. Two-source questions require both sources. Top one covers only the twelve single-source questions. The six unsupported questions are outside all positive denominators.

| Pool | Entries | Single @1 /12 | All @3 /18 | Interview @10 /6 | Reports @10 /6 | Two sources @10 /6 | All @10 /18 | Missing from pool | Ranking misses @10 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A titles only, current selector reference | 34 | 2 | 2 | 4 | 0 | 0 | 4 | 12 | 2 |
| A interview, full text | 34 | 5 | 6 | 6 | 0 | 0 | 6 | 12 | 0 |
| B plus bank | 113 | 5 | 6 | 6 | 0 | 1 | 7 | 10 | 1 |
| C plus reviewed extracts | 120 | 7 | 13 | 6 | 5 | 3 | 14 | 0 | 4 |
| D concise evidence instead of extracts | 120 | 8 | 12 | 6 | 4 | 3 | 13 | 0 | 5 |

A to B added M1. B to C added R1, R2, R3, R5, R6, M3 and M4. C to D lost R3 at ten despite retaining both required details in the text. D promoted R1 to first place. R4 was outside the ten in both. M2 and M6 each lacked one source in the ten and M5 lacked both. The labels were fixed before scoring. Source presence is a proxy for support, not an assessment of an answer.

### Priority and timing

Adding the bank moved one correct interview card from position 2 to 8. The other five stayed first. Reserving three interview slots brought the displaced card back to 2 with unchanged complete coverage at ten in B, C and D. In C this reduced overall top-three coverage from 13 to 6, as every early slot belonged to the interview. Keep local interview matches available separately. Avoid forcing three interview hits ahead of evidence for every question.

| E5 mode | Index build ms | Query median ms | Query p95 ms |
| --- | ---: | ---: | ---: |
| A titles | 103 | 4.59 | 5.86 |
| A full | 576 | 4.82 | 5.90 |
| B full | 1943 | 4.88 | 6.08 |
| C full | 1812 | 4.05 | 5.02 |
| D full | 2078 | 5.67 | 7.77 |

One run per pool, fixed order, no separate warm-up. Query time includes encoding and ranking, excludes model loading, index build, IPC, audio, generation and display. Do not rank speed from this sample. Build the index outside the per-question path if this progresses.

### Decision

Try C on independent questions before implementing a fallback. All seven gains over B involved intentionally absent material. On the eight questions already answerable from B, both B and C retrieved all sources for seven. D did not justify an additional rewriting pipeline at a ten-source budget. Keep source version, ownership and caveats as metadata regardless of representation.

Each unsupported question still returned ten candidates. In five of six, the C list included a report. Related results can contradict the question or lack a metric, causal link or permission. No false acceptance rate can be inferred. Future evaluation must check supported claims and correct abstention independently. The six controls and source-aware questions cannot estimate performance on unseen interviews.

Observed E5 load and verification took 5.86–6.75 seconds per fresh process. This experiment measured no live speech, paid responses, recording, UI or persistence. It did not change data-sharing permissions or enable any general search in the app.
