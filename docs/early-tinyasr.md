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
