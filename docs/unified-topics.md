# Find an interview by topic

[Goal](#goal) · [Window map](#window-map) · [Delivery](#delivery) · [Evidence](#evidence)

## Goal

[Issue #59](https://github.com/MicrowaveDev/micro-trainer/issues/59) builds on #57 at d4a4392. Today topics(cards) only sees the active library. A user viewing sample cards cannot find a prepared company. Provide one searchable list across available sources. Automatically discover new preparations after one folder choice. Selection must make the right cards usable in Live and All Q&A without a separate provider switch.

## Window map

- Live and All Q&A share the existing topic menu. Include sample, session-imported JSON, authorized interviews and already loaded Memora topics with clear origins and searchable companies, roles and topics. Distinguish repeated companies by date and preparation. Use stable source-specific keys. All topics and verified card counts describe the active library. Never sum unrelated counts. Keep source status, input, language, timing and Start understandable. No new screen.
- Offer Connect interview folder directly from the menu when supported. Settings manages import, account, folder, refresh, disconnect and optional reopening. Explain local metadata indexing before consent. Never guess a workspace, read unselected Markdown, automatically query a service, or derive company from a filename. Reopening requires consent. Provide a clear upgrade path for old grants.
- Assumption: combine discovery, keep one active library per session. Direct GPT has no topics. Selecting a result activates its source and tag together, clears stale questions and permissions and preserves unrelated settings. No implicit online consent. Preserve access to loaded sources between switches until replaced or revoked. On failure retain the previous consistent state or block Start and explain recovery. No fallback to a different interview. No recording or external publication of private data.

## Delivery

T1–T3 have one implementation owner in feature/unified-topics. Coordinator owns this plan, docs/plan.md, review, local verification and publication. Only synthetic examples in Git.

1. T1. From the existing Unix folder reader build a bounded sidecar-only catalog, with safe file identity checks, independent invalid entries, refresh on launch and menu open, explicit disconnect and selection validation. Keep selected-only body reads and native provenance. Check unsafe paths, oversized data, changed and missing metadata, duplicates and revoke. Preserve Windows JSON.
2. T2. Use T1 in the shared menu and source lifecycle. Scope cached data to its originating account, file and grant. Prevent stale replies, mismatched source and Start races, private tags in preferences or outbound requests, and active-session changes. Revalidate before Start. Keep keyboard navigation, focus and compact labels. Update user documentation.
3. T3. After integration verify synthetic 29-card interview from Sample, search role/company/topic, same-name collisions, new files without restart, launch, failure, disconnect, back to JSON and sample, Memora isolation, Start/Stop and both tabs. Run build then mocked Chromium tests at 360×460 and 440×540 both themes, locked offline Rust suites default, whisper and whisper-cpu and affected crates. Record limitations.
4. T4. Coordinator checks diff, independent review, rendered transitions, offline private reference and macOS build. Publish without merging. No paid calls, live audio, release or change of private settings without consent. Prepare checks in parallel with T1–T3.

## Evidence

Independent plan review identified destructive Open/Leave, revision mutation on Refresh and a shared JSON/Memora slot. Required amendments before sign-off:

- Catalog reads must leave selection, cards and revision untouched. Limit aggregate response and processing. Never send sidecar question keys to the UI. Honor local overrides and reserved-tag rules. Existing grants require renewed consent for indexing.
- Validate folder generation, stem and requested tag before committing selection. Test same stem after replacement, removed tag, cancellation and Start after failure. Refresh during keyboard search must preserve query and highlighted identity or require deliberate reselection.
- Separate native JSON and Memora identities. Test JSON → Memora → interview → JSON. Return to Memora through browse with explicit activation for online search. No network on discovery. Invalidate previous account on replacement. Cover first use through All Q&A without installed models.
