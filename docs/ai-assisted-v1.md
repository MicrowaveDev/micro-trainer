# AI-assisted answers in Live · #88

Base main 9c809f3. [The 189-case diagnostic](https://github.com/MicrowaveDev/micro-trainer/pull/87) measured typed answers, including a false abstention. Use its frozen flat V1 constructor and compatibility rules at 18d54f5 as references. Those open PRs need not merge for this branch. No Python runtime dependency.

## A · One decision per eligible question

Implementation session owns Rust, React, tests, README and docs/ui.md. Preserve existing Local behavior, E5 title ranking, source scope, eligibility, stale-library checks, topic and revision binding, startup key cache, opt-in and cancellation. AI-assisted uses one Responses request for eligible typed or final Call text with the original ordered 1–10 Q&A pairs. Use the evaluated instructions and flat strict schema (low reasoning, store false, 1024 output tokens). Adapt position bounds for fewer than ten cards. No second fallback, extra toggle, new provider, retry, extra data or key read. Preserve limits, network errors, latest-only scheduling, Stop and stale result guards. Keep ordinary replay, demo, Mic and partial speech out of the paid path.

Port the allowlisted reader. Validate envelope, exact fields, duplicate keys including raw response, claims, citation types and bounds against actual candidate count. Recognize flat or nested explicit kinds, omitted inactive fields and neutral defaults. A mixed draft with choice becomes a prepared card only after all claims validate and each cites just that choice. Never guess based on text. Separate invalid, refusal, unavailable and true abstention. Resolve citations from the immutable request mapping only. Never accept model-authored source text or keys.

## B · Reader and attribution

One Settings → Suggestions section. Describe both prepared selection and drafting, data transfer, cost and uncertainty. Keep disclosure visible before use with saved preferences. Preserve independent timing and Local. No new confirmation or change to stored preferences. In AI-assisted label Prepared and Generated. Show draft sentences as plain text with accessible per-claim references and inspectable original questions and answers. Keep source inspection scoped to the current result. No library insertion, fabricated card IDs, translation, styling, GPT follow-up, or private content logging. Keep drafts distinct from prepared matches and from archive evidence. Preserve shown timing acknowledgements for actual visible answers and document the persistence policy.

Start on Local. A different unseen prepared answer or draft gets an indicator. Auto-switch once only on final Local No match, respecting explicit choices, pinned history, Settings, All Q&A, reading position and revision changes. Never displace an existing Local answer. Keep keyboard navigation and per-source scroll. No match or failure leaves Local usable.

## C · Verification and integration

Test production request parity with synthetic fixtures, fewer than ten candidates, all outcomes and errors, conflicting later citations, stale and cancelled events, unchanged local paths, archive boundaries, actual source mapping and reader transitions. Build then run full mock IPC suite in light and dark at 360×460 and 440×540. Inspect screenshots, overflow, focus and disclosure. Run locked offline desktop tests default, whisper-cpu and whisper and checks for any changed crates. Use no real keys, external services, devices or private materials. Coordinator owns this plan, docs/plan.md, independent review, integration, packaging and PR. No install or merge. Record limitations and checks before publishing.

## Preflight review

Check duplicate keys before any lossy Value conversion at both JSON layers. Adapt the ten-card instruction and choices to smaller inputs. Test shuffled candidates. Add a dedicated generated visibility path without fake library IDs, draft text or source content in archives. Verify open source focus and reset on revision. Show a dot for an unseen answer even if Local was explicitly selected and finished empty. Test both arrival orders, including selection while pending. Explain drafting on Ready for existing AI-assisted users. Update the dry response and batch evidence to distinguish card, draft, abstain, errors and recovery without leaking text. Keep compatibility with existing measurement fields for prepared results.
