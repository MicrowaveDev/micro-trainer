# Settings copy and contextual help

Baseline e3235e8 on main includes #91 and #93. The 18-state review found a duplicated search status, a clipped Memora action, repeated local setup instructions, a misleading Local only label on interview folders and a partially hidden Terms heading. Keep the existing screen map. The goal is to see the current choice, consequences and next action before reaching for help.

## A · Copy and hierarchy

Astra Medium owns the frontend, related tests, README and docs/ui.md. Preserve current eligibility, stored preferences, consent, keyboard shortcuts, focus return, locked states, recording and network behavior. Do not edit the Terms text, legal conditions or acceptance version. No new settings, backend changes or dependencies.

- Overview, Appearance, Shortcuts and Terms. Keep one useful summary per collapsed row. Keep Appearance simple. Show platform-appropriate shortcut hints. Check initial Terms scroll position, title, acceptance, withdrawal and Close at both sizes.
- Speech and Advanced. Show download size and origin before setup. Avoid repeating the heading or size after installation. Keep temporary trusted file instructions concise and put versions and file purposes in help. Distinguish selected from verified. Keep Open models folder reachable.
- Question input. Keep recording scope, sync warning, blocked states and recovery instructions. Shorten typed mode. Show required WAV names before folder selection. Keep the two older locations copyable in an expandable block and full current paths in help.
- Answer source. Remove Sample instructions that repeat navigation. Preserve JSON example and import diagnostics. Show interview folder and card count without claiming Local only. Explain metadata and reopening in context. Keep missing file guidance and disconnect consequences. Shorten Memora browse and search separately, retaining credential destination, question transfer, optional company tag and possible external embeddings. Keep Load library fully reachable and visible when opening with default size. Direct GPT needs mode-specific data scope, cost and a persistent session key label.
- Suggestions. Show one actionable reason, compact key and card search rows, size and download sources. Keep pressing the Ready shortcut, setup and Done behavior from #91. Show OpenAI recipient, typed and final Call questions, up to 10 pairs, fees, possible retention and mistakes before use without opening help. Move algorithm and normal timing explanations into help. Keep deviations, temporary scope, trust, warnings and errors visible.
- Rename AI assistance to Answer tools. Avoid repeating Ollama setup for translation and styles. Keep offline requirements visible and commands copyable in expanded setup. Keep fallback scope including replay and charges visible, distinguish session-only keys from stored credentials.

## B · Help behavior

Reuse one help component. Add ? selectively to explain non-obvious choices. No nested interactive controls. Use named buttons, accessible descriptions and a hit area of at least 24×24 CSS px. Support hover including moving onto help, focus, pinned click, outside dismissal and Escape without closing Settings. Position above or below within the visible window. Keep controls, required steps, errors, commands and examples out of tooltips. Do not expose keys.

## C · Acceptance and handoff

Inspect the affected flows at 360×460 and 440×540, light and dark. Include user journeys from Ready to missing search/key setup and back, source changes, settings during a session, keyboard and pointer dismissal, retained state, clipping, overflow and accidental activation. Run npm run build then npm test with offline synthetic mock IPC. Capture screenshots and log limitations. No real credentials, personal materials, service requests, devices, installs or release. Worker commits locally. Coordinator owns this plan, docs/plan.md, independent verification, review and publication without merge.

## Plan review · #94

Put the AI-assisted disclosure before key entry or search setup. Retain the Ready disclosure on return visits. Verify key, Retry and search summary focus and the download action in 360×460. Measure the entire Memora Load action at 360×460. Show only one help bubble, outside clipping containers. Close it on group change, Tab away, outside click, scrolling away or dialog open. First Escape dismisses help, second closes Settings. Check Terms first open and reopening after scroll, accepted and unaccepted, Escape, consent and return focus. Update the timing reason that references AI assistance too. Include Record only, Demo/WAV, typed Local, stale interviews, errors and 32px reading size in regression coverage.

## Results

Astra Medium implemented the reviewed changes in 9a494a3. The coordinator compared the built frontend with e3235e8 using the same synthetic Chromium fixtures. Results below are CSS pixels at 360×460 with the default text size. Measurements agreed in light and dark.

| Check | Before | After |
| --- | --- | --- |
| Memora Search, opening the section and choosing search | Load library extended 15 px below the viewport | Entire button visible |
| All three answer tools enabled, technical instructions closed | 432 px tall in 406 px | 379 px tall in 406 px |
| Help button target | 15×15 | 24×24 |
| Move pointer into help or pin by clicking | Bubble dismissed | Bubble stayed visible |
| Terms reopened after scrolling | Title extended 25 px above the dialog | Title visible with and without consent |

The first run exposed a missing Manual entry summary. The fix preserves it for Local mode. The search token help button now keeps its gutter at 360 px. All five Terms paragraphs and the acceptance version match the baseline.

The frontend build, formatting and full offline mock IPC suite passed. Independent checks covered both sizes and themes, setup and recovery with a missing search pack or blocked key, no automatic retry, focus return, Escape dismissal and unchanged consent. The visual comparison covers 18 states at each size. Long paths and instructions can still require scrolling. No native WebView, device capture, real credentials or paid requests were used. No backend changes.
