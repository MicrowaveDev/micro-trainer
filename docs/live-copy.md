# Compact Live

Base main be54590, clean product checkout after #95. The returning user with English, local search and AI enabled sees two paragraphs competing with Start. Shorten recurring copy across Live within the existing layout. Users should recognize what happens next, what gets sent or recorded and how to fix an interruption without reading instructions. See [settings help](settings-help.md) and [interface checks](ui.md#interface-review-checklist).

## L1 · Coordinator and independent reviewer

Review this map against current transitions before implementation. Preserve layouts, consent and underlying behavior. No new pages or modals. Leave Settings and All Q&A content alone. No changes to storage, permissions, model selection, ranking, timing, requests, native code or recording. No new product choice pending.

## L2 · Astra Medium after review

Own frontend, tests and matching README and docs/ui.md edits in feature/compact-live. Audit each state below, change redundant copy only and record deliberate keeps. Use existing English style.

- First use and return. Keep setup, checking, unavailable or failed speech, terms, sample practice and manual recording distinct. Make a blocked Start explain the immediate remedy once. Preserve topic, language, source, permission warnings and Settings and library round trips.
- Ready. Keep heading, actual mode and input shortcuts, one primary action. Remove routine timing prose for local and combined modes. Offer timing on demand via existing Suggestions or accessible contextual help. Keep fallback and setup reasons actionable. When AI applies, keep a concise visible notice naming OpenAI, the question and up to 10 Q&A pairs, charges, possible retention and fallibility. Explain selection versus draft in Settings. No tooltip-only consequences. Local-only must never imply a send.
- Cover typed, browse, call with and without speech, record only, translation, demo, WAV replay, Memora and direct GPT. Keep recording scope, test input identity, costs, consent and external destinations visible where applicable. No false claims about live transcription or audio. A help trigger, if needed, is separate from buttons and works with hover, focus, click, Escape and dismissal on transition.
- Starting, listening, typing and waiting. Prefer one status per event. Keep real progress, errors, timers, meters, Stop and recovery. Remove duplicated prompts. Check no match, skipped, failed or delayed AI and local fallback, answer, alternative matches, draft with sources and new question while reading. Preserve user content, indicators, accessibility, focus and scroll.
- Stopping, failed start, complete, partial and failed save, return home. Keep reason, elapsed time, folder access when available and recovery. Avoid implying unsaved audio is safe. Keep already concise states.

## L3 · Coordinator verification

Use synthetic mock IPC only, offline. No devices, private data, keys, paid requests or installation. Run npm run build then npm test. Add repeatable checks for visible scope, absent clutter, readiness variants, transitions and negative cases. Inspect 360 × 460 and 440 × 540 in light and dark, keyboard, fractional scale and wrapping. Compare ready with baseline. Confirm Start and Stop stay reachable and warnings readable. Return evidence, commits and gaps. Coordinator reviews diff, verifies, updates this plan and docs/plan.md, pushes and opens PR. Owner merges.

## L1 review decisions · #96

- Use the existing Suggestions details for timing. No extra help control on Live. Replace prose-based timing checks with meaningful Settings or Start parameter assertions. Preserve timingNotice and earlyWarning.
- Test checking → ready or missing key/search, disabled Start, shortcut focus, stale data and topic changes. Gate AI disclosure strictly by lunaEnabled. Verify notice geometry with terms still pending at minimum size. Preserve typed GPT versus local scripted Demo scope.
- Do not announce listening or active transcription during preparation, finalization or audio-only recording. Distinguish saved audio with incomplete transcript (restoring, cancel, success or failure) from partial audio and failed recording. Preserve cancellation and access to saved files.
