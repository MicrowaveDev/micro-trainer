# H · Can Luna avoid choosing incomplete cards?

**Final decision.** [Fresh results](#fresh-results) favor H2 numerically. No variant passed the adoption criteria.

Base 34da60a. [G](luna-reference-g.md) found seven incomplete or unrelated decisions with enough evidence to draft. Test the selection instruction while holding retrieval and response format fixed. Experiment only.

## Protocol

1. A/B. Run offline fixture checks. Reuse six G cases (06, 13, 14, 15, 17, 23) with G's minimum interpretation and original ordered ten. Treat 06 as insufficient. Separately freeze 30 new English questions (10 exact controls, six report, eight composite, six unsupported) on the same approved 120 sources. Check wording overlap, rank once with full-text E5 and audit alternate IDs, actor, project and timing before dispatch. Record insufficient evidence separately. Freeze requests before seeing outputs.
2. H1 reproduces F1 (flat Typed B). Append just one of these instructions for each challenger. Keep model, settings, source order, prepared-only choices and schema identical. No extra calls or visible reasoning.
   - H2: Read the proposed card’s answer without its title or neighboring items. Reject that card if any requested actor, project, time boundary or part would need another source. If no single card covers all parts but the answers together do, draft with citations. If any part lacks support, abstain.
   - H3: Before choosing, identify every required fact and its actor, project and constraints. For each, locate explicit support in the answers. If any part lacks support, abstain. If one prepared card covers all the parts, return it. Otherwise combine the supporting answers in a cited draft. Do not output your checklist.
3. E. Coordinator owns serial capture. Rotate all six arm orders per six questions. Approved limit 108 requests and USD 0.10 total including diagnostics, no retries, redirects, tools, audio or full documents. Up to ten approved fragments per request. Reserve USD 0.0037 before each dispatch, reconcile usage and stop for unknown delivery, capture or budget failure. After 18 diagnostics stop for technical failure, one outcome kind throughout any arm or refusal of both supported probes 13 and 23 by any arm.
4. C/D. Verify bytes and replay through Rust. Independently grade answers shuffled per question before decoding labels. Use paired stage D gains, losses and ties on sufficient contexts. Report exact cards, wrong (zero matching facts), partial cards (some credited facts but missing others), incomplete selections, false and justified declines, unsafe claims including actor errors, invalid outputs, latency and cost. Keep G separate.
5. Advance to further validation only with all fresh triples, more ready answers than H1 with no losses, ten exact controls, all necessary declines and zero wrong, ineligible or incomplete cards, unsafe claims or technical failures. Prefer H2 on equivalent results. No deployment.

## Scope review

H1 already requires coverage. Test reinforcement and order of checking. Reuse A–E without a new evaluator. G06 has no exact target. G17 requires both screens but no implementation detail. G23 requires both parts. Check all ten fresh control targets in context and check negatives against combined evidence before sending. Stage D wrong IDs and independently judged incomplete cards can overlap. Apply promotion criteria to fresh cases alone.

## Preflight · #133

Source titles can scope a report to its named project. Its answer must supply the actual fact. Preserve the audited content baseline and also score a conservative sensitivity analysis treating three fresh composites and one diagnostic with generic evidence lacking explicit project scope as insufficient. Require any improvement to survive that check. No edits to prompts or questions after audit.

## Pilot results · #133

**Stopped at the prespecified technical gate after 18 diagnostic calls.** No fresh requests were sent and no winner can be selected. Keep runtime behavior unchanged.

### Preparation and checks

An independent writer froze 30 synthetic questions and 45 facts before E5 ranking. No normalized exact match among 120 titles and 90 previous questions. Topics and targets recur. All ten control targets and all required facts were available by source ID. The Astra Medium session reviewed the 120 answers without ranks, added one alternate source, removed one insufficient source and checked the seven negatives across both sets. Content availability alone does not establish project identity. All 30 reference Typed B bodies reproduced byte-for-byte. The operator froze 108 requests with matched inputs. Each arm ran first twice in the pilot.

Offline checks passed for 28 Python tests, four synthetic captures and five Rust fixtures. Stage E reconciled 18 distinct completed responses without retries. Stage C verified all 18 checksums and outcomes with the desktop reader. Seventeen passed strict V1. H2 on G14 returned an abstention with choice 10 and no claims. The flat schema allowed both field values individually. Python and Rust correctly rejected their combination. [Stage C](luna-replay-c.md) recorded this failure pattern before H. Do not recover it as a card or count it as a valid refusal.

### Blind diagnostic comparison

The independent session graded randomized labels per question. Grades were hashed before decoding. Stage D included the invalid result as unready. These six selected cases cannot estimate interview accuracy.

| Diagnostic metric | H1 | H2 | H3 |
| --- | ---: | ---: | ---: |
| Ready on sufficient contexts | 2/5 | 2/5 | 2/5 |
| Credited facts | 4/7 | 4/7 | 4/7 |
| Cards / drafts / invalid | 3 / 3 / 0 | 2 / 3 / 1 | 3 / 3 / 0 |
| Wrong IDs / judged incomplete cards | 3 / 3 | 2 / 2 | 3 / 3 |
| Unsupported ownership flags | 1 | 1 | 1 |
| Necessary refusals achieved | 0/1 | 0/1 | 0/1 |
| Median / nearest-rank p95 ms | 1235.5 / 1632 | 1002.5 / 2650 | 932 / 1370 |
| Estimated USD | 0.00052352 | 0.00178480 | 0.00158780 |

Both comparisons gave zero gains, zero losses and five ties. No false declines, ineligible cards or cards with partial fact credit. All eight selected cards missed the minimum. H2 replaced one wrong choice with a technical failure. All arms missed the timing distinction on G06, drafted successfully on G13 and G23, and failed on G14 and G15. G17 cited a related prototype without establishing the requested project and personal authorship from that citation. Under stricter project binding G23 becomes insufficient, leaving 1/4 ready and 0/2 necessary refusals in every arm.

Estimated total USD 0.00389612 using [Luna rates](https://developers.openai.com/api/docs/models/gpt-6-luna) and reported usage. The authorization is closed. Six observations per arm and variable caching preclude latency or cost rankings. No audio, Live test or production change.

### Pilot decision

Retain the 30 unseen questions for a future authorized comparison. First exercise contradictory outputs offline against existing fixtures. Separate transport or capture failures from isolated invalid answers in the next protocol. Count invalid answers as failures and predefine a repeated-error stopping threshold before collecting any new responses. Preserve strict rejection. The pilot offers no evidence of improved card coverage.

## Fresh comparison amendment · #133

Resume from 5b8b592 with separate authorization for 90 serial calls up to USD 0.09. Reuse only Q01–30 from the original frozen manifest, in the same order. No reranking, new references, prompt edits, retries or diagnostic calls. Keep the pilot separate. The coordinator owns dispatch, replay and reporting. A new Astra Medium session owns offline checks and blind grading of all fresh triples.

A completed response with contradictory or invalid output counts as an unready technical result. Continue after an isolated invalid result. Stop for three consecutive invalid results in the same arm. Stop immediately for uncertain delivery, capture or usage failure, or insufficient budget. Keep the original promotion bar including zero invalid responses. Verify the rule on synthetic sequences before sending. Recheck paired readiness with Q19, Q20 and Q24 treated as insufficient.

## Fresh results

All 30 fresh triples completed under amendment 8e8705d. The pilot remained separate. No runtime change.

| Measure | H1 · Typed B | H2 · card alone | H3 · facts first |
| --- | ---: | ---: | ---: |
| Ready on sufficient contexts | 17/24 | 19/24 | 17/24 |
| Exact control cards | 9/10 | 9/10 | 9/10 |
| Ready report answers | 3/6 | 5/6 | 3/6 |
| Ready composites | 5/8 | 5/8 | 5/8 |
| Credited facts | 37/45 | 40/45 | 37/45 |
| Correct declines on negatives | 6/6 | 6/6 | 6/6 |
| Declines on frozen positives | 4 | 2 | 4 |
| Unsupported answers (including actor errors) | 3 | 3 | 3 |
| Actor errors alone | 1 | 2 | 1 |
| Cards / drafts / declines | 9 / 11 / 10 | 9 / 13 / 8 | 9 / 11 / 10 |
| Median / nearest-rank p95 ms | 742 / 1162 | 852.5 / 2507 | 724 / 1203 |
| Estimated USD | 0.0081185 | 0.008561 | 0.0085225 |

All 27 selected cards were eligible, correct and complete. No technical errors occurred. The fresh sample therefore cannot demonstrate fewer incomplete card selections. H2 gained Q12 by keeping two interfaces distinct and Q13 and Q24 by drafting instead of declining. It lost Q20 by assigning a selection decision to the candidate without support. Twenty sufficient cases tied. H3 tied H1 on readiness in all 24. Six negatives were scored separately.

All arms conflated capabilities of two interfaces on Q21 and turned a capability into personal practice on Q23. All declined Q15 despite relevant first-ranked evidence. Q07 exposes a reference problem. The question asks who chose the inputs. The target establishes that inputs were predefined without identifying who chose them. A decline is defensible. Retain the original scores and flag this case for revision before reuse.

Under the prespecified stricter project check, readiness was 15/21, 17/21 and 15/21. Necessary declines were 7/9, 6/9 and 7/9. H2 gained two without losses on those 21 but answered one more ambiguous case. No variant cleared the original safety and control requirements. Keep current behavior. A useful next test would check whether draft claims preserve the actor, interface and distinction between capability and action. One synthetic pass cannot establish general superiority or typical latency.

### Verification and costs

The coordinator verified the frozen manifest, matched all 90 unused requests and checked disjointness against the 18 pilot reservations. Each variant went first ten times. The independent Astra Medium session passed 28 Python tests and four synthetic captures. Both the operator and reviewer checked isolated, interleaved and repeated failures offline. Five Rust fixtures passed. Stage E recorded 90 unique completed responses without retries. Stage C verified all checksums and 90 strict V1 outcomes through the desktop reader. The reviewer graded all 90 shuffled outputs before decoding. Stage D validated proofs against actual cited positions and frozen source IDs. Identical decisions received consistent grades.

Fresh usage cost an estimated USD 0.025202 of the separately authorized USD 0.09 at the linked rates. Including the pilot, estimated total cost was USD 0.02909812 across 108 calls. Both authorizations are closed. No audio or live application session was used.
