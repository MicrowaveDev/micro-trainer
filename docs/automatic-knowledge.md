# Automatic knowledge in AI-assisted · #161

[Goal](#goal) · [Flows](#flows) · [Delivery](#delivery) · [Results](#results)

## Goal

Base main c808710. Choose AI-assisted once and use eligible local facts across interviews, topics and supported input changes without a separate confirmation or Pack on/off status on Live. Keep Local offline. Reuse Knowledge Pack v1, the native directory reader, existing request builder and session snapshot. No new index, background provider requests, extra inference, folder watcher or new screen.

## Flows

- In Suggestions, describe what enabling AI-assisted sends before use. OpenAI may get a typed or final Call question and up to ten sources including up to four facts. All valid current, added or edited facts in the configured folder can qualify regardless of tags. Explain cost and possible retention. Keep Live compact and help accurate. Preserve existing non-pack limits and failures.
- When the user chooses the described AI-assisted mode, automatically discover ~/MicroTrainer/knowledge on supported builds. No picker or topic approval for the default. Keep custom choices and temporary file semantics. Never switch silently from a broken custom path to the standard one. Keep a simple persistent opt-out in Settings and deliberate recovery. Switching Local stops sharing immediately. Changing interview, role or mode must not reuse stale session tokens or extend access to previously unsupported providers.
- Migration decision. Old saved grants were scoped. Absent state or missing approval can mean an earlier refusal. Do not silently expand a legacy user's scope on upgrade. Preserve existing valid scope where practical. Show a short explanation in Settings for existing AI users. Use a deliberate choice of the newly described AI-assisted mode to adopt automatic use without a separate confirmation. Preserve explicit opt-outs through restart and mode changes. Do not treat key presence, startup, refresh or tab navigation as a new decision.
- Check folder at relevant setup and Start. Freeze validated contents per session. Enforce existing path, identity, size, ID and file restrictions. A missing, empty, changed-invalid or unreadable folder must never send stale facts. Keep eligible card-only answers working. Distinguish storage failures and invalid input in Settings. No scanning unrelated directories or sending paths, metadata, logs, partial transcripts or audio.

## Delivery

| Block | Owner and changes | Depends on | Completion |
| --- | --- | --- | --- |
| A | Implementer, native policy and folder resolution | Plan review | Isolated homes, legacy states, custom choice, failed writes, disable, restart, directory replacement, invalid and changed facts |
| B | Implementer, existing Settings, Live and help | Reviewed policy, UI can overlap A | Visible disclosure and controls, no per-topic confirmation or Pack labels on Live, accessible keyboard and error recovery |
| C | Implementer, integration tests and docs | A and B | Check request payloads, limits, stale events, opt-outs, topic switches, restored selection and local-only negatives. Update help, terms, README and active instructions. |
| D | Coordinator, integration review and record | C | Review diff, failures, screenshots, verification, branch and PR |

Follow [UI review](ui.md) and [design guide](https://github.com/MicrowaveDev/app-master/blob/7f87d35509860aab5d208f1e0b58077e9b7069c0/playbooks/ui-design-review.md). Build before npm test. Check both themes at 360×460 and 440×540. Run offline contracts, desktop default, whisper-cpu and whisper tests. Synthetic data, temporary homes and mocked providers only. No personal data, live Keychain, API calls, installation or merge.

## Results

Independent review accepted. Separate explicit mode selection (including clicking an already active legacy mode) from key save, replacement, automatic Keychain setup and credential recovery. Distinguish durable opt-out from scope reset. Test failed withdrawal, restart, invalid folder at Start with card-only fallback and clearing actual pack-derived responses at Stop. Keep the existing session review policy. No new dialog.

### Live copy refinement

The owner requested compact Live copy during implementation. Keep routine OpenAI source counts, costs and retention in accessible contextual help, Settings and Terms. Check typed and recording layouts in both themes. Keep actionable errors visible. The first typed preview had retained a redundant disclosure paragraph. Review also identified a stale legacy token after a failed Start and conflicting persistence text on failed opt-out. Verify both recovery paths.

### Verification

A–C delivered in [PR #162](https://github.com/MicrowaveDev/micro-trainer/pull/162) at b5f6ec5. The coordinator reviewed the implementation, tests and rendered examples. Automatic mode follows a deliberate AI-assisted selection. Legacy scope stays limited until then. Explicit off survives mode changes. The native session checks key and search readiness first, falls back to cards for unavailable facts and clears pack-backed turns on completion. Failed Start refreshes the UI status. Failed withdrawal warns about persistence.

Build and all four browser scripts passed with mock IPC. Migration and recovery smoke checks passed in both themes at both sizes. All 12 contract checks passed. Desktop Rust runs passed with 75 default (5 ignored), 125 whisper-cpu and 125 whisper (14 ignored each). No native WebView run, live credentials, paid provider, installation or personal data. CI pending at handoff.
