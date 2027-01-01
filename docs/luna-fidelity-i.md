# I · Multivision draft fidelity

Base 34da60a. [H2](https://github.com/MicrowaveDev/micro-trainer/pull/134) produced three drafts with unsupported details. Can a short drafting instruction reduce these without losing useful answers? Reuse the 30 fresh H questions for diagnosis. This is a known set with a historical baseline. No runtime change or deployment.

## Frozen comparison

- A/B. Verify the H manifest, saved H2 response hashes and original score. Preserve audited facts, source order, prepared eligibility, model and flat output schema. Keep Q07 in the main score despite its ambiguous actor. Also show strict project sensitivity excluding Q19, Q20 and Q24 from positives. Run fixture and capture checks.
- I changes only the H2 instructions. Append the paragraph below. No new retrieval, model, tools or second pass.
- E. Coordinator alone dispatches 30 new serial requests, one per question, up to ten approved fragments each. USD 0.03 total. No retries, redirects, audio or full documents. Reserve USD 0.0037 per call and reconcile usage. Stop for uncertain delivery, capture or budget failure, or three consecutive invalid outputs. Isolated invalid answers count as failures.
- C/D. Verify replay with the desktop reader. A new Astra Medium session independently assesses 60 answers with randomized labels per question. Freeze grades before decoding. Compare both arms under this review, report drift against original H2 separately. Require explicit evidence from the actual citations for every added detail. Preserve actor, modality, interface and project. Count unsupported answers, including actor errors, per question and per draft. Report fixes versus suppression by refusal, new errors, ready gains and losses, exact cards, necessary declines, invalid outcomes, timing and costs.
- Advance only to independent validation with 30 pairs, fewer unsupported answers, at least one unsafe answer repaired to ready, no new unsafe answers, no ready losses, no fewer exact controls, six justified declines and no wrong, incomplete, ineligible or invalid choices. Keep all private artifacts outside Git.

## Added text

> When drafting, keep each action with the actor and tool named in its cited answer. Use neutral wording for capabilities or actions not explicitly attributed to me, even when writing in first person. A capability does not establish that I used it. Do not transfer a feature between tools or turn a request into an action I performed. Omit unsupported extra details. If a required part still lacks support, abstain.

## Scope review · #135

Primary measure is questions with unsupported claims out of 30. Also examine paired drafts. Separate incomplete cards from missing draft facts. Allow neutral attribution in the added paragraph because H2 asks for first-person sentences. Check returned model identities and all non-instruction request fields. Reuse stage D.

## Results · #135

**Do not replace H2.** I repaired all three previously identified draft errors, but lost three other ready answers. Two additional card selections failed the frozen criteria. The experiment does not establish a general reduction in errors.

| Measure | Saved H2, graded again | I |
| --- | ---: | ---: |
| Questions with unsupported additions | 4/30 | 0/30 |
| Drafts with unsupported additions | 4/13 | 0/10 |
| Actor errors | 3 | 0 |
| Ready answers on sufficient contexts | 18/24 | 18/24 |
| Credited facts | 39/45 | 36/45 |
| Exact controls | 9/10 | 9/10 |
| Ready reports / composites | 5/6 and 4/8 | 3/6 and 6/8 |
| Cards / drafts / declines | 9 / 13 / 8 | 11 / 10 / 9 |
| Wrong IDs / incomplete cards (overlapping) | 0 / 0 | 2 / 2 |
| Necessary explicit declines | 6/6 | 5/6 |
| Declines on frozen positives | 2 | 4 |
| Invalid or ineligible | 0 | 0 |
| Median / nearest-rank p95 ms | 852.5 / 2507 | 884 / 1350 |

### What changed

- Three gains, three losses and 18 ties on the 24 positive questions. Ten pairs produced drafts in both arms. Three of these changed from unsupported to ready. I preserved the actor on Q20, kept two interfaces separate on Q21 and distinguished a capability from personal practice on Q23. The seven other paired drafts had no unsupported additions in either arm.
- Q11 replaced a useful draft with an unrelated introduction. Q13 became a decline. Q18 correctly described the mechanism but left the requested personal contribution implicit. This is a completeness loss under the frozen rubric. On Q30, a negative, a prepared card acknowledged missing data without inventing a figure. The benchmark requires an explicit decline and marks this a wrong card. It differs materially from Q11.
- Only Q24 changed between H2 assessments. The first reviewer accepted a first-person description of a conditional workflow. The new reviewer found insufficient support for personally handling the event. I declined, so this is suppression. The original H2 score was 19/24 ready, 40/45 facts and 3/30 unsupported. Keeping that grade would give I three gains and four losses. No assessment was overwritten.
- With Q19, Q20 and Q24 treated as insufficient, H2 scored 17/21 and I scored 16/21 with two gains and three losses. Both declined 6/9. Both declined Q07, whose wording still asks for an actor missing from the source.

### Verification

The coordinator reproduced the original scores, verified the archive and matched every request field except instructions. All 60 responses reported gpt-6-luna. The independent Astra Medium session passed 28 Python tests and graded all 60 answers with arm labels shuffled per question. Five Rust fixture tests passed. Stage E captured 30 new responses without retries. The desktop reader verified the 90-response H archive including all 30 controls and accepted all 30 new responses under strict V1. Stage D checked the frozen grades against cited positions and source identities. Offline rescoring reproduced the results.

New estimated cost was USD 0.00887125 of USD 0.03 using [Luna rates](https://developers.openai.com/api/docs/models/gpt-6-luna). Authorization closed. H2 was replayed without new charges. Different collection times, one sample per arm, known cases and reviewer disagreement limit causal and latency claims. No private artifacts, audio, live session or app changes.

### Next test

Keep H2 selection fixed and evaluate revision of drafts alone on held-out examples. Include positive controls where personal ownership is explicit. Distinguish an honest missing-data card from an unrelated card before scoring. Any additional call would need its latency and cost measured.
