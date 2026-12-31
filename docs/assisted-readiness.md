# Local + AI-assisted readiness

Base main 2957023. On Live before Start, selecting AI-assisted with a saved key and no configured E5 pack shows only Local. Settings knows the reason. A user needs to know what Start will do and how to restore assisted answers without changing a preference.

## A · Diagnosis (coordinator)

Trace E5 discovery, validation and persistence. Distinguish an installed pack from an experimental directory. No automatic discovery, downloads, preference writes, key access or model execution during diagnosis. Keep user-specific paths out of Git.

## B · Status and navigation (implementation session)

From Ready in Live for supported local libraries, keep the current layout and start action. Explicit Local shows Local. When both paths are enabled show Local + AI-assisted. During prerequisites checks indicate checking. When assistance was requested but blocked, show Local and a concise actionable reason. Prioritize missing E5, missing or unavailable key and combined setup. Do not recommend installing E5 for unrelated eligibility failures. Follow the existing support gates and explain other relevant blockers. Keep Settings → Suggestions consistent while preserving the Local and AI-assisted preference controls and Live result tabs.

A single click opens the relevant existing setup area with keyboard focus and the blocker visible. No automatic download, credential action or mode change. Done returns to the same topic and input. Recompute the status when prerequisites change. Preserve privacy disclosure, Start validation, Local fallback, existing request eligibility and session behavior. No new switch, backend changes or network calls.

## C · Verification (implementation session)

Own frontend, mock tests and related user documentation. Cover ready, explicit Local, pending, missing and invalid pack, key only, both missing, incompatible mode, setup navigation and recovery. Verify no premature enablement, focus and no overflow in light and dark at 360×460 and 440×540. Run npm run build then npm test with mock IPC. Use synthetic data only. Return evidence and commit locally. Coordinator owns this plan, docs/plan.md, final verification and PR. No device recording, paid calls, installation or merge.

## Diagnosis and reviewed decisions · #90

The managed suggestions directory was empty. The experiment used an independent runtime. All three files matched the pinned sizes and SHA-256 digests in src-tauri/src/suggestions.rs. The app restores only its managed installation. Advanced folder selection is in memory until quit, with validation at Start. The update did not change either installer or restoration. Keep this boundary. Do not silently adopt external native libraries. Document the temporary selection and persistent Download & enable paths.

Preserve checkingLuna and lunaEnabled. Explicit Local wins, including late replies. Missing E5 with a pending key can offer E5 setup and allow Local Start. With a restored pack and pending key, keep Start paused. An unknown prerequisite is not missing. Distinguish damaged managed files from absence and avoid promising a manual pack has passed validation. Keep incompatible and stale library states ahead of setup prompts.

For E5 expand setup and focus the summary. Focus the input for a missing key or Retry for an inaccessible key without invoking it. With both missing, explain both and start with the key. Restore focus on Done. Test the narrow Settings summary including timing.

## Follow-up UX review (proposal only)

The shortcut fixes status and focus. At 360×460 the expanded E5 destination can still scroll the Suggestions heading and mode out of view. Working key actions and timing explanations precede the requested setup. The timing hint can suggest that choosing After speech removes the need for E5. AI-assisted uses it to find candidate cards even for typed questions.

- Keep one Suggestions section. Show the mode, the reason and the next action together. For example, “AI-assisted needs E5 to find relevant cards. Local still works.”
- Group OpenAI key and Card search (E5) as adjacent rows. Expand the relevant one. Keep Replace and Remove inside key management. Give Retry priority for access failures.
- In the E5 row show download size, source details and a trusted-folder alternative clearly marked Until quit. Keep the question, up to ten pairs, cost, retention and accuracy disclosure visible before use.
- Put Local timing below both. Explain that AI-assisted waits for the final question. Verify that navigation retains context, keyboard focus and the primary setup action at both sizes. This layout requires separate implementation and review.

## Verification

A separate browser harness used a synthetic saved interview and mock Keychain. On the base build the missing-pack shortcut showed Local and focused the mode with E5 collapsed in both themes at 360×460 and 440×540. On the implementation it showed Local · Set up E5, expanded the summary and returned focus on Done. Restoring a simulated pack then showed Local + AI-assisted. With a locked key, damaged pack or both, the shortcut focused Retry or the pack summary without retrying, starting a session or initiating a download.

The frontend build and offline mock IPC suites passed. No native WebView, external service, microphone, real credential or paid-call testing. No installation or changes to local E5 state.
