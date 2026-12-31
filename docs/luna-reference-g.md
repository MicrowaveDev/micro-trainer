# G · Offline reference and card audit

Base 53bf341. Reuse the frozen [F study](https://github.com/MicrowaveDev/micro-trainer/pull/130) without changing its grades. Determine how many errors reflect incomplete admissible-source lists, how many reflect missing information in the selected answer, and which questions ask less than their rubric. No new inference, ranking, audio, production changes or private data in Git.

## Protocol

1. Coordinator verifies the saved 60 attempts, 30 questions, 32 facts, ordered top tens and original grades. Preserve the published baseline and prior sensitivity separately. Blind the source order, identities, ranks, selections, variant labels and prior judgments. Audit only the 300 exposed question–source combinations, not the entire library.
2. An independent Astra Medium reviewer first judges which frozen requirements are explicit in each question. Then inspect all ten answers per question, using answer text as evidence. For each required fact identify every sufficient source and preserve actor, scope, units and qualifications. Flag partial support separately. Identify any single answer covering the entire question, including shorter answers to a less demanding question. Check six unsupported controls for counterexamples. Freeze before revealing choices.
3. After the freeze, compare all 26 chosen cards against the blind judgments. Distinguish exact, equivalent, partially responsive, unrelated and evidence-only selections. For failures, inspect rank, type, availability of a complete prepared card and evidence needed for a draft. Contrast paired successes on identical inputs. Separate observations from hypotheses about model behavior.
4. Recompute F with stage D and the unchanged saved answers. Report original, independently expanded source lists and any wording sensitivity separately. Require a matching cited sentence and verified support to award credit. Count gains, losses and ties per question. Independent coordinator checks disagreements and writes aggregate results. No tuning on these cases or release decision.

## Scope review

Freeze minimum requirements from shuffled questions alone before inspecting facts or sources. Check all 320 fact–candidate combinations within the 300 question–candidate pairs, including overinclusive labels, and combined support for negatives. Count selections and distinct questions separately. Recheck all 22 drafts against actual citations after the blind freeze. Regrade any relaxed requirement separately. Use only a private table and stage D. No new framework.

## Results · #131

**Keep both F scores intact.** A new blind review confirmed that some sources were missing from the original lists. It also exposed disagreements about how much project context and agency must be explicit. The observed preference depends on that distinction.

A separate Astra Medium session froze the minimum requirements for each shuffled question before seeing the facts. It then assessed all 300 question–candidate pairs (90 distinct answer texts) and 320 required fact–candidate combinations. The coordinator verified the frozen files before exposing the selected cards and cited drafts, remapping citation positions to the shuffled order and masking variants anew. The reviewer did not see F grades. The coordinator checked the mappings against the 60 captures and recomputed outcomes with the [stage D scorer](luna-quality-d.md). No response was regenerated.

| Assessment of the same 24 positives | F1 ready | F2 ready | F2 gains / losses | Both ready / neither |
| --- | ---: | ---: | ---: | ---: |
| F original lists and grades | 18 | 18 | 1 / 1 | 17 / 5 |
| F exploratory alternatives | 22 | 22 | 1 / 1 | 21 / 1 |
| G audited sources and independent fact review | 19 | 17 | 0 / 2 | 17 / 5 |
| G minimum question requirements with safety check | 19 | 19 | 1 / 1 | 18 / 4 |

### Source coverage

All 32 original fact–source links had support for the written fact. The reviewer identified two additional full links and 13 partial links. All six negative questions remained unsupported even with combined evidence. Both variants declined all six. Results apply only to the retrieved top tens.

- Q20 had another source for the human review step. Q22 had another source for tracing. Only Q20 used the newly admitted source. Admitting those links while retaining F's original judgments and its separately recorded alternative proofs would yield 19/24 for both variants. Q22 already had credit.
- Of F's four exploratory alternatives, G retained Q20. For Q14 and Q15 the selected cards describe the requested behavior but do not establish the named project. For Q24 building a system with a judge does not explicitly establish personal use of that judge. The stricter reading is defensible for interviews. These are review disagreements, not evidence that the earlier responses changed.
- With independent grading, F1 received 27/32 fact credits and F2 received 25/32. Both missed the personal-action requirement on Q24. One F2 draft additionally asserted personal agency beyond its cited source. On Q20 and Q23 F2 conveyed the action without explicitly naming the required actor. Both pass the separate minimum wording test.

### Card diagnosis

The 26 selections cover 14 distinct questions. Each variant returned all ten expected control cards. Exact selection alone did not guarantee completeness.

| Selection pattern | Count | Evidence available at decision time |
| --- | ---: | --- |
| Complete under minimum requirements | 18 | Nine controls in both variants had complete prepared cards. |
| Timing mismatch on Q06 | 2 | The target says before a reply. The question asks about the earlier start of generation. Neither selection establishes that boundary. |
| Project context missing on Q14 and Q15 | 4 | Both variants chose positions 7 and 2 respectively. The first-ranked report supplied context for a draft. |
| Unrelated card on Q13 | 1 | F2 selected position 10. The first-ranked report supported F1's draft. |
| Partial card on Q23 | 1 | F1 selected position 1. Positions 1 and 2 jointly supported F2's two-part draft. |

No complete prepared alternative was found for any of the eight selections missing a minimum requirement. For seven of those decisions the evidence supported drafting. Q06 needs a clearer question or stronger evidence. The audit cannot identify the model's internal cause or isolate a position effect.

### Wording and decision

The reviewer found stricter detail than the question required on Q02, Q17 and Q24. Q17 improved in both variants when shared implementation details were no longer required. Q02 stayed complete. Q24 still required personal involvement. Conversely Q06 exposed a requirement missing from the rubric. These independent wording judgments explain why the same total can hide different cases.

Before another paid run, freeze the minimum answer and its required actor, project and timing. Review alternate sources against those requirements before scoring. The next useful comparison is whether a single prepared card covers every requested part before selecting it over a cited draft. Keep a separate insufficient-evidence outcome. This audit supports that hypothesis only. No ranking or prompt changes were tested.

### Verification

The coordinator reproduced F's original and exploratory scores, verified all 60 response checksums and strict parses, checked all 22 drafts and remapped citations, and repeated the blind scoring calculation. All 30 pairs were accounted for. No paid calls, new ranking, production code changes or private artifacts in Git.
