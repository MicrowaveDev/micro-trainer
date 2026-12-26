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
