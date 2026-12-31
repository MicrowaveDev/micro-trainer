# G · Offline reference and card audit

Base 53bf341. Reuse the frozen [F study](https://github.com/MicrowaveDev/micro-trainer/pull/130) without changing its grades. Determine how many errors reflect incomplete admissible-source lists, how many reflect missing information in the selected answer, and which questions ask less than their rubric. No new inference, ranking, audio, production changes or private data in Git.

## Protocol

1. Coordinator verifies the saved 60 attempts, 30 questions, 32 facts, ordered top tens and original grades. Preserve the published baseline and prior sensitivity separately. Blind the source order, identities, ranks, selections, variant labels and prior judgments. Audit only the 300 exposed question–source combinations, not the entire library.
2. An independent Astra Medium reviewer first judges which frozen requirements are explicit in each question. Then inspect all ten answers per question, using answer text as evidence. For each required fact identify every sufficient source and preserve actor, scope, units and qualifications. Flag partial support separately. Identify any single answer covering the entire question, including shorter answers to a less demanding question. Check six unsupported controls for counterexamples. Freeze before revealing choices.
3. After the freeze, compare all 26 chosen cards against the blind judgments. Distinguish exact, equivalent, partially responsive, unrelated and evidence-only selections. For failures, inspect rank, type, availability of a complete prepared card and evidence needed for a draft. Contrast paired successes on identical inputs. Separate observations from hypotheses about model behavior.
4. Recompute F with stage D and the unchanged saved answers. Report original, independently expanded source lists and any wording sensitivity separately. Require a matching cited sentence and verified support to award credit. Count gains, losses and ties per question. Independent coordinator checks disagreements and writes aggregate results. No tuning on these cases or release decision.

## Scope review

Freeze minimum requirements from shuffled questions alone before inspecting facts or sources. Check all 320 fact–candidate combinations within the 300 question–candidate pairs, including overinclusive labels, and combined support for negatives. Count selections and distinct questions separately. Recheck all 22 drafts against actual citations after the blind freeze. Regrade any relaxed requirement separately. Use only a private table and stage D. No new framework.
