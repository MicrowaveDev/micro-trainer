# Automatic Live suggestions

[Issue #53](https://github.com/MicrowaveDev/micro-trainer/issues/53) · Base 33aadca on main · [Earlier evidence](early-live.md) · [TinyASR](early-tinyasr.md)

Before Start the user chooses the source and language and can tell when suggestions will appear. Start preserves recording scope, data destination, consent, translation and optional assistance. Stop and saving remain available. No user should have to understand Standard, Early or a policy name. Existing partials helped on one familiar recording. General benefit remains unproven.

## Implementation order and ownership

One Astra Medium session owns U1–U4 sequentially on feature/automatic-live. Commit each coherent step locally. The coordinator owns this plan, docs/plan.md, independent verification, GitHub and handoff. No hub pointer change before owner merge.

1. U1. Map existing final and partial paths, duplicated guards and transitional states. Add tests for a shared decision contract. Separate user timing preference, platform capability, optional assets and effective session state. Preserve internal Early replay compatibility. Native code enforces eligibility and never relaxes privacy or source validation.
2. U2. Replace the Standard/Early choice with automatic timing and an optional after-speech preference inside existing settings. Keep Record only and existing sources. Show when answers will appear, optional pack setup and an actionable reason when unavailable. No automatic downloads. Preserve choices on incompatibility, no resetting GPT, keys or translation. No credential persistence. Keep existing session-only paths ephemeral. Lock session changes during Start and recording. Manual input, trial, demo, connected and unsupported devices retain their existing safe behavior.
3. U3. Automatic partials require supported builds, device or WAV, local imported answers with two usable entries in topic, English or Auto, speech, Silero, trusted E5 setup and compatible services. On optional failure before Start use final search with a clear status. On runtime failure preserve audio, Mic, final transcription and final search. Clear stale suggestions and reject late events. Never mask a required model, permissions or consent failure. Preserve P and Call clearing, automatic Metal/CPU and existing final semantics. Separate speech production from scheduling and publication, remove redundant mode state and unreachable guards. Test Stop during setup and restart.
4. U4. Isolate the preliminary Call source behind a replaceable boundary. Keep Whisper default. Validate continuous input and overload semantics with a synthetic streaming source. Try the pinned TinyASR hybrid only in an isolated offline experimental harness using synthetic WAV, with Whisper finals and Mic unchanged. Never silently skip streaming audio. Permit coalescing search updates. Report coverage and failures separately. No public model picker, new shipped runtime, bundled weights or adoption until native latency, fallback and independent interview evidence justify it.

## Verification and release

Update README and UI docs. Follow docs/ui.md and the hub interface guide. Exercise fresh setup, pack selection and cancellation, source and language round trips, assistance, fallback, Stop, retry and saved outcome. Check keyboard, narrow and normal layouts in light and dark. Keep synthetic screenshots outside Git. Run npm run build then npm test, locked transcription and Tauri tests with and without whisper and desktop whisper-cpu on arm64. Use isolated temporary stores, synthetic inputs and offline local assets only. No live capture, private interview, external inference, paid service, installed app or release changes. Record precise limitations. Coordinator checks diff, actual transitions, test results and three-platform CI. Never merge.

## Independent review amendments

- Share effective routing between final lookup, display acknowledgements and UI. Remove liveId entirely when leaving semantic search. Ignore old frames and retired work. Keep healthy E5 for finals after prefix loss. On E5 failure recover the current eligible final exactly once through local search. Distinguish queue pressure from disconnection. Never resurrect stale, held or cancelled items.
- Avoid joining a prefix worker while the decoder still owns its sender. Retire submissions first and finish in safe shutdown order. Bound failure, Stop and restart tests. Optional loss alone must not mislabel a complete recording as partial. Stop during setup must never fall through into capture.
- Changing timing preserves choices. Source changes and Start retain the existing key and consent cleanup. Test malformed IPC, incompatible options and trial. No fallback may send new data externally.
- Keep U4 isolated after product checks. A synthetic stream validates delivery and overload only. Retain the current public model choice until independent evidence is available.

## Results

Completed U1–U4 on de027ed. The [setup guide](early-live.md) and [answer timing](ui.md#answer-timing) describe the effective behavior. Automatic is the default for new sessions. It can use preliminary Call text only with a compatible configuration and a user-selected pack. After speech forces completed-question lookup. Existing explicit replay requests remain supported. An optional failure cannot enable a connected service.

The implementation review found that repeated input could indefinitely reset the search deadline. The revised clock measures ranker progress independently of the newest query. A controlled stall under continuous submissions now retires semantic search. A delayed worker can finish after Stop and the next session can start. A native library call that never returns could still prevent shutdown. The local fallback does not interrupt foreign calls.

| Check | Evidence |
| --- | --- |
| UI | Production frontend build and Chromium mock IPC suite passed, including card import and cancellation, source and language changes, retained assistance, unsupported devices, recovery, Stop and restart. Reviewed 360 × 460 and 440 × 540 in light and dark. |
| Offline Rust tests | Transcription passed 5 default and 14 Whisper tests. Desktop passed 24 default, 43 Whisper and 43 CPU-only tests. The coordinator repeated the UI suite and 43 Whisper desktop tests independently. |
| Apple silicon, separate native processes | Both Whisper feature sets passed E5 ranking, synthetic WAV replay, downgrade and overload tests. Missing optional pack and injected prefix loss preserved both WAV tracks byte for byte, final transcription and lookup. Missing required model failed and cancellation allowed restart. |
| Experimental stream | In a separate paced 16 s synthetic run, TinyASR 39021c5 received 256,000 Call samples in 400 blocks and one flush. It emitted 23 changed nonempty partials. Whisper final turns matched the standalone CPU control on both tracks. No TinyASR runtime or weights are included. |

The initial downgrade fixture missed a short lexical match when Whisper heard “cash” for “cache”. The test now uses the complete synthetic question as the card. Search thresholds are unchanged. This verifies recovery only. No live interview, native device permissions, on-screen reading, sustained load, or improvement in answer quality was tested. Verify those independently before considering a public provider choice.
