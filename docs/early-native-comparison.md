# Native K and UG comparison and false-display investigation

[Issue #45](https://github.com/MicrowaveDev/micro-trainer/issues/45) · [Frozen publication rules](early-publication.md) · [Call clearing](early-clearing.md)

## Objective and ownership

Can a reader receive an extra correct answer before speaking without extending the time spent on an irrelevant one? The offline comparison predicted six timely answers for K and seven for UG, but one incorrect display survived both. Treat both predictions as exploratory results on a familiar recording.

The coordinator owns this protocol, source verification, review, independent checks and aggregate publication. Two independent workers use isolated read-only snapshots of the same product at 5159551, with the documentation at 988347a. Worker A owns native replays. Worker B owns semantic analysis on previously frozen material. Preserve scripts, checksums, raw events, detailed reports and failed attempts privately. No shipping behavior, new settings, user interface or default change. No external inference, playback, device capture, personal data in Git or concurrent heavy computation during replay.

## A. Two full native sessions

Implement only the two experimental decision functions in isolated builds, not a UI or feature switch. Follow the [exact rules](early-publication.md#frozen-variants). K extends P with recent top-five support. UG applies G to the union of P, R, K and S, including the guard on finals. Use current request evidence and adjacent processed prefixes of one physical segment. Update policy memory after completed searches even if later stale at application. Held and rejected submissions cannot update memory. Keep Call clearing, manual pinning, history, queues, version checks, stop and archive behavior fixed.

Before collecting data, compare Rust choices with the previous offline K and UG decision traces on both input streams. Exercise gaps, stale work, a missing competitor, a neutral leader, guarded final fallback, suppression after acknowledgement and a new segment. Verify the release binaries separately on synthetic audio, including a real held event and exact archived PCM. Freeze rules, source diffs, input and binary hashes, runtime options, collection order and scorer before the full pair.

Run K then UG in fresh processes, one full 1× replay per policy. Use the same native release Hub, both 16 kHz PCM16 tracks, Whisper base Auto, Silero, English local retrieval over all topics and the verified E5 pack. Use the established offline background harness, polling every 75 ms and modeling two frames before verifying the current version and keys. Capture eligibility, ranks, submissions, rejections, stale results, publications, acknowledgements, clear reasons, warnings, archive and stop events. Keep the scoring reference inaccessible to the app. Freeze both journals before scoring. Preserve failures and retry only documented measurement defects.

Require exit zero, Saved, exact PCM, 31,805 processed blocks per track, complete final delivery and drain within three seconds. Compare archived card IDs and text hashes in deduplicated first-seen order. Confirm actual Metal weight placement in both contexts through shutdown. Report fallback, load, queue loss, skipped prefixes and search p95 separately. A broken or unmatched run cannot establish a winner.

Use the same segment windows and document/block keys as the prior study. Credit one target per continuous display, with a new episode after a gap. Report readiness and accepted lead strictly before Mic, continuous visibility through speech onset, 0.5 and 1 second margins, a 40 ms shift, VAD sensitivity, extras per ten minutes, wrong targets, disruptive changes, repeats, direct error, carryover and unannotated time. Explain differences from simulation by tracing candidate availability, policy, cancellation and timing. Separate earlier P measurements from this pair. One sequential pair cannot isolate hardware or prove generalization.

Keep automatic Follow live with no manual actions. Model frames at 60 Hz. Test stale acknowledgement cancellation, stop and reappearance after an empty interval. Count episodes separately from archive keys. Physical paint, manual pinning, scrolling and history navigation remain untested. Loss of audio, incomplete drain or CPU fallback rules out a speed comparison. If streams differ, compare both rules on identical available ranks within each new trace up to the first divergence. Mark unavailable evidence unknown.

## B. Why an unrelated answer passed

Use the previous frozen traces only. Keep the new native runs and the scorer separate. Examine the negative example, the later correct use of the same card and a correct one-term hit. Include both earlier streams, other positive and negative windows, and previously hidden searches. Recheck the negative label against available independent source material. Distinguish an unsupported question, a partial answer, an annotation ambiguity and recognition errors. Do not equate an ASR transcript with ground truth.

Before inspecting new ablations, register hypotheses and expected observations. For each focal case compare the requested task and constraints with what the card actually answers. Trace request detection, term overlap and rarity, rank and distinct competitor margin, stability and the publication gate across prefixes and finals. Test whether a repeated topic word, answer text in the embedding, or recognition drift explains the error. Use a matched ablation of the index with the same E5 pack where feasible, for example question-only versus the current question-plus-answer representation. Compare ranks and margins on the controls as well as the negative case. Check parity with recorded baseline rankings first. Treat score changes as diagnostic, without selecting thresholds on these examples.

Report evidence for and against each explanation, counterexamples, missing evidence and a next falsifiable test. A card blacklist, a recording-specific phrase or a blanket ban on one-term matches cannot count as a solution. Preserve all private text and identifiers outside Git. Finish any compute-heavy indexing before worker A starts the pair, or defer it until both journals close.

B cannot inspect A or communicate findings to A before both journals freeze. Verify 869 observed top-five rankings within 1e-5 and distinguish 44 hidden searches across the 913 queries. Remove answers only from E5 input. Keep complete original cards in lexical gates and fix processed prefix sequences. Report leader changes, publication decisions and any remaining false opportunity through all later prefixes and the final separately. Identify the provenance of any independent transcript. Without verified speech labels leave recognition errors unresolved.

## Decision

Compare each candidate against the historical P plus Call control and the matched offline prediction. Require the previous five timely answers to remain continuously visible with at least one second of acknowledged lead, at least one new continuous hit with 0.5 seconds of lead, no new wrong target or disruptive change, elimination of the known false episode without another extra and zero extras overall and lower labeled wrong time than the historical 9.605820 seconds for P plus Call. Report gains that fall short separately. If neither passes, retain P. Even a passing candidate needs independent recordings and native reading checks before a product decision.

## Semantic results

The baseline reproduced all 869 observed top-five lists, scores and P decisions exactly. The other 44 searches were reconstructed for sensitivity. Across 913 submissions, lexical evidence and request detection stayed fixed while the E5 input changed. Independent predicate checks covered 24,948 decisions across seven rules, two indexes and both observed and expanded histories.

The false match shared a preference expression with the requested task. The object of that preference differed. Repeated overlapping prefixes strengthened the same irrelevant card even as the wording changed. A separate provisional transcript still ranked that card first. There is no independently verified speech transcript to isolate the effect of recognition. The later correct request for that card and the useful single-term match both survived the index change.

Indexing questions alone eliminated the original false choice through the final on both historical streams. Top rank changed on 396 of 458 and 395 of 455 queries. The expected card appeared in the top five 54 times per stream, down from 57. The following counts are opportunities anywhere within a window on fixed expanded histories. They do not measure display or lead time.

| Rule | Correct windows with full cards | Correct windows with questions only |
| --- | ---: | ---: |
| P | 5 | 4 |
| K | 6 | 5 |
| UG | 7 | 5 |

One lost key in each row was a different block with byte-identical answer text in the same document. UG also lost a genuinely useful candidate when it fell to third place and gained an unrelated opportunity in a different window. A separate wording probe exposed another possible replacement error. Keep the full index. A blanket single-word veto would endanger a useful early answer.

A follow-up could test whether a small local reranker can identify what the user asks about. Pair requests with the same operation on different objects and different operations on the same object. Include unsupported requests and short correct matches. Freeze a decision rule on separate development data, then evaluate held-out conversations with no future text. Compare false episodes, retained timely answers, added p95 latency, memory and contention with speech recognition on multiple devices. No additional model was tested here.

## Native results

K and UG each completed the full 1,272.2-second recording at 1×. Both retained the five historical answers. UG recovered both previously missed answers. **Neither passed the no-extra criterion.** Keep P with Call clearing. UG is the stronger candidate for further study if a separate relevance check can suppress the false match.

| Measure | K | UG |
| --- | ---: | ---: |
| Correct through speech onset | 6/7 | 7/7 |
| Accepted at least 1 s early | 6 | 7 |
| First recovered answer, seconds before speech | 2.291 | 2.193 |
| Second recovered answer, seconds before speech | Miss | 1.052 |
| Extra episodes | 1 | 1 |
| Direct error, seconds | 8.451 | 7.594 |
| Carryover into labeled windows, seconds | 0.895 | 1.836 |
| Total labeled wrong time, seconds | 9.345 | 9.430 |
| Visible outside labeled windows, seconds | 3.256 | 4.690 |
| Search p95, ms | 42.7 | 39.5 |
| Drain, ms | 21.2 | 19.1 |

Each run had 0.472 extras per ten minutes, no incorrect target in a positive window, no disruptive change and one repeated card after a gap. The same card was wrong on first appearance and correct later. Seven and eight episodes produced six and seven unique archived cards respectively. Counts held under the 40 ms shift and the alternate voice onset measure. Direct and carryover times are rounded independently. UG shortened the false episode, but the second recovered answer continued 0.956 seconds into the next window. Its total was about 85 ms above K. Both totals were below the historical P result of 9.606 seconds. Timing differences across sequential runs do not establish a causal improvement.

Both release builds passed synthetic checks and matched all prior simulated decisions on processed searches (865 K and 863 UG). The fresh runs each submitted 462 requests. They held 24 and 25 after acknowledgement and completed 438 and 437 searches respectively. All 436 shared rankings matched. The first 195 processed decisions agreed, then UG accepted a correct answer one prefix earlier. Independent recomputation matched all 875 observed decisions. UG postponed the false match by 0.927 seconds until the next prefix supplied sufficient history. Both runs saved complete byte-identical PCM and delivered 58 Call and 87 Mic finals, with 31,805 blocks on each track. Both contexts loaded weights on Metal in each run. Peak process RSS was 829 and 1,273 MiB. One stale UG result had no request or publication. There were no busy prefix drops, backend fallbacks or warnings. The archived unique cards matched the acknowledged history.

A secondary check using the next logged state overstated wrong time by 91 and 227 microseconds. Recomputing both endpoints explained the discrepancy. The table uses the preregistered synchronous clear event. The native backend ran with modeled acknowledgements. Actual paint, reading and manual interaction remain unmeasured.
