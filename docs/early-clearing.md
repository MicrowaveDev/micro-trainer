# Clearing automatic Early suggestions

[Issue #43](https://github.com/MicrowaveDev/micro-trainer/issues/43) · [Earlier experiment A](experiment-history.md#7-follow-up-experiments-on-the-frozen-run) · [Reader behavior](ui.md#early-answers)

## Decision and scope

Someone reading an answer during an interview needs stale automatic content to disappear without losing a manually selected answer. Test whether clearing on the next Call segment is enough. Compare it with the first of three triggers. The earlier simulation fixed publication times. This comparison lets recognition, retrieval and display acknowledgements change in each run. Keep Standard as the default. Do not change policy P, model selection, queue capacities, language support or the archive format.

The coordinator owns this plan, input verification, acceptance, integration and publication. One worker owns implementation, synthetic tests and isolated measurements from base 50880c4. Review the protocol before implementation and verify the resulting diff before handoff. Keep data, measurement code, recording paths and per-question results outside Git.

## Rules under test

- **Call** clears the automatic card on the first subsequently submitted physical Call segment with a strictly greater segment start, including neutral prefixes. Ignore late closed prefixes. Retain the existing independent request boundary. Do not treat a manual question as microphone or Call audio.
- **Combo** adds two triggers to Call. Clear ten seconds after publication on a monotonic session clock, including in silence, or upon delivery of a final Mic utterance lasting at least two seconds whose start is at or after publication. Use the actual delivery time. A delayed old final cannot clear a newer version. Whichever trigger fires first wins.
- Clearing makes the automatic Live selection empty and cancels pending acknowledgement for that version. It must not delete history, restart search for a held segment, accept stale work, prevent valid results for the new segment or resurrect the old card. Keep manual pin, selected style, scroll position and history. Follow live must show the current card or an empty reader.
- Implement Call as the minimal product candidate. Build Combo as an isolated alternative from the same commit, with a reviewable patch and tests. Ship only the selected behavior. No runtime experiment switches, telemetry or extra settings.

## Verification before measurement

Check actual transitions in the mocked IPC reader and Rust state machine. Cover neutral next prefix, same segment, continuation, stale and late submissions, queued ranking and paint, no replacement, valid replacement, repeated clear, pin, scrolling, history, Follow live, Stop and restart. For Combo test the exact timer and Mic boundaries, stale timers and finals, silence and overlapping triggers. Confirm Stop still archives previously accepted display events without a late hold. Run the frontend build and browser suite, Tauri with and without Whisper and with CPU-only Whisper, plus synthetic speech and archive checks. Validate both instrumented release builds with a short synthetic positive control before using the full input.

## Background comparison

Freeze input digests, code, patches, runtime options, scoring rules and order before launch. Run Call then Combo sequentially at 1× on the same complete pair, once each in a fresh process. Use native release sessions with local English retrieval, all topics, Whisper base Auto, Silero and the same E5 pack. No desktop window, device capture, playback, network or concurrent builds. Use a private offline harness. Poll every 75 ms and model two frames, rechecking the version and keys. Credit only accepted acknowledgements. Log publications, clears with reason and version, requests, stale results, actual backend placement, block processing, errors and drain. Freeze both runs before scoring. Preserve failures and retry only a documented measurement failure. A real failure counts against the candidate.

Require Saved, exit zero, exact PCM on both tracks, 31,805 blocks processed per channel, no lost blocks, both final flushes before cutoff and no fatal errors. Confirm Metal placement in both contexts and report fallback, queue rejections, busy prefixes, search p95 and stop latency. A fallback or incomplete input makes a timing comparison inconclusive. Keep physical visibility and human reading outside these claims.

## Scoring and choice

Use the frozen reference only after collection. Match the original segment start to labeled Call windows and exact document and block keys. Credit one target per continuous display episode. Compare readiness, accepted lead, 0.5 and 1 second margins, a 40 ms shift, VAD and continuous useful time from acknowledgement until Mic. Count extra episodes, disruptive changes, repeat displays and wrong-card time as a union over labeled intervals. Separate direct mistakes from carryover and report unannotated time. Report removal triggers and the effect of recognition differences. Replay both rules on each fixed event stream as a sensitivity check where possible. Missing searches remain unknown.

Require the same five timely targets as the previous full control, continuous display through speech onset with at least one second of useful lead on those targets, less than 20 seconds of wrong display, at most one extra episode and no disruptive changes. Inspect any new incorrect target or repeat. Treat retrieval p95 as diagnostic. Prefer Call when both pass unless Combo saves at least two additional seconds of wrong display with no loss of continuity and the direction holds on both fixed traces. This is a practical decision threshold for this comparison. If neither passes, keep the current release behavior and report why. Do not infer generalization from a single familiar recording.

## Review amendments before launch

Record the changed Live ID, version, sequence and cause synchronously for each clear, including Mic and timer clears. Check deadlines in silence and before processing competing events. Process Mic only in an active session. Keep acknowledgement suppression separate from visibility. After a Mic or timer clear the same held segment cannot reappear, even on a later request. Check a late old final arriving after a newer prefix, stale rankings and delayed paints. Update the product and reader guides for the selected behavior.

For paired sensitivity analysis derive original boundaries independently. Never transfer an actual Combo clear to the simulated Call trace. Label unavailable decisions after divergence as unknown. A new incorrect card on a target is a regression even within the extra-episode budget. Infrastructure failures cannot establish superiority. Report a technical failure separately from an unsuccessful policy.

## Results and selection

**Select Call.** Both candidates met the primary criteria. Combo saved 1.163 seconds of incorrect display on the two full runs, below the two-second decision threshold. Its additional triggers did not prevent the extra episode. The product keeps the simpler new-segment rule. Combo stayed in an isolated measurement build.

| Full background replay | Earlier P control | Call | Combo |
|---|---:|---:|---:|
| Acknowledged in time and continuous until speech | 5/7 | 5/7 | 5/7 |
| Wrong card in labeled intervals | 86.033 s | 9.606 s | 8.442 s |
| Carryover included in wrong time | 39.457 s | 0.928 s | 0 s |
| Useful time from acknowledgement to speech | 17.081 s | 17.019 s | 15.830 s |
| Shortest timely acknowledged lead | 1.365 s | 1.218 s | 1.012 s |
| Extra episodes / disruptive switches | 1 / 0 | 1 / 0 | 1 / 0 |
| Search p95 | 83.71 ms | 58.96 ms | 93.64 ms |

Call cleared all six suggestions on later segments. Combo cleared three on Call, two on Mic and one by timeout. Neither run showed a repeated suggestion for a cleared segment. Both retained the same five timely answers under a 40 ms delay and when scored against the VAD boundary. With the delay, Combo's shortest lead fell below one second. Remaining wrong time came mostly from the initial extra suggestion. Improving that choice is a separate retrieval and publication problem.

### Sensitivity to recognition timing

| Fixed publication stream | Simulated Call | Simulated Combo | Additional reduction |
|---|---:|---:|---:|
| Call run | 9.606 s | 8.678 s | 0.928 s |
| Combo run | 9.350 s | 8.442 s | 0.907 s |

These simulations reconstruct each rule's boundaries from delivered events. Neither needed a missing search. All final transcripts matched across the two runs, but prefix timing and availability varied. The prefix recognizer was busy on 81 attempts with Call and 152 with Combo. Neither search queue rejected work. One run per rule cannot attribute latency or recognition differences to the clearing rule.

Both sessions used Metal in both contexts, processed every audio block, matched the original PCM, flushed both channels and finished Saved with exit code zero. The initial checker expected the number of archived cards to equal the number of display events. The archive deduplicates by ID and text hash. Checking the five distinct pairs in first-seen order accounted for all six displays in each frozen run. No replay or recording was changed to correct the check.

Rust tests and a mocked IPC browser exercise covered late events, a neutral next segment, keyboard pinning, changing style, preserving scroll, history and returning to an empty reader. Synthetic release tests covered speech and E5 with Auto and CPU-only builds. The full runs used a native session with modeled acknowledgements. Actual window visibility, reading, independent conversations and slower machines remain unverified.
