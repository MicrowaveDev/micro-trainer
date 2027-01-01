# Simplify Suggestions

Base 7e69159, after [automatic knowledge](automatic-knowledge.md). The restored AI-assisted view currently describes possible sharing and disabled facts together. Two paragraphs push controls down. The way to extend access depends on a second click on an active choice.

## Plan

1. Coordinator and independent reviewer, before implementation. Apply the [design guide](https://github.com/MicrowaveDev/app-master/blob/3bebc20cfad3f1e5e8797fd363ccd4df191fb906/playbooks/ui-design-review.md) and [product checklist](ui.md#interface-review-checklist). With help closed, identify the active mode, actual fact scope and how to change it. Repeat after reopening.
2. Implementation session after review. Edit Suggestions, its wiring, relevant browser tests and user docs. Keep Local and AI-assisted, one compact service and cost summary and existing rows. Use the existing accessible help for source counts, mechanics and examples. Keep material transfer, retention and scope clear before a decision. Show errors and recovery inline. Avoid duplicate text, new dialogs, preferences or dependencies.
3. Make the active AI choice idempotent. In Knowledge Pack expose a named action for restored users with no grant or a limited grant. Describe use across all interviews including future edits before broadening. Reuse existing permission paths. Preserve first deliberate Local to AI selection, persistent explicit Off, automatic mode, withdrawal, key lifecycle, failed writes, unavailable folders and card fallback. No silent widening from reopening, credentials or help. Keep Live and native data policy unchanged.
4. Implementer verifies npm run build then npm test using synthetic mocked IPC. Check fresh, restored, limited, off, automatic and failed states, keyboard and pointer help, Escape, scrolling, focus, restart and consent transitions. Capture representative before and after views and expanded action at 360×460 and 440×540, light and dark. Keep images outside Git. No private inputs, provider calls, installation or merge.
5. Coordinator reviews diff, transitions and screenshots, records findings and verification here and checks PR readiness.

## Results

Plan review complete · #163. Before Local → AI show the applicable scope even when the pack row is hidden. Keep explicit Off distinct from unapproved legacy Off. Limit expansion actions to supported flows, preserve scoped withdrawal and prioritize Retry on failed withdrawal. Assert no adopt or enable on click or Enter on active AI, expansion or help. Check Start payload before and after consent, scoped token loss and restart.

### Verification

Implementation b9b3f3a. During review we found that a blocked Local to AI transition could still grant automatic access. The supported-mode check now guards both entry points. The stale interview test verifies that neither path changes permissions. The active mode, help and reopening leave the current grant intact. Knowledge Pack offers explicit expansion from Off or This topic and preserves withdrawal and recovery.

At 360×460 with restored AI-assisted and no grant, the summary dropped from eight lines to two. Automatic also uses two lines. Local shows the wider scope before a switch. The coordinator inspected the diff and representative captures. The implementer checked 20 synthetic views across two sizes and both themes. Build, all four browser scripts, formatting and diff checks passed. Chromium used mocked IPC. Native WebView, credentials and provider calls were outside this run. No installation or merge.
