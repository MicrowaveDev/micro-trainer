# Evidence for publishing an Early answer

[Issue #45](https://github.com/MicrowaveDev/micro-trainer/issues/45) · [Call clearing](early-clearing.md) · [Earlier studies](experiment-history.md)

## Question

Can the reader get the right answer before speaking even when the leader is only briefly eligible? Can a weak match be withheld without also losing the right answer later? Two known misses and one false display motivated this development study. Their ranking patterns informed the hypotheses. This is exploratory work on one familiar recording. It is not a blind test.

The coordinator owns this protocol, evidence checks, selection and documentation. One worker builds the offline replay, runs all variants and returns a private report. No shipping code changes. Keep Standard, Call clearing, speech recognition, E5, library, request detector, manual pinning and archive behavior fixed at 5159551. Avoid reprocessing audio. Keep inputs, text, identifiers, per-target results and model files outside Git.

## Inputs and controls

Freeze source, input hashes, rules and timing assumptions before scoring. Use the complete Call trace from the clearing study as primary. Use the complete Combo trace from the same conversation for sensitivity only. Reproduce each recorded P run with its native clearing first, including ranking decisions, stale work, visible episodes, actual acknowledgements and timing. Require 436 and 433 observed searches respectively, six accepted displays each, the same five timely answers, one extra each and wrong time within 1 ms of 9.606 and 8.442 s respectively. Stop on unexplained differences.

For all candidate comparisons use Call clearing on both streams. Reconstruct from delivered submissions, never copy Combo timeouts or Mic clears. Reveal the reference only to the scorer. For each focal window record the correct card's observed rank, score, distinct-runner margin, term support, request flag, stability, queue status, acceptance time and exact first failure. In a negative window track the false leader and any replacement. Distinguish an unavailable candidate from a rejected one.

## Frozen variants

Use the product's exact terms, score floor, distinct competitor and prefix adjacency. A series stays within one physical segment, increments revision by one and advances end time. Reset on a gap. Current request evidence is always mandatory. Never use card identity constants, phrases from the recording, timestamps, labels or future events in a rule.

- **P** is the current policy. Two adjacent eligible prefixes must agree on the card. The final stands alone.
- **R** also permits an eligible current leader if it ranked first on the previous adjacent prefix, even if previously ineligible.
- **K** also permits a currently eligible leader supported by at least two distinct shared terms including one in the card question if it appeared in the top five of at least two of the three preceding adjacent prefixes. Require all three prior prefixes. This tests a brief jump to first place.
- **S** also permits the same top card on three adjacent prefixes when the current score is at least 0.78, margin at least 0.004 against a distinct competitor, at least one shared question term and at least one of the preceding two prefixes passed the normal leader criteria for this card.
- **G** adds a guard to P. A prefix publication with fewer than two shared terms must also have the same raw top card on three adjacent prefixes and share a question term. A final with fewer than two shared terms requires a shared question term and the same raw leader on the last two adjacent prefixes of that segment.
- Test the union of P, R, K and S with and without G. Apply G after the union. All other finals use P. No parameter search after inspection. Report negative results and all regressions.

## Replay requirements

Use original observed searches wherever possible. If a changed acknowledgement exposes a previously suppressed submission, compute its top five with the pinned offline product E5 pack in an isolated process. Verify parity on recorded examples before using new ranks. Never treat missing output as an abstention. Report the first divergent event, measured and imputed latencies and unknown bounds where exact replay is impossible.

Simulate the single active and one waiting search, serial cancellation, timeout, late results, versioned acknowledgement, closed segments, hold suppression and new Call clearing causally. Preserve the observed polling schedule. Check the same version and keys again after two frames before modeled acceptance. Test gaps, stale work, no competitor, request-free input, stale paint, a held segment, reappearance and a new segment. Report sensitivity to slower missing searches and 40 ms display delay. Freeze replay outputs before scoring. Separate measured control events from modeled alternatives.

## Decision

Use original segment attribution, exact document and block keys and one credit per continuous episode. Score all seven timed targets, all negatives and all unannotated episodes. Report timely readiness and acceptance separately, continuous visibility until speech, 0.5 and 1 second margins, VAD, extra episodes, wrong-target displays, repeat appearances, disruptive switches and the union of wrong-display intervals including carryover. Report the time left unannotated.

A candidate for a fresh native replay must preserve the five existing timely answers continuously through speech with at least one second of acknowledged lead on the primary trace, reach at least six timely acknowledgements with at least 0.5 s of continuous lead on new hits, suppress the known false episode without a replacement or new extras, avoid wrong targets and disruptive changes, and reduce wrong time versus the matched P control. Check direction on the second trace and timing sensitivity. Unknown outcomes cannot establish success. Record partial improvements separately. Favor the simplest passing policy. Keep P in the app pending fresh replay and independent validation.

## Independent review amendments before execution

1. Recompute the 22 unsearched submissions on each trace before comparing alternatives. Include both the prefix and final that followed the false display. Verify all recorded top-five orders, scores (absolute tolerance 0.00001) and P decisions. Investigate any discrepancy before treating the replay as evidence. Keep the two episodes with the same card key separate when a blank interval intervenes.
2. Update policy memory on every search the worker actually processes, including rankings stale at application. Do not update it on held or rejected work. Every submission cancels the previous pending acknowledgement before queue admission. For G on a final, both adjacent raw prefix leaders must match that final card. R, K and S extend P individually. Test P, R, K, S, G, the union and the guarded union.
3. For missing work use measured warm E5 service time, with sensitivity to a 100 ms and a 500 ms minimum. Preserve observed delivery times on unchanged paths. Use the actual poll schedule and two modeled 60 Hz frames on new paths. Test 40 ms of additional acknowledgement delivery delay inside the simulator separately from shifting all app timestamps by 40 ms during scoring. Distinguish exact controls from estimates under queue contention.
4. A separate blank interval creates a new episode. Inspect later valid use of a previously wrong card. Never count fewer archived unique keys as fewer display episodes. Report one-term matches separately, including valid ones lost by G. No positive claim on a trace with unresolved ranks or timing dependence.

## Results

**Keep P in the app.** The union found all seven timely answers on both traces. Every policy still produced the same false episode. The strongest isolated gain came from K, which added a timely answer without increasing wrong display time on either stream. None met the complete decision criteria.

### Reconstruction

The isolated product E5 probe ranked all 913 submissions. The top-five indices and scores matched exactly for all 869 previously observed searches. This recovered 44 rankings suppressed by the original hold logic. There were 22 such submissions on each trace. The native controls reproduced all six acknowledgements per trace and the original wrong-display totals of 9.605820 and 8.442363 seconds.

The table uses **Call clearing for both traces**. This changes the second baseline to 9.350 seconds. Each column pair shows the nominal timing case. Wrong time includes carryover in labeled windows only. Acknowledgement is modeled for alternatives.

| Policy | Timely, primary | Wrong seconds | Timely, second | Wrong seconds |
|---|---:|---:|---:|---:|
| P, current | 5/7 | 9.606 | 5/7 | 9.350 |
| R, previous raw leader | 6/7 | 10.731 | 5/7 | 9.350 |
| K, recent top-five support | 6/7 | 9.606 | 6/7 | 9.350 |
| S, three raw leaders | 6/7 | 10.731 | 6/7 | 10.284 |
| G, guard on P | 5/7 | 8.671 | 5/7 | 8.470 |
| U, union | 7/7 | 10.731 | 7/7 | 10.284 |
| UG, guarded union | 7/7 | 9.796 | 7/7 | 9.404 |

### What changed

- **A brief lead.** The correct card was already near the top before its first qualifying win. K used that history to confirm it 2.163 and 2.268 seconds before speech. P waited for another eligible win that never arrived. Across timing checks K retained more than two seconds on this target and preserved the original five.
- **A stable but weak lead.** On the primary trace R used an earlier raw win and gave 1.545 seconds of lead. On the second trace the corresponding prefix lacked a request. S recovered the answer later. U gave 1.545 and 0.615 seconds respectively. G reduced the primary gain to 0.422 seconds. The new answer also stayed active into the next window for 1.125 and 0.935 seconds respectively under Call clearing.
- **A confident false leader.** One shared term and a sustained high rank also occurred on a valid answer. G blocked the original false publication but the next prefix qualified. At a 500 ms service-time floor that result went stale and the final utterance still published the same wrong answer. The card was useful in a later, separate episode. Excluding the card globally would lose a correct answer.

### Limits and next step

The two streams, seven policies, three missing-search timing scenarios and two acknowledgement delays produced 84 replays. Scoring each with and without a 40 ms shift gave 168 comparisons. The coordinator independently checked rank parity, policy choices, continuous hits, extra episodes and wrong-display totals. U and UG reached seven timely acknowledgements in all 24 timing cases per policy. The false episode survived every comparison. The shorter wrong time with G reflects a delay in the error.

These runs reuse one conversation and frozen speech recognition. They cannot establish native queue behavior under a new workload, reading time on screen or performance on another interview. A useful next test would isolate K in native replay and evaluate whether the question and suggested answer agree in meaning on independent hard negatives. Preserve the later correct use of a previously wrong card. Do not select thresholds on these same examples.
