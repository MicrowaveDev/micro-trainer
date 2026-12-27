# How Early Live evolved

The engineering question was whether a useful answer could be ready **before the user started speaking** and disappear when it stopped helping. On the full development recording, Standard made one of seven answers available in time. Early with policy P and automatic acceleration made five available in time. The comparison spans different runs and code versions. It cannot isolate the effect of Metal, and it does not establish a benefit for other interviews.

The [TinyASR study](early-tinyasr.md#results) tested whether earlier words alone could close this gap. On the same archived trace, change-driven partials with UG reached six of seven answers by speech onset. Whisper with UG reached seven. Both reached six at least a second early and both retained a false match.

## Reading the evidence

- **Topic matches** in the initial audit measured retrieval on saved speech fragments. They do not measure correctness of the whole answer, latency or reading.
- **Ready** means the expected document and block became available in the active app state strictly before the first user speech. A continuous display earns credit once. A correct card left over from an earlier mistake does not earn fresh credit.
- **Acknowledged** means the app accepted a display event. Early window pilots used WebView signals. Later background runs polled every 75 ms and modeled two frames, with revision and card checks. Neither method establishes that a person read or used the answer.
- **Wrong exposure** counts the union of annotated intervals during which the wrong automatic card remained active. It includes carry-over from earlier questions. Unannotated time is unknown. A single extra display can account for many seconds of error.
- **Search p95** measures retrieval alone. **Block p99** measures elapsed time from a block's position in the recording to completion of processing. Neither measures end-to-end time to a helpful answer.

The seven timed targets include four from the development pilot. Repeated replays, different thresholds and simulated trajectories on the same material are correlated observations. Experimental letters are local to each comparison.

## 1. Why ranking alone was insufficient

An offline audit of two conversations found 31 of 45 distinct requests. Of 40 detector triggers, 31 covered different requests, four repeated earlier detections, two were false and three were uncertain. Three annotation passes agreed on 256 of 272 fragments. The library matched the expected topic for only 3 of 9 covered requests. Four incorrect displays were observed, including one added by fallback search. Ten ambiguous groups were excluded. The other 36 requests did not receive an exhaustive library audit.

A real-time window pilot then compared the existing local search against a model selecting among the top five E5 results. Adding up to six prior completed turns changed 9 of 12 choices but yielded no additional timely answers.

| Window pilot, four targets | Displays | Correct | Timely | Incorrect | Median selector time |
|---|---:|---:|---:|---:|---:|
| Existing local search | 2 | 2 | 1 | 0 | — |
| E5 and Qwen | 12 | 1 | 0 | 11 | 1.36 s |
| E5 and Qwen with history | 11 | 1 | 0 | 10 | 1.56 s |

The selector missed the pilot criteria. We stopped before the full replay and tested whether searching during speech would leave more time.

## 2. Search before the final transcript

On a second pass through the same short window, explicit filtering reduced false displays. Requiring a stable leader across partial transcripts moved useful answers earlier.

| Window pilot | Correct | Timely | At least 500 ms early | Incorrect | E5 p95 |
|---|---:|---:|---:|---:|---:|
| Local search | 2/4 | 0/4 | 0/4 | 0 | — |
| Top E5 result on final speech | 4/4 | 0/4 | 0/4 | 2 | 98.28 ms |
| Filtered E5 on final speech | 3/4 | 1/4 | 0/4 | 0 | 22.57 ms |
| Filtered E5 with stable prefixes | 3/4 | 3/4 | 2/4 | 0 | 8.31 ms |

The early variant passed the primary pilot criterion but missed the extra reading-margin target. Two answers came from prefixes and one came from final speech. The local baseline changed from one timely result to zero between runs. E5 sample counts also differed, with 12 final-only searches versus 83 searches including prefixes. These small runs cannot establish a stable speed advantage.

### Full recording and offline changes

The first windowed full attempt ended Partial after two late microphone finals. Background replays with complete audio and final transcripts gave 1/7 timely answers for filtered final search and 2/7 for stable prefixes. Neither scored on the three targets outside the pilot. Both produced one extra episode and no disruptive switch. Search p95 was 41.12 ms and 12.25 ms respectively, despite the poor coverage.

We held the recognition events fixed and varied the decision rules.

| Replay of saved decisions | Timely | At least 500 ms early | Wrong exposure |
|---|---:|---:|---:|
| Filtered finals | 1/7 | 1/7 | 183.2 s |
| Original early choice | 2/7 | 1/7 | 181.4 s |
| Compare against the next distinct answer text | 3/7 | 2/7 | 264.0 s |
| Recognize additional request forms | 2/7 | 1/7 | 181.4 s |
| Clear the old automatic answer on a new request | 3/7 | 2/7 | 82.8 s |
| Combine the three changes | 4/7 | 3/7 | 87.3 s |

Duplicate answer texts had competed against each other. Clearing stale answers also let a later correct result count as a new episode. Additional request forms generated no new queries. The combined variant missed the six-of-seven target. A separate rehearsal design prepared 18 synthetic questions across three assistance conditions. It had zero participants and supplied no evidence about human performance.

## 3. Product integration exposed queue losses

A synthetic two-channel replay through the session engine made the first card ready at 2.835 s with Early and 7.102 s with Standard. The second appeared at 19.730 s and 23.165 s respectively. The full development recording exposed a separate issue. The app archives audio before attempting to enqueue it for recognition, so identical archived PCM can coexist with missing recognition input.

| Full product run | Archive | Lost Call / Mic input | Timely | Extra episodes | Search p95 |
|---|---|---:|---:|---:|---:|
| Standard | Saved | 0 / 0 s | 1/7 | 0 | 0.23 ms |
| Early attempt 1 | Partial | 11.60 / 34.88 s | 1/7 | 5 | 58.58 ms |
| Early attempt 2 | Partial | 0 / 2.16 s | 4/7 | 2 | 21.89 ms |
| Early attempt 3 | Saved | 0 / 0 s | 3/7 | 1 | 32.81 ms |

The first complete Early run supplied the comparison. The first attempt shifted segmentation, so three of its five extras were outside annotation windows. The second attempt lost input after the scored answers. We retained both failed runs. Standard's only timely card was ready 103 ms before speech and its modeled display arrived 4 ms late. All three timely Early results had at least a second of margin. Wrong exposure rose from 18.39 s to 87.67 s.

## 4. Which prefix should need a request signal?

We replayed saved decisions before changing the product. Policy P requires the same eligible leader on two adjacent prefixes of one speech segment. Only the current prefix must carry the request signal. A neutral first prefix may establish stability. Final speech is evaluated separately.

| Decision rule | Timely | Wrong exposure | Carry-over |
|---|---:|---:|---:|
| Previous Early | 3/7 | 87.67 s | 29.59 s |
| P, request required on the second prefix | 5/7 | 86.13 s | 28.05 s |
| P2, one strong result | 4/7 | 86.13 s | 28.05 s |
| P3, stability at a smaller margin | 3/7 | 87.67 s | 29.59 s |
| P4, two votes | 3/7 | 87.67 s | 29.59 s |
| P2 + P3 + P4 | 4/7 | 86.13 s | 28.05 s |
| Lexical evidence in the question | 3/7 | 87.67 s | 29.59 s |
| Twelve-second timer | 3/7 | 20.62 s | 8.58 s |
| Segment change | 3/7 | 77.82 s | 26.89 s |
| P plus segment change | 5/7 | 76.28 s | 25.35 s |

P2 required two distinct supporting terms including one in the card question and a margin of at least 0.010. P3 required the same top result on three prefixes with margins of at least 0.004 and request evidence on the last two. P4 required two request votes in up to three prefixes and a current request.

The timer cut reading time. The earlier segment rule required two sufficiently informative non-continuation prefixes or a qualifying final. It missed the targeted 25% reduction in carry-over. A later exception for a single leader reached 6/7 but doubled extra episodes from one to two and increased wrong exposure to 130.04 s. Requiring a distinctive term gave the same result. We rejected both exceptions.

The Rust decision logic matched 2,428 simulator comparisons across three traces and two acknowledgment delays. All comparisons used the same conversation.

## 5. Metal, scheduling and recovery

Nineteen sequential 1× runs compared three short windows on one Apple silicon machine. Values are the larger channel p99 in milliseconds among processed blocks. Partial runs cannot show what the latency of lost blocks would have been.

| Whisper and scheduling | Load window | No-decode window | Target window |
|---|---:|---:|---:|
| CPU, four threads | 7,995 Partial | 19 | 1,283 and 11,543 Partial on repeat |
| Metal, existing order | 326 | 13 | 318 |
| CPU, alternate channels | 1,749 | 64 | 14,450 Partial |
| Metal, alternate channels | 1,041 | 48 | 82 |
| Separate CPU workers | 724 Partial | — | 7,136 Partial |
| CPU with prefix limit | 2,090 Partial | — | 3,051 |
| CPU, two threads | — | — | 2,701 |
| CPU, six threads | — | — | 2,258 |

Alternation helped one Metal window and hurt another. Separate workers could still fail to drain. The existing order with Metal completed all three windows and preserved both timely control answers. The no-decode window tested queue handling only. CPU load varied and short runs reset recognition history. This does not establish hardware requirements.

Synthetic release runs covered CPU-only and automatic selection. Two initial synthetic phrases did not produce the expected early card. The documented synthetic fixture passed with the original assertions. Diagnostic runs confirmed both weight allocations on Metal. Injecting a returned failure during preparation of the second context or the first decode produced two CPU loads and a successful Early check. A returned decode failure retries the same buffer once. A native crash or hang remains outside this recovery mechanism. Standard remains the default.

## 6. Full background control with P and automatic acceleration

We froze the logs of the single full 1× run before scoring. The session used two local audio tracks, Whisper base, Silero, local E5 and the native session engine. Both recognizers loaded weights on Metal and stayed there. Both channels processed all 31,805 blocks each. Archived PCM matched the inputs. The app delivered 58 Call and 87 Mic finals, drained in 36.3 ms and exited successfully with a Saved archive.

| Outcome | Result |
|---|---:|
| Timely availability and timely acknowledgments | 5/7 each |
| Timely inside / outside the earlier pilot | 3/4 and 2/3 |
| Lead after acknowledgment | 1.36–7.29 s |
| Extra displays / disruptive switches | 1 / 0 |
| Extra displays per ten minutes, whole file / through last Call audio | 0.472 / 0.754 |
| Wrong exposure from the extra display / carry-over | 46.576 s / 39.457 s |
| Retrieval median / p95 / p99 / maximum | 10.23 / 83.71 / 598.03 / 2,296.51 ms |

All five answers still qualified with a 40 ms shift and with voice activity detection as the speech boundary. The two missed targets each had the correct candidate on top at some point, but request evidence and a qualifying leader did not coincide often enough.

The original performance check failed. Of 430 searches, 39 took longer than 50 ms. The queue rejected two neutral submissions. Another 163 prefix attempts found the decoder busy. Neither event type implies lost audio, and neither explained the two missed targets. The cause of the long tail is unresolved. The subsequent decision to open an opt-in PR retained this failed measurement and made latency a diagnostic for that scope. The six-of-seven criterion for considering a new default still failed.

## 7. Follow-up experiments on the frozen run

### A. When should the card disappear?

Keep the original publication times fixed. Use only signals already delivered to the application. Measure continuous useful time from acknowledgment until speech. Of the full timeline, 701.888 seconds had labels and 570.312 seconds remained unknown.

| Removal rule | Wrong exposure | Carry-over included | Useful time | Continuous until speech |
|---|---:|---:|---:|---:|
| P as observed | 86.033 s | 39.457 s | 17.081 s | 5/5 |
| Ten seconds after publication | 12.954 s | 2.954 s | 17.081 s | 5/5 |
| Delivered Mic final lasting at least two seconds and starting after publication | 11.298 s | 0 s | 17.081 s | 5/5 |
| Next submitted Call segment | 9.379 s | 0.900 s | 17.081 s | 5/5 |
| Earliest of the three triggers | 8.479 s | 0 s | 17.081 s | 5/5 |
| One-second negative control | 1.000 s | 0 s | 4.509 s | 0/5 |

Here the Call trigger acts on the first new segment submission, earlier than the multi-prefix rule in the previous experiment. The combined rule reduced wrong exposure by about 90% on this trace. Its advantage over the next Call segment alone was 0.900 s in a single interval. All variants still produced the original extra display. The one-second control preserved the count of timely acknowledgments but removed every useful card before speech. This illustrates why acknowledgment alone cannot measure usefulness. Manual pinning and return to Live were modeled synthetically. A joint replay must check whether removal changes later searches.

### B. Can a different publication rule reach six?

The simulator reproduced 454 submissions, 430 search results and applications, 22 submissions suppressed by a held result, two queue rejections, six publications and six actual acknowledgments. Remembering the previous request signal or carrying a recent request into a final decision left all 430 decisions unchanged. Both variants retained 5/7 timely answers and 86.033 s of wrong exposure.

Requiring three stable prefixes, alone or with both memory rules, changed a decision that P had already acknowledged. The recorded app consequently skipped a search needed by the alternative. Only one timely target was established before divergence. The six remaining outcomes are unknown. Counting those as failures or assuming the original searches still existed would bias the comparison. No variant demonstrated 6/7.

### C. Can we claim generalization?

Two additional audio pairs were inventoried. One was kept sealed during this audit. Earlier work had already evaluated material from both candidate conversations. Neither qualified as an independent holdout. No fresh P score was computed. A blind annotation package can support development on familiar material, but it cannot restore independence.

## 8. Full replay of the clearing rules

The [two-run comparison](early-clearing.md#results-and-selection) allowed recognition, retrieval and acknowledgement to change. Clearing on the next Call segment reduced wrong display from 86.033 to 9.606 seconds compared with the earlier full control. The combined policy reached 8.442 seconds. Both kept the same five timely answers visible through speech onset. On each fixed event stream the extra benefit of Combo was under one second. The simpler Call rule was selected. No change was made to policy P for publishing cards.

## 9. Publication after the Call change

The [offline publication study](early-publication.md#results) recomputed all previously suppressed rankings and tested seven policies. Recent top-five support added a sixth timely acknowledgement on both traces without increasing wrong display. The union reached seven on both, but the additional answer carried into the next window. A weak-match guard delayed the false display until the next prefix or the final utterance. This explains why evaluating only the first rejected result would overstate success. No candidate satisfied the full criteria. The product still uses P.

## 10. Native K and UG with Call clearing

The [full native comparison](early-native-comparison.md#native-results) reproduced six timely answers for K and seven for UG, each with at least one second of modeled lead. Both retained an irrelevant answer. UG reduced direct error but increased carryover, leaving 9.430 seconds of labeled wrong time against 9.345 for K. The [index ablation](early-native-comparison.md#semantic-results) removed that false choice on both prior traces but also lost a useful UG opportunity and introduced an unrelated one. Keep P and the full index. Test whether the card answers the specific request before promoting any more permissive rule.

## 11. Local relevance veto for UG

The [frozen Qwen3-Reranker-0.6B replay](early-ug-reranker.md#results) removed the false prefix and final. Labeled wrong time fell from 9.430 to 0.879 seconds. Even with zero latency the veto dropped three correct answers, leaving four of seven on all three traces. Median delay alone retained seven. A slower per-pair p95 scenario with the veto retained three on the primary trace. Keep P with Call clearing.

## 12. Conservative veto and separate relevance controls

The [conservative veto study](early-ug-soft-veto.md#results) selected 0.1 on synthetic development pairs. It kept six timely answers with no extra on the primary replay, up from four with 0.5. It still lost a useful answer even at zero cost. The held-out pairs retained 23 of 24 positives and rejected only 9 of 24 negatives. A separate diagnostic on two earlier conversations retained all five expected top-ranked matches. These previously studied conversations cannot establish generalization. Keep P and Call clearing.

## What to verify next

Check reading during pauses and continuations in a native window, especially when the next segment begins before the reader finishes. Freeze a genuinely new evaluation set with a pre-existing library and independently timed references before tuning. Evaluate weaker hardware and search stalls separately from answer quality.
