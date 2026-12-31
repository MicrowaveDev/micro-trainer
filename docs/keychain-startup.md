# One Keychain read per application launch

Base main 83e8638. A saved Keychain source currently triggers a readiness read in the UI and another lookup in luna.rs for every send. One-time permissions can interrupt multiple questions. See [selection](luna-selection.md). The user wants one read shared by every interview until app exit.

## K1 · Native lifecycle

The implementation session owns src-tauri and offline tests. Keep one process-owned Rust credential state. When AI-assisted is preferred (including automatic with a saved Keychain marker), load at startup, independent of pack, library or input readiness. Explicit Local starts with zero reads. First later opt-in can load on demand. A check must not send data. Avoid blocking UI and holding the Hub lock during a Keychain prompt. Coalesce concurrent checks across reinitialization. Make denial sticky until explicit retry or process restart. Local remains available. No prompts on focus, settings reopen, Start, Stop, session change or questions.

Share the credential across sessions, clear references on removal, replacement and exit. Never expose the saved secret in IPC, logs, debug output, errors, preferences or test evidence. Keep API and Local grants intact. Preserve file/runtime behavior and existing protections for stale libraries and unsupported modes. Save and replace use the validated new value after success without readback. Protect against stale completions, conflicting mutations, failed writes and deletion with marker failure. A new process reloads from storage. Document that out-of-process Keychain changes may require restarting.

## K2 · Settings and evidence

Same owner after K1, frontend and tests, README and docs/plan.md. Show checking, unavailable and explicit retry with existing UI conventions. Preserve Local choice and access to Local while pending. No new consent toggle. Verify startup, first opt-in, denial, retry, transitions through replace/remove and return from Live. No credential persistence in the WebView.

Prove one automatic vault read across five sessions and 100 requests through the actual credential resolution path with an offline vault and fake transport. Cover concurrent initialization, denial (zero dispatches), retry, removal and replacement during loading, failed persistence, process restart, and explicit Local. Run npm run build then npm test and locked offline desktop Rust tests default, whisper-cpu and whisper. Separate mocked checks from real OS evidence. No real credentials, paid calls, live audio, changes to Replay, installation, signing identity changes or hub edits.

## K3 · Integration

Coordinator owns this plan, independent review, final checks, branch push and PR. No merge or wait for remote CI. Keep private recordings outside Git. Record verification and remaining limitations below.

## Review decisions · #72

Separate automatic check from explicit Retry in Rust. Reinitialization and Local → AI after denial return the cached failure. Unreadable preference storage defaults to Local with zero reads. Validate availability natively at Start and never attach a secret to a Local session or upgrade it in flight. A missing Keychain value cannot fall through to file or environment. Keep previously dispatched requests distinct from newly authorized work.

Count 100 fake sends after the production credential resolution boundary, one vault.get, zero sends on denial. The existing dry branch skips dispatch and cannot establish this property. Test joint requests and stale UI replies. Update docs/luna-settings.md and docs/ui.md. The guarantee concerns automatic reads. The OS may prompt separately for writes or deletion.

## Verification · #72

Plan f0300f4 and implementation fcac2d6. Independent review found no remaining lifecycle blockers. The app owns the cached key and gives authorized workers weak references. A new process starts with empty state. A blocked Keychain lookup does not hold the session lock. Explicit Local stays usable and a late reply cannot change a running Local session.

The counting vault and fake transport observed one read across five typed sessions and 100 dispatches. Denial blocked assisted Start and Local sent nothing. All eight credential tests passed again in the integration check. Full desktop Rust results were 38 passed with default features and 73 each with whisper-cpu and whisper. The frontend build and Chromium mock IPC suites passed in both themes at 360×460 and 440×540, including switching to Local during Retry. Native permission dialogs and WebView interaction remain untested. No real credentials, API requests or recordings were used.

The Apple silicon debug app built with Whisper and passed strict ad hoc signature verification. It was not installed.
