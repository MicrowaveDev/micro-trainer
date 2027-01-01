# E · Optional knowledge for AI-assisted drafts (#151)

Base c3bc54e. [D](knowledge-d.md) improved retrieval but exposed an unsupported version copied from an evidence title. The owner chose implementation with regression checks. Keep pack sharing off by default. Local matching, existing imports and the no-pack path must work independently. This change does not enable a real library for anyone.

## User flow and surface map

- A person preparing an interview wants additional evidence without replacing cards. In the existing Settings flow beside AI-assisted setup, provide an optional Knowledge Pack row with native file selection, name/count, replace, failure recovery and removal. Reuse confirmation/help patterns. No new page, setup wizard or persistent path. Keep file selection separate from authorization.
- Before Start, make clear when evidence can leave the device, with destination, scope and cost. Use an explicit action specific to the current pack and library/topic. Switching sources or removing the pack must never silently widen permission. No repeated prompts for unchanged scope during this launch. Removing or quitting discards the in-memory copy. Explain the frozen snapshot and reconnect behavior.
- Keep Live focused on answers. Reuse the current draft and citation view. Separate background sources from prepared cards. Keep reading, Stop, Local, All Q&A, styles, timing and shortcuts intact.

## Implementation and gates

1. **Native boundary.** Parse one bounded regular JSON file against [v1](../contracts/README.md). Check encoding, closed fields, bounds and unique IDs. Use native-only pack data, no arbitrary IPC paths. Treat text as data. Cancellation and invalid replacement preserve the last valid selection. Bind permission to pack revision, library identity and revision, provider, mode and topic. Recheck at Start, freeze a snapshot and reject stale grants. No new outbound paths, persisted content, diagnostics with private data, automatic refresh or background sync.
2. **Retrieval and draft.** Reuse E5 on supported builds. Keep the primary card title index and use title plus text locally for the secondary pack. Prefer six prepared cards and up to four facts, filling unused slots from cards. Cap ten total in one request. The runtime has no separate reusable bank. Preserve prepared questions. Send only reviewed fact text and positional routing data for evidence, excluding its title, tags, file identity and local IDs. Permit evidence only for cited drafts. Enforce this in Rust even on malformed model selections. Never retry. Unsupported modes and no-pack operation retain current behavior.
3. **Verification.** Use public synthetic cases and independent unseen examples without keys. Cover title-only qualifier exclusion, actor and project boundaries, negative cases, missing/revoked/cross-topic consent, selection races, removal, bad input, sparse sources, mixed citations and evidence-as-card rejection. Run the existing contract tests, build then browser tests, and locked desktop suites default, whisper-cpu and whisper. Review both themes and compact sizes per [UI checklist](ui.md#interface-review-checklist). Distinguish mocked wiring from live quality. Require separate authorization and independent checks before real provider evaluation. No live capture, private pack import, installation or deployment.
4. **Delivery.** Implementation owner updates public guides and synthetic tests. Coordinator owns this plan, independent checks and PR. Defer G, databases, pack management services, automatic source ingestion, multiple packs and new model settings.

## Review amendments

Keep one in-memory grant. Clear it on changes of scope, pack or AI mode. Distinguish loaded from enabled and explain that all facts are eligible regardless of tags. Label this opt-in experimental until independently evaluated. Exclude evidence positions in the choice schema and check them again after all parser normalizations including a draft with nonzero choice. Check the 96 KiB cap and note displacement at ranks 7–10. Unlike D there is no bank sharing secondary slots. Build no secondary index without authorization. Cover long names, invalid replacement, topic change and reachable Stop with open citations at both sizes in both themes.

## Results

Implemented on top of c3bc54e. The scope review retained one launch-only attachment and one explicit permission. See the [usage guide](../README.md#experimental-knowledge-pack). A regular v1 JSON file is limited to 16 MiB and 500 facts. All facts in the selected file are eligible regardless of tags. An unchanged interview refresh preserves permission. Changed cards invalidate it. No provider request is needed to attach a file.

The existing E5 index ranks cards and facts separately. Up to four facts can replace cards at positions 7–10. Unlike D there is no separate bank. The provider receives fact text with positions. Titles stay local. The native decoder rejects prepared selections that point to evidence. Review confirmed the separation after response normalization.

### Independent provider check

The coordinator froze eight fictional cases with eight cards and four facts before sending. A temporary harness used the native E5 ranking and request builder. Each request contained six cards and four facts. Eight calls settled without retries. Median provider latency was 673.5 ms, excluding retrieval and rendering. Estimated total cost was $0.0008433 at [Luna rates](https://developers.openai.com/api/docs/models/gpt-6-luna), within $0.01. No interview material was sent.

| Expected outcome | Observed | Scope |
| --- | --- | --- |
| Cited draft | 3/3 | Reconnect behavior, team attribution, editor behavior versus server permissions |
| Original prepared card | 2/2 | Correct card returned unchanged |
| Abstain | 3/3 | Version present only in a title, wrong project's metric, unmeasured growth |

An independent reviewer checked the replies against the sources. Offline replay caught two line wraps introduced during editing. After restoring the evaluated instruction, all eight final request bodies matched the captures byte for byte and all eight decoded outcomes passed. Every live draft cited the first fact at position seven. Other positions, mixed citations and malformed choices were checked with synthetic replies. All four facts fit, so this check cannot establish ranking quality on larger packs or prevent unsupported claims in other interviews.

### Regression checks

- With the pack absent, nine synthetic questions on 52 cards matched the base build on every non-timing field using real E5 and a simulated provider. A separate offline E5 ranking test passed.
- The example validator and 12 contract tests passed. Locked offline Rust tests passed on default (66 passed, 5 ignored), whisper-cpu and whisper (108 passed and 14 ignored each).
- The frontend build and mocked browser suite passed in both themes at 360×460 and 440×540. Reviewed long filenames, invalid replacement, permission changes and Stop with citations expanded.
- Native file dialog and WebView interaction, live audio, real interviews and installation were outside this check. No private pack was enabled. Keep sharing off by default.
