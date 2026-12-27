# Evaluating Early suggestions

[Issue #41](https://github.com/MicrowaveDev/micro-trainer/issues/41) tracks the implementation. All three studies use the product code at 581d5da. Standard is the default and Early uses policy P by explicit choice. Three independent workers use immutable inputs. The coordinator freezes the protocol, checks results and integrates documentation. The studies do not change app behavior. Recordings, private reports and raw events stay outside Git.

## Shared protocol

Freeze the alternatives and their parameters before scoring. Reproduce P first. Stop the comparison if control events disagree. Match the original Call segment time and both document and block keys. A continuous display can earn credit for at most one target. Count readiness and acknowledgement before Mic speech separately. Report 0.5 and 1 second margins, sensitivity to a 40 ms shift, extra episodes per ten minutes, disruptive switches, time showing a wrong card and carryover. Separate labeled and unknown intervals. Keep labels and future events out of decisions. Two simulated frames approximate acknowledgement. Reading is unobserved.

## A. Clearing a suggestion

Keep publications fixed in the full replay log. Compare P with a time limit, sustained Mic speech, a new Call segment and a combination. Use the time at which each signal became available to the app. Measure lost useful time and test manual pinning and Follow live. Target less than 20 seconds of wrong-card time in labeled windows, with no lost timely acknowledgements or new disruptive switches. Preserve at least one second of reading time wherever available. Check for premature clearing separately. Fixed publications cannot model a fresh search.

## B. Showing a suggestion

Compare P with short-lived request memory, leader stability across more revisions and a separate final-utterance decision. Use observed candidates, features and actual result times. Do not invent missing searches after a hold. Report the first divergence and the fraction of unknown outcomes. Target at least six of seven timely acknowledgements while preserving all previous hits. Extra episodes, disruptive switches and wrong-card time must not increase. Keep the original clearing rule. Never tune policies by target ID.

## C. Independent recordings

Prepare up to three new Call and Mic pairs. Check provenance, duplicate content, synchronization, language, an independent library and labels. Exclude inputs used during development. Freeze inputs, P and the procedure before seeing results. Evaluate unchanged P separately on each eligible interview with an independent reference. If that reference is missing, assess readiness and prepare blind labeling materials only. Model answers cannot serve as ground truth. Keep evaluation recordings out of A and B tuning. Reserve a separate sealed set for a future combined check.

## Independent review before execution

- A may use delivered Mic finals and submitted Call segments. Only the scorer sees annotated speech boundaries. Bind timers to card versions and prevent stale state updates from restoring cleared cards. Measure continuous visibility from acknowledgement to speech and the fraction of the useful window retained. Simulate manual pinning across a card change, history, scroll position and a return to empty Follow live.
- B checks request order, current serial, timeout, cancellation, polling every 75 ms and validation after two frames. Verify actual acceptance for P. For alternatives report simulated results and uncertainty bounds after divergence.
- C must reserve at least one pair before scoring. Check for re-encoded copies, prior processing and evidence that the library predates the interview. Report the number of eligible independent pairs separately.

## Decision

Each worker returns reproducible scripts, input hashes, checks, results by variant and limitations. The coordinator verifies primary events and negative controls. Meeting the target on a familiar recording warrants a separate combined check. A default change requires independent interviews and a native reading test.

[Results and limitations](experiment-history.md#7-follow-up-experiments-on-the-frozen-run) include the unsuccessful variants and negative control.
