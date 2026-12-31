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
