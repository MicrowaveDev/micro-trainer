# Micro Trainer home and Suggestions

The starting point is 414ee92 on PR #91 (main 2957023 plus readiness). See [the review](assisted-readiness.md#follow-up-ux-review-proposal-only). Use the same change for model ownership and the controls that manage it. Do not merge either PR during implementation.

## A · Storage and upgrades

New layout relative to the OS user home, including Windows and Linux when supported. Use MicroTrainer/records for new default sessions. Keep Whisper and Silero together as one verified atomic pair in MicroTrainer/models/speech and put managed search in MicroTrainer/models/e5. Preserve managed active pointers, ownership and integrity checks. Keep preferences, keys, libraries and manual models separate. No literal user paths, startup network, broad scans or dependency on experiment folders.

Preserve saved custom recording folders. Treat the exact old home default as a default on upgrade. Preserve existing Documents migration and interrupted session recovery. Never move or duplicate archives. Explain where old sessions remain and how to inspect older locations. Do not silently use cwd or an unrelated location if home is missing or not writable. Keep custom folder selection working and persist only after successful recording Start.

Reuse verified managed packs from the two legacy app-local roots automatically without downloading. Prefer valid new installs. Copy only expected files to private staging, verify before atomic activation, leave original files for rollback. Never overwrite damaged or unrelated content silently. Avoid remigrating after removal, detachment or intentional forget. Preserve cancellation and installer locks. Reject unsafe links, traversal and unowned cleanup. Do not execute arbitrary native code discovered in the home tree. Surface actionable errors, keep Local usable. Expose a safe Open models folder action restricted to the managed directory. Advanced manual folder choice stays temporary, with no silent adoption.

## B · Suggestions

Flows: Live status → Suggestions → missing requirement → Done → same topic and input. Preserve the existing Local and AI-assisted selection, readiness, Keychain rules and disclosures before use. One section with compact rows for OpenAI key and local card search. Emphasize the missing requirement. Collapse healthy key management and hide Replace and Remove inside it. Open only the relevant setup at a time. Show why the search model is needed even for typed questions. Name the user task first, put E5 and implementation details in advanced help. Show size, download origin and trust details before download, a clearly temporary trusted-folder option, progress, failure, retry and removal. Keep data transfer scope, retention, charges and accuracy visible. Separate Local timing from prerequisites. Retain the timing and replay rules. No added switch, changes to paid requests, matching logic or recording permissions. Aim for context, reason and action together at 360×460 with keyboard focus and no clipped content. Preserve #91 transitions and status accuracy.

## C · Verification and ownership

Astra Medium owns A and B, production code, tests, README, AGENTS.md and docs/ui.md. Coordinator owns this plan, docs/plan.md, final verification and PR. Work in a separate product worktree. No real home migration, downloads, app installation, credentials, private interviews, audio capture, external API calls or merge. Use synthetic temporary storage and offline mocks.

Test fresh, legacy, custom, interrupted, unavailable and conflicting paths, verified pack migration, second launch, failure and retry, invalid files, links, removal without resurrection, preservation of originals and unknown files. Test setup and return with missing, blocked and ready prerequisites in both themes at 360×460 and 440×540. Include screenshots, focus checks and retained choices. Run npm run build then npm test, locked offline desktop tests (default, whisper and whisper-cpu), formatting and affected crate checks. Report gaps separately. Commit locally and return the evidence.

## Preflight review · #92

Handle both old home preference keys. Preserve an explicitly saved Documents path and explicit re-selection of the old home default after transition. Recover only the last recording location until a successful non-text Start, never scan Documents indiscriminately. Check managed ownership, active markers, regular files and directory ancestors before migration and destructive operations. Track completion or intentional removal independently per pack. Allow retry after failed staging. Preserve manual versus managed verification during Start and repair. Keep the #91 focus targets for the key field, Retry and expanded search summary. Experimental folders remain outside automatic migration.

## Results · #92

The new default is `~/MicroTrainer/records`. Each managed installer uses a private staging directory and activates verified files in its own subtree of `~/MicroTrainer/models`. The app retains the old managed files for rollback. Allow additional disk space for the copy. A per-pack completion marker keeps removal from importing the old copy again. A pack used only by an experiment is outside the managed roots. Use Local card search to install it, or select a trusted folder temporarily.

The setup shortcut opens the missing requirement. A working key stays collapsed. The download shows the size and origin, while Advanced holds temporary folder selection and technical details. Local timing is separate. Clearing a temporary speech override restores the managed pair when available.

### Review and independent checks

- The original code saved the new recording root as soon as the worker returned its ID. A synthetic delayed startup failure reproduced loss of the previous recovery location. The fix waits for an archive path on a matching recording or completed session. A manual folder choice can still check for interrupted sessions.
- A separate Chromium harness exercised nine preference combinations with failed and successful starts, reloads and explicit old-folder choices. It also checked the setup shortcut, recovery, damaged files and a blocked key in both themes at both sizes.
- Two independent Rust tests in a temporary copy used tiny synthetic speech and search packs. Both rejected corrupt content, retried successfully, ignored unrelated files, preferred the installed copy, preserved unknown files and stayed removed on reopen.
- The frontend build and offline mock IPC suite passed. Locked desktop tests passed with 57 default and 96 each for whisper and whisper-cpu (2, 10 and 10 ignored). Archive tests passed (6), as did transcription tests (5 default and 14 with Whisper). The macOS debug app with Whisper passed ad hoc signature verification.

Checks were local to macOS with synthetic stores and mocked IPC. No real upgrade, microphone, Keychain, download or paid request was exercised. Windows and Linux execution and native WebView behavior remain unverified locally.

At 360×460 the expanded search setup shows the reason and download action immediately. Reading the entire data disclosure in this state requires scrolling.
