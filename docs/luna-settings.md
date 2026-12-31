# Card selection settings · #70
Base ae27eca. Coordinator owns this plan, verification and publication. Astra Medium owns implementation, tests, UI docs and README. Independent feedback identified the setup dead end and unrelated instructions under Local. Scope is Settings → Card selection and return to Ready. Preserve the existing Live reader, selector contract and compatible builds. No network verification, authorization to use paid services, audio capture, release or change to installed settings.

## Flow
Local shows only device-based card matching. Choosing it disables Luna across starts and retains any saved key. AI-assisted always opens on supported configurations, even with no key or pack. Separate visible pane, saved preference and effective mode. Show a labeled masked OpenAI API key input, Save key, and a concise disclosure about OpenAI, charges and up to ten question/answer pairs. Once configured, show the key source and replacement and removal actions without redisplaying secrets. Keep existing file selection under Advanced and preserve already configured file and runtime users. Provide an actionable path to setup for missing E5 and back. Keep the actual Ready mode accurate, automatically activate after configuration, no additional consent checkbox.

## Safety and verification
Use native Rust and macOS Keychain for pasted values. No plaintext fallback, local storage of secrets, logs, command line secrets, archived keys or read-back to the UI. Clear temporary field on dismissal. Do not send anything to validate a key. Fail safely on locked storage and invalid input, preserve working configuration on failed replacement. Do not silently enable a fallback key on removal. No key changes while busy. Preserve compatibility outside supported platforms.

Check first setup, switch, replacement, cancellation, failure, removal, persistence, no pack, keyboard, light/dark 360×460 and 440×540, returning to Live. Use synthetic fixtures, no real credentials, original .env, real user Keychain writes or paid calls. Run frontend build, tests, Rust default and both Whisper variants. Document actual evidence and missing checks.

## Verification
Implemented in f3eca8e and 53a97c7. The first review separated browsing the AI pane from runtime readiness. Follow-up review found a startup race and a partial removal failure. Ready waits for pack restoration and, when a pack is selected, for pending Keychain access. Switching to Local releases that wait. When deletion succeeds but saving the source preference fails, the UI reports the partial failure, disables assisted selection and allows cleanup to be retried.

The frontend build and Chromium mock IPC suites passed in light and dark themes at 360×460 and 440×540. Verified the clean Local pane, masked entry without an existing key, cancellation, error and retry, removal, legacy sources, E5 setup, keyboard interaction, restart and return to Live. Rust default passed 38 tests, whisper-cpu and whisper passed 69 each. Both feature builds passed cargo check. A local Apple silicon debug app with Whisper was built and its ad hoc signature verified.

The vault tests use synthetic credentials and a test double. No real Keychain mutation, external API request, physical capture or native WebView interaction was performed. Real macOS prompts and access after re-signing remain unverified. Changed Rust files were formatted. The repository-wide format check still flags existing formatting in language.rs.

## Keychain access across interviews · #72

[Startup and review decisions](keychain-startup.md). A saved Keychain marker defaults to assisted selection unless Local was selected. Unreadable preference storage defaults to Local. On assisted startup or first opt-in, Rust shares one pending read across checks and WebView initialization. The check is independent of cards, input and E5. Only **Retry** or a new process repeats a failed read. Settings and Ready keep Local available. Loading a key never changes an active session.

Start validates the grant and credential availability. Only assisted sessions receive a weak reference to the saved value. Save and Replace use the validated input after successful persistence. Failed writes preserve the previous key. Removal revokes access even when the subsequent preference update fails. A late read cannot restore a replaced or deleted key. Exit releases the cache. Restart after external Keychain changes. macOS can prompt separately for writes or deletion. A dispatched request can still finish after Stop.
