# Can a local relevance check prevent a false UG display?

[Issue #47](https://github.com/MicrowaveDev/micro-trainer/issues/47) · [Native comparison](early-native-comparison.md) · [UG rules](early-publication.md#frozen-variants)

## Frozen design

At 56d5665 the native UG study produced seven timely answers and one extra. The false card was correct later. A different valid match used just one shared word. Can one local yes/no check separate these cases while preserving the narrowest 1.052 s lead?

The coordinator owns this protocol, verification and aggregate documentation. One worker owns offline replay, scripts, checksums and private results. Use the existing UG trace as primary and the two earlier expanded histories as sensitivity checks on the same conversation. No new audio, UI, product edits, external inference, personal material in Git or threshold selection. Treat all findings as exploratory.

1. Verify source hashes and reproduce all 462 submissions, 437 processed UG choices, 25 held requests, eight acknowledgements, seven timely answers and 9.429910 s labeled error. Recompute any needed hidden top fives with the same local E5 pack and check the observed rankings within 1e-5. Mark unsupported counterfactuals unknown. Never turn absent evidence into rejection.
2. Freeze code, input digests, model revision, runtime, precision and prompt before examining private scores. Use [Qwen3-Reranker-0.6B](https://huggingface.co/Qwen/Qwen3-Reranker-0.6B/tree/e61197ed45024b0ed8a2d74b80b4d909f1255473) with the official template and last-token yes/no softmax. Pass at 0.5 or higher. Use the current recognized text as Query and the original question, newline and answer as Document. Use this exact instruction.

> Decide whether the document directly answers the user's request about the same subject and constraints. A shared topic or preference alone is insufficient. Reject an unrelated answer or an unclear request.

3. Invoke only on otherwise publishable UG leaders. A veto leaves history intact and permits later prefixes and finals. No alternative card, future context or reference in inference. Preserve Call clearing. Recheck version, keys and stale work before publication. Compare unmodified UG, latency alone, veto alone and veto with measured latency. Track episodes through speech onset, repeated keys after gaps, extras, wrong targets, direct error, carryover and unannotated time. Report every failed or delayed opportunity and the later correct use of the false key.
4. Measure batch-one local end-to-end delay including tokenization and synchronized inference. Separate initialization and first call. Warm on synthetic pairs and repeat each tested candidate at least 20 times with nearest-rank p95. Use per-pair median delay for primary replay, p95 and an additional 40 ms shift for sensitivity. Report memory, backend, prompt lengths and sample counts. Preserve polling and modeled two-frame confirmation or quantify approximation. No inference about concurrent speech workloads or physical paint.
5. For advancement require complete evidence, all seven correct through onset with at least 0.5 s accepted lead, the previous five with at least 1 s, zero extras, wrong targets or disruptive switches and less than 9.429910 s wrong time. Report one-second coverage separately. Verify no replacement on later revisions including the final, retain both positive controls and report regressions across both older histories. A passing result warrants independent testing only. Otherwise retain P and document the failure mechanism.

## Review constraints

Recover all 25 hidden lists and all 44 historical ones. Check 437 and 869 observed rankings respectively. Replay every submission with dynamic suppression. Follow the [queue protocol](early-publication.md#replay-requirements). Run Qwen synchronously inside the single search worker before apply, charging vetoes too. Allow one waiting request. Every submission advances serial and cancels pending confirmation even before held or full rejection. Keep history for completed stale work only alongside other processed searches. Enforce two seconds from submission. Rebuild polls and both frames with version and key checks. Report +40 ms acknowledgement transport separately from shifting the Mic comparison clock.

Validate the template on synthetic yes and no controls. Treat errors as unknown. Count error from publication to synchronous clear even without acknowledgement. Require veto alone to block every false opportunity through the final for a semantic success. Distinguish cancellation under delay alone. Compare each historical trace with its own UG plus Call baseline. Any new false episode or lost timely answer there prevents advancement. Distinguish the half-second minimum for new hits from the one-second diagnostic.

## Results

**Keep P and Call clearing.** The veto suppressed the known false answer at the prefix and final. It retained the later correct use of that same card and a useful one-term match. It also rejected three of seven timely answers on all three traces, even with zero model latency. This fails the advancement criteria.

We matched all 1,306 observed rankings exactly and recovered all 69 hidden lists by exact text from the same full-index E5 runs. The primary control reproduced every native choice and acknowledgement. Earlier traces used their own UG simulations with Call clearing. All three are from the same recording.

| Primary replay | Timely through onset | At least 1 s early | Extra episodes | Labeled wrong time |
| --- | ---: | ---: | ---: | ---: |
| UG | 7/7 | 7 | 1 | 9.430 s |
| Median delay only | 7/7 | 6 | 1 | 9.301 s |
| Veto at zero cost | 4/7 | 4 | 0 | 0.879 s |
| Veto plus median delay | 4/7 | 4 | 0 | 0.879 s |
| Veto plus per-pair p95 delay | 3/7 | 3 | 0 | 0.879 s |

The residual 0.879 s came from a correct card remaining visible in the next window. Delay alone left the false card visible across two consecutive versions with one confirmation. It reduced the narrowest accepted lead from 1.052 to 0.914 s. In the p95 scenario a further useful card was published but its confirmation was canceled. These are replay scenarios with fixed speech inputs and modeled acknowledgements. They do not measure reading or contention with live speech recognition.

The false prefix and final each scored about 0.015. One useful candidate scored 0.404. Another correct card failed on four prefixes and the final. The two positive controls scored 0.956 and 0.993 at their first opportunities. The scores are relative yes/no weights under one prompt. They are uncalibrated. We did not tune the threshold on these examples.

### Cost and verification

On Apple M3 Max, PyTorch 2.8 with MPS FP16 and Transformers 4.57.3 took 7.320 s to initialize including imports and 3.945 s for the first synthetic call. Six synthetic checks passed. We measured 39 stream and submission pairs with 20 synchronized single-item calls each, including tokenization. Prompts spanned 136–412 tokens. The pooled median was 145 ms and p95 was 281 ms across 780 calls. Peak process RSS was 2.52 GiB. Replay used each pair's own distribution.

An independent CPU FP32 pass agreed on all 39 threshold decisions. Maximum absolute score difference was 0.0041 rounded up. Independent checks reproduced the UG choices, timely counts, extras and wrong time across 108 replay configurations before the separate clock shift. The earlier traces also retained only four timely answers with the median veto, with 0.928 and 0.907 seconds of labeled error.

The next useful test is whether the model can flag only high-confidence mismatches while abstaining on ambiguous fragments. Choose any rule on separate development data and test it on new conversations with unsupported questions, brief positive requests and similar wording about different subjects. This study does not justify a shipping threshold or a mandatory new model.
