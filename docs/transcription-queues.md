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
