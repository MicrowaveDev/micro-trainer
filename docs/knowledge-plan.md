# Optional Knowledge Packs · A–G

Goal: let anyone supply trustworthy background facts while keeping the app usable with just the fictional library or existing cards. [Study M](luna-project-links-m.md) recovered a project link but introduced a false personal action. Confirming a project cannot establish who acted. Today's desktop ranks question titles within a topic and can return any candidate as a card. Packs are proposed, with no runtime support in A or B.

## Shared decision before parallel work

One optional UTF-8 JSON object with version 1, name and a nonempty evidence array. Each entry has a unique id, searchable title, text with explicit attribution and optional tags. No executable fields, external references, local paths or permissions. The entire pack is draft-only. Keep cards.json unchanged. Only A owns the public specification. Producers can use any authoring workflow. Approval of a source for one destination grants no other access.

## Review decisions

Check duplicate IDs separately, even with different text. Use a standard schema validator. The producer checks a separate digest of reviewed content and final tags after deduplication, including edits only to metadata and tags from an unapproved duplicate. A reviewer verifies attribution and private content in prose. Automation checks recorded decisions, source identity, revisions and explicit exclusions. No exporter until C.

## Schedule and gates

| Stage and owner | Requires | Deliverable and completion check |
| --- | --- | --- |
| A · Trainer contract | Shared decision | Publish a closed v1 schema, fictional example and short rules in contracts. Check valid, unsupported version, blank or missing fields, extra fields, size bounds and duplicate IDs offline. No runtime or dependency changes. |
| B · Independent producer | Shared decision, parallel to A | Keep provenance private. Extend existing review instructions and offline checks for actor, source identity and version, metrics and review of final fields including merged tags. Demonstrate rejection of stale, revoked, unreviewed attribution and local-only inputs with synthetic tests. Leave existing approvals and sync intact. |
| C · Producer pilot | A + B | Review three project cases, including evaluation vs submitting inputs. Emit a minimal pack locally. Validate it with A, verify redaction, deterministic output and omission after revocation. No automatic publication. |
| D · Evaluation | Prepare synthetic cases after A, finish after C | Freeze questions, relevant facts and negative controls. Compare cards alone with cards plus facts offline. Report coverage in top ten, displaced cards, wrong actor, misses and latency separately. Require additional relevant evidence without losing required cards or crossing scopes. Offline retrieval cannot establish generated accuracy. Require independent grading of unseen answers with no new unsupported claims before enabling AI use. Any metered test requires separate consent. |
| E · Trainer integration | D passes | Load one optional scoped pack, preserve interview priority and existing Local behavior. Require explicit permission for external use tied to pack revision, active library identity, library revision and topic. Freeze at Start. At most ten candidates and one request. Enforce draft-only positions natively, verify citations and reject stale grants. Test switch, removal, malformed files, invalid card selection and clean install with synthetic data. |
| F · Contributor guide | Draft after A in parallel with B–D, finalize after E | Someone outside the project can create a pack from a fictional project, validate, connect and remove it using only public instructions. Explain costs, supported platforms and privacy. Verify the original no-pack walkthrough. |
| G · Retrospective | E, parallel to finishing F | Optional local review of missed questions and drafts with source revisions. Test opt-out, deletion and rejection. No automatic promotion, provider calls or reuse of unreviewed output. Changes re-enter B and C. |

Stop at A and B in this iteration. No new service, databases, plug-ins or mass migration. Decide the candidate allocation in D using measured displacement. Defer storage and retention choices to G. The coordinator owns this plan and the combined review.
