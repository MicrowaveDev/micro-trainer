# A conservative relevance veto for UG

[Issue #49](https://github.com/MicrowaveDev/micro-trainer/issues/49) · [Frozen model and replay](early-ug-reranker.md) · [Native baseline](early-native-comparison.md)

Can we block clear mismatches while deferring uncertain cases to UG? The 0.5 gate lost three useful answers. Its interview scores are already known. No independent real interview with suitable labels is available in the prior inventory. Use fresh synthetic pairs for a separate, limited test of relevance. Treat the three related logs as regression cases only.

## Protocol

The coordinator owns the design, independent fixtures, review, verification and aggregate publication. One worker owns offline measurement, replay and private reports. Use product a3e60b4. Keep P and Call unchanged. No new audio, UI work, external inference, generated answers, backups of private content in Git or model changes.

1. Before scoring, freeze synthetic English question and answer cards in disjoint development and evaluation families. Each has a direct paraphrase, a brief answerable request, a different object with a shared operation and a different operation on the same object. Include at least 12 families per split. Label by answerability without consulting model outputs. These are isolated pairs without UG preselection. Report counts by type and family, including collateral loss of valid requests.
2. Keep the previous local model revision, MPS precision, prompt, template, tokenizer and yes/no score. Never pass labels to inference. Veto only if score is strictly below t. Otherwise let UG proceed. Compare with UG alone and the original 0.5 gate. Freeze scripts and hashes. Select t using development only from 10 raised to powers −3, −2.5, −2, −1.5, −1 and −0.5. Maximize rejected negatives with zero rejected positives. Break ties toward smaller t. If no safe gain exists select zero and skip inference in that arm. Persist selection and digest before scoring the held-out split or running the interview comparison. No reselection, special cases or prompt tuning.
3. Verify the archived scores, rankings, latency and control traces. Replay the selected rule over every submission in all three streams under the [previous protocol](early-ug-reranker.md#review-constraints), including the same delay-only, veto-only and combined scenarios, p95, missing search cost and clock sensitivities. Reuse exactly matched scores and timings. Measure newly reached pairs under the original protocol if needed. Unknown evidence cannot pass. Separate false rejection, stale cancellation and acknowledgement loss. Check the original false prefix and final, all seven positives and repeats after gaps.
4. Advance only to independent validation if the frozen test retains every positive, rejects at least half the negatives overall and some of each type, and the zero-cost veto removes the false match through the final. Require zero extras, wrong targets or disruptive switches and reduced wrong time with median cost. Preserve all seven through onset, with at least one second for the historical five and half a second for each new hit on the primary trace. Require no lost timely answers or new errors on either older stream. Report p95 and other sensitivity failures separately. A failure leaves P unchanged.

Record source, model and fixture hashes, commands, selection, raw scores, checks, modeled timing and limitations privately. Publish aggregate English results only.

## Review amendments before execution

Each split has 12 distinct cards with exactly two positives and two negatives per card. Check for overlap and ambiguity before any scoring. Freeze both hashes, scripts and protocol. Use an isolated development command without importing replay scores. Write all six rows, the full-precision selection and digest before opening test examples for scoring. Never change the grid after selection. Use unrounded MPS scores, with 20 repeated judgments and a separate CPU FP32 check for decision stability. Flag any disagreement. A zero threshold must reproduce plain UG without delay.

Require all seven timely hits in veto-only as well. Compare primary median wrong time with 9.429910 s and each older stream with its own UG plus Call baseline. Count uninterrupted displays of a key across versions once and restart after a gap. This models Follow live. Neither actual reading nor application-level error rates on new conversations can be inferred from these pairs.

## Results

**Keep P and Call clearing.** The softer check restored two timely answers lost at 0.5. It still rejected a valid answer in every trace and missed both synthetic acceptance targets.

### Selection and held-out pairs

The six development candidates rejected 2, 2, 3, 8, 12 and 15 of 24 mismatches in increasing threshold order. Only the last lost a positive. The frozen selection was **0.1**. On the second split it retained 23 of 24 valid pairs and rejected 9 of 24 mismatches, below the required 24 and 12. It rejected five of twelve wrong objects and four of twelve wrong operations. The lost positive was a short request. For comparison, 0.5 retained 20 positives and blocked 17 negatives on that split. All 96 pairs had stable decisions over 20 synchronized MPS trials each. These balanced, authored examples isolate relevance and do not estimate traffic frequencies.

### Saved interview replay

| Primary scenario | Timely through speech onset | Extras | Labeled wrong time |
| --- | ---: | ---: | ---: |
| UG | 7/7 | 1 | 9.430 s |
| Median delay only | 7/7 | 1 | 9.301 s |
| Previous 0.5 gate with median delay | 4/7 | 0 | 0.879 s |
| 0.1 gate at zero cost | 6/7 | 0 | 1.836 s |
| 0.1 gate with median delay | 6/7 | 0 | 1.836 s |
| 0.1 gate with per-pair p95 delay | 5/7 | 0 | 1.836 s |

The false prefix and final both scored 0.015. A true answer scored 0.058 and had no eligible replacement. One recovered answer depended on its first qualifying prefix scoring 0.161. All later eligible revisions would have scored below 0.1. The other recovered answer scored 0.404 and retained 0.914 s of lead with median delay. Five answers still had a full second. The p95 replay lost a further confirmation when the next submission arrived about 55 ms after publication.

All residual error came from two correct answers persisting into later windows for 0.879 and 0.956 seconds. Both earlier histories also fell from seven timely answers to six at median cost. Their narrowest leads were only 0.267 and 0.463 seconds. We reused the previous 39 measured stream and submission pairs, verified 108 replays and checked 216 timing comparisons including the clock shift. The three histories share one recording.

### Supplementary conversations

We added a separate diagnostic outside the decision criteria to check relevance on real conversations. Two other conversations had already been used by earlier retrieval experiments. They were excluded from threshold selection. They provide distinct language examples without blind validation of the application.

We used full joined requests and existing majority labels, excluding ten uncertain groups. Where a category was specified, we supplied its matching profile card irrespective of rank. Where the label indicated no known match, we tested the historical first-ranked card as a negative proxy. This does not recreate UG, partial transcripts or live timing.

| Historical pairs | 0.5 | 0.1 |
| --- | ---: | ---: |
| Expected cards retained when supplied | 5/9 | 7/9 |
| Of these, retained when ranked first | 3/5 | 5/5 |
| First candidates rejected on no-match groups | 32/36 | 31/36 |

At 0.1 all 141 synthetic and supplementary decisions agreed between MPS FP16 and CPU FP32. The softer rule retained more useful pairs at the cost of one additional possible mismatch. Small samples and provisional labels limit the comparison. A new evaluation should collect independently labeled real prefixes with timing and a library frozen before the conversation. Preserve the current decision criteria and avoid further threshold tuning on these cases.
