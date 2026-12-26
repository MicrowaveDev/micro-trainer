# Context in native interview replay

[Goal](#goal) · [Work and ownership](#work-and-ownership) · [Evaluation](#evaluation) · [Verification](#verification)

## Goal

[Issue #39](https://github.com/MicrowaveDev/micro-trainer/issues/39), base bd5e10d on main. Check whether a local selector can choose a prepared answer in time during 1× WAV playback, and whether recent dialogue helps. Keep normal Live behavior, server search, the archive format and release builds unchanged. No device input, external inference, generated answers, publication of recordings or model training. The starting probe measures displayed cards in debug builds on an isolated fixture.

## Work and ownership

- R1. Coordinator freezes the comparison, inputs and timing criteria before implementation. Own this document, private evaluation notes, integration and publication.
- R2. Replay implementer owns the opt-in debug probe, local runner, synthetic tests and usage docs. Start from R1. Reuse real speech and Live rendering. Keep any external process local and bounded. Fail closed on malformed or outdated decisions. Verify normal operation is unchanged.
- R3. Replay implementer runs A, B and C in sequence after R2. Keep case details and evidence in a separate private folder outside Git. Record the input fingerprint, selector settings, decisions and first displayed keys by turn and revision. Hand off results including misses and errors.
- R4. Independent reviewer checks privacy, concurrency, timing and the comparison. The coordinator can check the reference intervals in parallel with R2. Review and verify R2 and R3, publish only the reusable synthetic harness and documentation, and leave the pull request open.

## Evaluation

A uses current local routing and ranking. B sees the incoming turn and five semantic candidates. C receives the same inputs plus up to six earlier available turns with speaker roles. Hold the model, prompt, parameters, candidate identities and order constant. Never use future turns or labels for inference. Return only show with a candidate index, wait or skip. Distinguish an invalid response or timeout from abstention. Preserve all shown events, including brief and incorrect ones. A frontend signal after paint is an estimate of visibility.

For the short feasibility check, require at least three correct displays out of four answerable requests, zero inappropriate displays or disruptive changes, selector time below one second and end-to-display time below 2.5 seconds. Report timing distributions and counts before the candidate starts speaking. Aim for four correct displays, selector under 400 ms and total below 1.5 s. These limits apply to the pilot and cannot establish generalization. If feasible and the pilot passes, extend to the full input before judging transfer on fresh data.

## Verification

Run the offline synthetic checks for the experiment, frontend build and browser tests with simulated IPC, affected Rust crates and Tauri tests. Distinguish these checks from the Whisper-enabled native run and from physical capture. Keep paths, local session identifiers, transcripts, cards and personal results out of source control.

## Review record

- **R1, frozen at 0d97828.** The short comparison is the decision point for any longer run. The same incoming material and ordered candidates must reach both selectors. A also uses its existing decision about when to search, so A versus B cannot isolate a single change.
- **R2, implementation and review.** [The runner](../experiments/context-replay/README.md) uses debug-only pipes. Exercise the normal importer and the selector separately. Send raw queries to the embedding library, which already supplies the query prefix. An independent ranker should reproduce the entire ordered shortlist. Treat revisions, timeouts, invalid replies and deliberate abstention separately.
- **R3, evidence collection.** A selector decision is insufficient evidence of a display. Keep inconclusive runs separate and repeat the complete comparison on the same instrumented build. Require a matching shown event, current revision, visible document, first answer line inside the reader and Follow live. A geometry sample alone does not count. Keep the window in front and avoid manual navigation. This cannot measure attention or comprehension.
- **R4, independent checks.** Compare both channels of every saved archive against the input PCM. Verify the library, candidate order, available history and fixed model settings. Anchor the display clock to playback start. Use separate acoustic estimates for the end of the question and onset of the response, and flag borderline cases. Keep case-specific conclusions and all supporting traces outside source control.

## Delivery

R1–R4 completed on the comparison branch from bd5e10d. The measured implementation is 7ed3887. Follow-up c39ba27 verifies saved PCM, records model files and bounds stale work and shutdown. Offline checks on macOS covered Python, both Tauri test variants, compilation without debug assertions, the frontend build, mocked IPC, and a synthetic native WebView run with Whisper. The independent review covered candidate order, context availability, saved audio and visible displays. The private evaluation record holds the scope decision and per-run evidence. Adoption in normal Live, hardware capture, manual navigation and transfer to new interviews remain separate product questions.
