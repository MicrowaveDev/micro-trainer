# Transcription under load · #76

Base 1d70074. The coordinator owns integration and publication. A single implementation session owns investigation, product changes and validation. Keep measurement inputs synthetic and repeatable. Preserve saved audio before ASR, offline operation, all existing source permissions and the independent recording folder change in #75. No external API, credential access, device capture, real user archives, installation or merge.

## Q1 · Reproduce before tuning

Measure the existing 240/160 frame capacities and strict Call priority against equal audio durations at different packet sizes. Include simultaneous speech, finite decoder stalls, continuous Call, sustained overload, Stop and a disconnected decoder. Use deterministic synthetic tests. Record per-channel loss and latency or service delay and distinguish simulation from hardware. Vary one thing at a time where feasible. Timing shifts in historical transcripts cannot establish exact rejection counts or durations.

## Q2 · Integrity and diagnosis

Separate recording integrity from transcript completeness in persisted metadata and completion UI. Audio damage still takes priority. Show saved audio with a clear transcript warning when only recognition failed. Distinguish dropped audio at capture, queue full, disconnected consumer, model errors and shutdown timeout. Preserve the first meaningful cause. Record bounded per-channel audio duration high-water, dropped frames and samples, first and last affected times, without logging speech content. Preserve compatibility with older archives.

## Q3 · Queue policy

Bound buffered audio per channel by samples or milliseconds and bound memory even for tiny frames. Preserve order and nonblocking archive writes. Prefer Call while guaranteeing Mic service under contention. Explain chosen parameters against Q1. Verify short stalls, overload, stale suggestions, idle behavior and Stop. Do not mask dropped audio or introduce unbounded work.

## Q4 · Automatic offline repair

When live transcription loses frames and saved audio is intact, recover from the local recording after Stop. Keep original WAVs and live evidence intact. Reuse local models only. No network, suggestions or paid requests. Use ordered, complete, atomic output with clear provenance and accurate failure status. Guard against overlap, unbounded waits, cancellation, invalid files and overwrites. Test success and failures with synthetic fixtures. Document unsupported cases.

## Q5 · Integration

Update README, UI documentation and plan. Add findings and actual checks here. Run frontend build then mocked UI tests, locked offline archive and affected crate tests, desktop default and both Whisper variants. Review the final view for saved, transcript partial, restored and recording incomplete. Do not claim real hardware timing from fixtures. Coordinator reviews, verifies packaging and publishes the PR without merging.

## Measurements

Run `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml session::load -- --nocapture`. The legacy scheduler was measured before implementation and remains in the tests. The replacement uses the production queues. These are deterministic service simulations, with both tracks continuously active for 20 seconds. They measure time to dequeue. They omit real decoding, OS scheduling and hardware. Historical transcript timing cannot identify exact packet loss.

First withhold service for 3 seconds, then serve four packets per tick while two arrive. Offers precede service. All values are milliseconds, Call / Mic.

| Packet | Legacy rejected | New rejected | Legacy max wait | New max wait |
| --- | --- | --- | --- | --- |
| 5 | 1805 / 2600 | 0 / 0 | 3000 / 3395 | 3000 / 3765 |
| 10 | 610 / 2200 | 0 / 0 | 3000 / 3790 | 3000 / 3780 |
| 20 | 0 / 820 | 0 / 0 | 3000 / 4000 | 3000 / 3780 |
| 40 | 0 / 0 | 0 / 0 | 3000 / 4000 | 3000 / 3760 |

At 5 ms the old limits held only 1.2 / 0.8 seconds. Strict priority continued rejecting Mic while Call caught up. A 6-second budget per track covers the measured stall with headroom. It also caps PCM at 192,000 bytes per track, plus up to 2,048 packet allocations and channel bookkeeping. Tiny packets can hit the packet cap first. In a separate 6.5-second stall with 100 ms frames, each WAV retained 104,000 samples. Recognition rejected 8,000 samples per track. Stop drained the admitted packets in order.

Next allow one second of PCM work per second for two seconds of incoming PCM per second. Keep Call at 10 ms and vary Mic. The old policy processed 20,000 ms of Call with zero wait and **no Mic before Stop**. Changing capacity alone to 6 seconds admitted 6,000 ms of Mic and still served none before Stop.

| Mic packet | Mic admitted old → new | New served before Stop, Call / Mic | New rejected, Call / Mic | Max live wait, Call / Mic | Max wait observed during drain, Call / Mic |
| --- | --- | --- | --- | --- | --- |
| 5 | 800 → 7385 | 18615 / 1385 | 0 / 12615 | 1385 / 18590 | 1560 / 20000 |
| 10 | 1600 → 7390 | 18610 / 1390 | 0 / 12610 | 1390 / 18590 | 1530 / 20000 |
| 20 | 3200 → 7400 | 18600 / 1400 | 0 / 12600 | 1400 / 18450 | 1480 / 20000 |

Service includes the portion of a packet processed before Stop. Wait is measured from arrival, including for drain. The simulation drains fully to expose the backlog. Production waits up to three seconds for final recognition. Heavy overload can still lose speech, especially Mic, and exceed that deadline.

A fixed 2-to-1 sample ratio let live Call wait reach 6,665 ms at 10 / 5 ms. Use 2-to-1 normally and 16-to-1 above 250 ms of queued Call, with at most 32 consecutive Call packets while Mic waits. This deliberately sacrifices Mic latency under pressure. A single coalesced wake signal replaces timed idle polling. WAV appends happen first. Neither recognition queue waits for space. Speech over two seconds behind the Call recording cursor goes to the journal without triggering a lookup. A newer stale segment retires prior Live work while preserving pinned history. A delayed older segment cannot clear a newer suggestion.

## Archive contract

Version 1 keeps the original transcription flag. Saved and Partial describe the recording. Optional `recognition` describes live text independently. Its first cause distinguishes queueFull, disconnected, modelError, shutdownTimeout and journalDamage. Additional flags preserve later faults. Call and Mic each have highWaterSamples, queuedSamples, droppedFrames, droppedSamples, firstMs, lastEndMs and rejection counts by type. Divide sample counts by 16 for milliseconds. Drops count rejected offers. Pending or in-flight work at shutdown is not counted as rejected. The affected interval can include successfully serviced audio. Capture rejections have separate `captureDrops` entries in Call, Mic order and remain recording damage. A failed journal write or sync stops journal appends while WAV writing continues. Audio and metadata write failures still take priority. Older archives require no migration.

## Offline output

After Stop, only a verified Saved, single-part pair with live queue loss or disconnection qualifies. Skip model failure, unsafe shutdown, damaged journal, recording gaps, rotation and interrupted recovery. There is no automatic replay of old archives. Reopen the selected local Whisper and VAD pair on CPU, verifying managed selections again. Stream both canonical 16 kHz mono PCM files in 40 ms blocks through the final recognizer, including short tails and final flush. No answer provider, suggestions, downloads or keys participate.

The original WAVs, session metadata, live JSONL and Markdown stay unchanged. The separate `transcript-restored.json` includes session ID, offline source, language, track names, sample counts and time-ordered latest revisions. Restored indicates a complete pass with nonempty output. It cannot certify word accuracy or speech detection. A failed attempt can add `transcript-repair-error.json` with a reason if the original directory is still safe and writable. Neither file replaces an existing path. The app checks directory identity and session ID before publication and checks cancellation before committing text. Keep the private folder and trusted local model files unchanged during processing.

The worker has a one-hour deadline, an 8 MiB cumulative turn budget and no output writer. Cancellation stops publication even when a native call has not returned yet. The session checks cancellation every 50 ms while awaiting the worker. A worker still inside native code retains the speech lease across session changes until it exits. Typing and demo remain available. These limits do not bound OS filesystem calls. Closing cancels restoration. A crash can leave only the original partial evidence.

## Verification

- Built with `npm run build` before `npm test`. The first full run timed out at the mocked Keychain success message in the existing Luna suite. Repeated the build and complete suite without changing that test. All suites passed.
- Self-reviewed Chromium completion captures from `tests/completion.mjs` in light and dark at 360 × 460 and 440 × 540. The recording heading remained prominent. The warning wrapped cleanly at 360. Folder access and the bottom action remained visible across saved, transcript partial, repairing, restored, cancelled and damaged audio states. Stop, folder IPC, cancellation and return to setup passed. Native folder opening and unprompted usability remain unverified.
- Locked offline Rust tests passed for archive (6), audio (6), Memora client (12), transcription (5 default and 14 with Whisper), translation (6) and GPT fallback (2). Desktop tests passed with default features (50), whisper-cpu (86) and whisper (86). Locked offline desktop checks passed in all three configurations. Ignored opt-in tests stayed excluded.
- Synthetic tests cover archive-first saturation, mixed packets, wake and drain, timeouts, worker release across typed sessions, late suggestions, journal write failure, ordered offline replay with a stub decoder, invalid WAVs, destination replacement, no-clobber publication and cancellation. These results do not establish native speech accuracy, device performance, native window teardown or packaging.
- Prettier, rustfmt for changed files, archive formatting and Git whitespace checks passed. The full desktop formatting check reports a pre-existing import order in `src-tauri/src/language.rs`, outside this change.

## Independent integration check

An isolated copy delayed the recognition worker by 6.5 seconds before the first dequeue. Both mock inputs replayed the same 11.5-second synthetic English WAV with local Whisper base and Silero. The delay and the probe were confined to the test copy.

In the final run each queue reached 96,000 samples. Each rejected 12 blocks covering 6,000–6,480 ms. The precise rejection window depends on scheduling. Both saved WAVs matched all 184,000 input samples per track. Metadata reported Saved for audio and Partial with queueFull for recognition. Automatic recovery returned Restored. Text and segment end times in transcript-restored.json matched an uninterrupted offline pass on both tracks. Both passes transcribed “cache” as “cash”. Recovery addresses missed input and cannot guarantee correct words.

A debug macOS Whisper app bundled successfully and passed strict ad hoc signature verification. No installation, physical capture, private recording or external request was involved. A local Git merge-tree check against the separate recording directory change in #75 found no conflicts.
