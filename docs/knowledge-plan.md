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

No new service, databases, plug-ins or mass migration. Decide the candidate allocation in D using measured displacement. Defer storage and retention choices to G. The coordinator owns this plan and the combined review.

## A and B results

- **A verified** against desktop base 788a018. The [contract and validation guide](../contracts/README.md#knowledge-pack-v1) includes a fictional pack. All 12 Node checks passed using a separate Ajv installation, including invalid UTF-8, malformed JSON without echoing input, size limits and repeated IDs with different text. After priming the npm cache, isolated offline setup passed. A standalone example passed. Six added private or executable metadata fields were rejected independently. Original 52 cards, 30 replay cases, application code and dependency manifests are unchanged.
- **B verified** in a separate producer. All 26 Python tests passed, including 15 existing checks. A second review identified that requiring permission for a separate service could pressure authors to share a report. Local source approval is independent. The digest changes when metadata alone or an unapproved duplicate changes merged tags. No changes to existing synchronization. Human review still establishes who performed each action.
- **Boundary verified** with a disposable synthetic root. A reviewed fact passed the public checker inside a manually assembled pack. A repeated ID was rejected. Revoking the local source blocked further validation. Producer review alone cannot guarantee public format compliance. No real materials were exported and no model calls were made.

A–B covered validation only. The next iteration tests actual local export.

## C and F preparation · parallel iteration · #147

A and B are available. Freeze v1 at af5e0a7. Both sessions use synthetic inputs for development. The coordinator owns this log and checks the boundary. Neither branch depends on the other.

- **C · producer owner** builds a small offline command using B to recheck selected facts. Project only reviewed id, title, text and optional tags. Keep the pack name private-safe. Verify stable bytes under reordering, private-field exclusion, duplicate rejection and a fresh export after revocation. Explicitly report exclusions. Never leave a stale result presented as current when nothing qualifies. Do not edit source approvals, synchronize or add services.
- **C · coordinator** independently check three local project cases against current source versions. Preserve distinctions between evaluation and input submission, system behavior and personal work. Validate a disposable candidate with A twice, compare bytes and remove one local grant in isolation. Record any outstanding human review. Keep private records, paths, drafts and decisions out of public artifacts. Pilot simulation grants no permission to share.
- **F preparation · guide owner** writes an English, public, self-contained walkthrough from fictional notes to a validated pack and a short optional authoring prompt. Demonstrate attribution, redaction, installation of optional tooling, failure and repair. Pass a clean walkthrough with no producer checkout, account, model or desktop install. Keep app connection and removal instructions for E.
- **Joint gate** run both test suites, validate the producer output with the unchanged public checker and independently repeat the guide. Record limitations. Defer D, live retrieval, UI, providers and release.

Review requirements: use the full B check and project only the reviewed fact. Preserve attribution and metric scope in text, without inherited tags. Build twice with reversed inputs. Use new destinations, report only positions and safe reasons, and verify partial and full revocation. Full revocation must fail without writing a pack. Run A on fresh successful outputs. Use simulated grants only in an isolated pilot. F should reuse the existing setup and example with one repair exercise.

## C and F preparation results

- **C · offline pilot verified.** Four English facts from three project reports passed a local full review check and the unmodified public validator. Source versions and final tags matched the working catalog. A personal evaluation role was separated from submitting individual inputs. A paired result retained its sample and inconclusive comparison. The other cases described system behavior without implying ownership. Grants were simulated in a disposable copy. Human sign-off remains pending. No source material or draft is included here.
- Two independent builds with reversed inputs yielded identical bytes. Only the reviewed fact fields were present. Removing one source left three valid facts. Removing all grants or repeating an eligible ID caused failure without a new file. Existing copies require separate retirement after revocation. The producer currently rechecks the catalog per selected fact. Measure this cost before a bulk export.
- **F · [authoring guide](knowledge-pack-authoring.md) verified.** Using only public contract files and a primed npm cache, the coordinator ran the guide on Node 22, rewrote both fictional facts, reproduced the duplicate-ID error and repaired it. All 12 contract checks passed. This is a technical walkthrough. Desktop connection and removal were deferred to F after E.

C and F preparation made no paid calls. [Stage D results](knowledge-d.md) show improved source coverage and one unsupported title qualifier. [Stage E](knowledge-e.md#results) passed a separate synthetic safety check and implements experimental opt-in sharing. Real interview quality remains open. See [Stage G and folder reconnection](knowledge-g.md) for the next implementation and checks.

### F · Contributor walkthrough after E (#153)

With E merged at c52846a, verify a first-time author can prepare, repair, attach and remove a fictional pack and still use local cards. Keep this documentation-only. Use no key, recording or external provider.

An independent agent followed the public authoring steps, rewrote both entries, reproduced the duplicate-ID failure and repaired it. All 12 contract checks passed. The review found that Sample hides the AI-assisted controls. The [desktop walkthrough](knowledge-pack-authoring.md#attach-and-remove-the-pack-offline) now distinguishes the two JSON files and starts from Sample.

The coordinator checked the built interface with mocked IPC at 360×460 and 440×540 in both themes. With no configured key, the Local JSON route reached Loaded · Off with two facts, removal restored Attach JSON and Local returned to Start typing. The original sample question flow passed in the unchanged E browser suite. The mock simulates file loading. A first-time human contributor using the native picker and repeating the post-removal question remains unverified.
