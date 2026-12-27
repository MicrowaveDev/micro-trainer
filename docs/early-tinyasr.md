# TinyASR and early answers

[Issue #51](https://github.com/MicrowaveDev/micro-trainer/issues/51) · [Early](early-live.md) · [Publication rules](early-publication.md) · [Native control](early-native-comparison.md)

Can English streaming recognition make a useful card available sooner without increasing false displays? The [published benchmark](https://dkaraush.github.io/tinyasr/benchmark.html) uses full-context decoding. Our question concerns live partials. The installed control uses Whisper Base, Silero, P and Call clearing.

## Ownership and scope

The coordinator owns this protocol, license metadata, independent checks and aggregate publication. One worker owns A, B and C in sequence using isolated local tools from application revision a3e60b4. Freeze source, model and fixture digests, runtime and scoring assumptions before measurement. Use [TinyASR](https://github.com/dkaraush/tinyasr) and the [English pack](https://huggingface.co/TelegramMessenger/TinyASR) in a private harness. Keep distribution, product integration, device capture, the installed app and its defaults out of scope. Use only saved local recordings. No network during inference. Keep private text, per-case keys, scripts, hashes and logs outside Git.

## A. Streaming recognition on Call

Use the complete 1,272.2-second primary Call track to retain real context. Check mono PCM16 at 16 kHz, deliver ordered 40 ms blocks without future samples, and timestamp output at availability including compute. Accelerated input is acceptable with a causal virtual clock that charges processing and backlog. Report measured processing and modeled availability separately. Reproduce the frozen Whisper Base control from the existing native P and Call trace. Preserve its physical segment boundaries and final text for the hybrid comparison.

Capture TinyASR English partial replacements, committed words, pauses and final flush. Never feed an offline second pass back into a live decision. Compare Whisper snapshots with two views of the same TinyASR stream. Sample at the existing 880 ms cadence within speech and separately emit on changed text. Require advancing audio and suppress duplicate evidence. Keep committed context within each segment. Explain segmentation differences and any unavailable timestamps. For all seven timed targets and the known negative, compare the earliest usable words, corrections and stability. Report throughput, compute p50/p95, CPU and peak RSS. No WER claim without independent verbatim labels.

## B. Frozen publication replay

Validate the previous P control first (436 searches, five timely answers, one extra and 9.605820 s labeled wrong time within 1 ms). Keep the same library, request detector, E5, Call clearing and reference. Score P, K and UG on both TinyASR views and compare with the matched Whisper history. Use the [queue and acknowledgement protocol](early-publication.md#replay-requirements). Recompute ranks on new text using the same offline pack. Count a continuous key once and a return after a gap separately. Include stale and skipped work, repeats, wrong targets, direct error, carryover and unannotated exposure. Report accepted lead through Mic onset, 0.5 and 1 s margins and a 40 ms delay sensitivity. Explain the two historical misses, false match, later correct use of the same card and useful one-term case.

The target for a subsequent native trial is seven correct continuous acknowledgements at least one second early, zero extras, wrong targets or disruptive switches, under two seconds of labeled wrong time and no lost audio. Prefer P if it meets the target. Treat all results as development evidence on a familiar conversation. A failed gate does not cancel C.

## C. Dual-channel feasibility

Run TinyASR in separate Call and Mic sessions with one shared model where supported. Process all available complete saved pairs from the prior three conversations. Use the original separate tracks, document resampling, lengths and unmatched tails. Keep independent clocks where synchronization is unknown. Verify final delivery and teardown, sample coverage, empty or duplicate outputs, word timing validity, CPU, peak RSS and combined processing relative to audio duration. Compare finals to available historical text only as a diagnostic. Report endpoint behavior and any missing evidence. Distinguish throughput from sustained live capture. A future interview requires a separate run once available.

## Exit evidence

Preserve commands, executable checks, source and model pins, results and limitations. Report any departures from protocol. No adoption on incomplete evidence. No evaluation of reading, physical paint, microphone permissions or cross-platform speed from this replay.

## Review amendments before execution

Use the later of block end and previous completion plus measured push cost. Never backdate a hypothesis to word start. Anchor sampling in the input timeline and take only already available evidence. Observe segment changes when they become available. Verify the 436 observed top fives within 1e-5 and recover the other 22. Merge every original Call final at delivery, including late finals without an original submission. Apply product segment and closure checks before serial cancellation. Recompute request and continuation from new text. Use all nine stream and rule combinations. Repeat simulated timing with warm E5 cost floors of 100 and 500 ms for imputed searches. Separate 40 ms acknowledgement transport from the scoring clock shift. Interleave channels on their own elapsed clocks and finish both including trailing samples. Distinguish cold and warm execution, thread count and host architecture.

## Results

**Retain Whisper Base, P and Call clearing.** No combination met the advancement criteria. The best streaming hybrids offered more time on some questions, lost a short opportunity on another and still showed the known irrelevant answer. These results concern an offline adapter on one familiar English conversation. They do not measure live UI paint or compare final word error rates.

### A. Streaming and availability

We used [TinyASR 39021c5](https://github.com/dkaraush/tinyasr/tree/39021c5372df3d311c9968583c60331e03ab097b) with the [pinned en-ru-uk pack](https://huggingface.co/TelegramMessenger/TinyASR/tree/7a22af6ecb5b28aab96afb92be6b528b079a4d7d/models), English selected, one thread and default beam on Apple silicon. The runner processed 31,805 blocks plus finish in 200.69 s for 1,272.2 s of audio. CPU time was 175.38 s and peak process RSS 470 MiB. The initial interval overlapped compilation. Actual elapsed decoding cost affects internal refresh scheduling, so accelerated runs can differ from paced playback.

The p95 cost per call was 9.3 ms. Under sequential processing the modeled lag behind block end reached 143 ms at p95 and 1.094 s at maximum. Short typical calls do not guarantee low tail latency. The stream yielded 772 partial events. With the original speech boundaries the 880 ms adapter emitted 345 prefixes and the change-driven adapter emitted 688. Whisper had 400. We checked all 400 against replayed Silero state. The hybrids used TinyASR for partials and retained the original Whisper finals.

### B. Publication

All 2,180 observed top-five positions and 436 native P decisions matched. We also recovered 22 hidden searches. The table uses the same archived Whisper trace across the three policies. Earlier [native K and UG runs](early-native-comparison.md) used fresh recognition and different timings.

| Prefix source | Policy | Timely through onset | At least 1 s early | Extras | Labeled wrong time |
| --- | --- | ---: | ---: | ---: | ---: |
| Whisper | P | 5/7 | 5 | 1 | 9.606 s |
| Whisper | K | 6/7 | 6 | 1 | 9.606 s |
| Whisper | UG | 7/7 | 6 | 1 | 9.795 s |
| TinyASR every 880 ms | P | 5/7 | 4 | 1 | 9.691 s |
| TinyASR every 880 ms | K | 5/7 | 5 | 2 | 18.606 s |
| TinyASR every 880 ms | UG | 5/7 | 5 | 2 | 17.725 s |
| TinyASR on change | P | 5/7 | 5 | 1 | 10.084 s |
| TinyASR on change | K | 6/7 | 6 | 1 | 10.084 s |
| TinyASR on change | UG | 6/7 | 6 | 1 | 9.755 s |

On the first historical miss, changing text with K or UG gave 5.387 s of lead versus 2.163 s with Whisper. Only Whisper UG recovered the other miss, with 0.422 s of lead. At fixed cadence K and UG both introduced an incorrect target. The false episode survived every combination.

We independently checked 54 queue traces and 108 timing scores. With a 100 ms minimum on imputed search time, change-driven UG still retained six answers. At a 500 ms minimum it retained just one, with 116 submissions rejected as busy and 451 stale results. These are stress tests. The adapter did not measure UI scheduling, simultaneous live recognition and retrieval, or competition with a real meeting.

### C. Dual-channel feasibility

Each pair ran in a fresh process with two sessions sharing one model. The primary pair was already mono 16 kHz. We converted older stereo Call and mono Mic audio from 48 kHz to mono 16 kHz with afconvert. We ordered 40 ms blocks by end time from each channel's own start, Call first on ties, using one serial worker. Lag includes measured service and modeled waiting from block end across both channels, including finish. The elapsed ratio divides processing time by the longer track duration. Setup took 186–252 ms separately.

| Pair | Longer track (s) | Elapsed (s) | Ratio | CPU (s) | Peak MiB | Lag p95 (s) | Max lag (s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Primary | 1,272.20 | 532.34 | 0.418 | 448.05 | 423 | 0.871 | 5.721 |
| Older 1 | 1,851.20 | 999.94 | 0.540 | 723.30 | 390 | 4.496 | 10.052 |
| Older 2 | 2,291.03 | 829.59 | 0.362 | 768.24 | 606 | 0.270 | 4.732 |

All six tracks reached finish with complete sample coverage. We kept the extra 55.96 s of Mic and 0.20 s of Call on the older pairs. Word times were valid. One end-of-utterance timestamp extended 37.3 ms past the input after the final short block was padded internally. The same primary Call samples gave 903 committed words in A and 908 in C. Timing-dependent output can vary between runs. Historical transcripts are machine-generated and cannot establish accuracy.

As a post-study diagnostic, we replayed identical per-block costs with independent service clocks. Peak Call lag fell to 1.135, 4.664 and 1.997 s respectively. Peak Mic lag still reached 7.194 s. This calculation assumes no contention and unchanged recognition costs. It cannot predict actual concurrent execution.

Average throughput was sufficient on this host. Bursts can still delay a useful answer by several seconds. Keep the existing backend. If revisiting TinyASR, measure paced Call latency under concurrent Mic load and check endpoint bounds before integration. Reserve a new interview for independent evaluation.
