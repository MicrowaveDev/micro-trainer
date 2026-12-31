# Suggestions and grounded drafts

Base e4e7fef on main. The separate Back to home PR #79 may land independently. Keep the two changes compatible. [Previous selection results](luna-selection.md) measure typed selection, not drafting. No installation or release.

## U · Settings and navigation

The UI session owns src, tests, README and docs/ui.md only. Follow the shared UI guide and product checklist. Live and All Q&A before Start should have one Settings button. Remove the source shortcut masquerading as a dropdown. Use the existing topic menu for library navigation and add Manage answer sources… there. Preserve visible distinctions for sample data, remote processing, browse, direct, GPT enhancement, record only, stale data and test inputs. Preserve active-session context, empty states and access without a topic picker.

Combine Card selection and Live suggestions under Suggestions. Preserve independent matching and timing preferences and effective status. Keep one E5 setup with a route to remove files. Keep the key and disclosure confined to AI-assisted. Preserve Local, typed, speech disabled, replay, unsupported configurations, missing packs, busy state, focus, cancellation and credential clearing. No new generation switch, consent, API calls or change to matching. Update help, shortcuts and tests. Build then run the full mock suite in both themes and sizes. Inspect screenshots and keyboard paths. No device or credential access.

## R · Private offline and metered feasibility study

The experiment session owns experiments/grounded-drafts and private fixtures only. No product code. Use only the frozen 33-card snapshot from the previous study. No other workspace content as evidence. Build an offline reproducible synthetic smoke test. Keep user data, predictions, key, paths and ledger out of Git. Freeze 24 new English questions and expected facts with supporting card IDs before inference. Include 6 direct matches, 9 requiring combined evidence and 9 insufficient cases including plausible unsupported details. No question should disclose the expected answer. Test actual E5 question top ten with Luna selection and only after explicit no match, a second Luna call using E5 retrieval over questions plus answers. Compare evidence recall against title ranking at the same k offline. No generation after error, timeout, empty context or selection. At most ten cards per request, scoped to this topic. Require evidence IDs per claim and abstention when any essential fact is missing. Reject unsupported IDs and malformed output. Test with adversarial content offline.

Coordinator alone sends paid calls using a private reviewed runner. User authorized at most 60 requests, USD 0.50 total, one approved library only. No retries, redirects or parallel calls. Use gpt-6-luna Responses with store false. Freeze request contracts, pricing, version and input hashes. Use one durable ledger with unique IDs, preflight worst case, reservation before dispatch, actual usage and stop on any uncertain outcome. No credentials in worker context or fixtures. Worker prepares offline retrieval and coverage scoring. Coordinator evaluates answers. Separate paid time from local timing.

Score direct matches, mistaken selections, recall of all required sources, useful grounded drafts, unsupported claims, abstentions, errors, median and p95 latency and cost. Review actual claims against original evidence. No recommendation to ship if any unsupported claim, false draft on negatives, or fewer than 6 of 9 useful grounded composite responses. A passing pilot only warrants a larger independent evaluation. No claims about live speech.

## Integration

Coordinator owns this plan, docs/plan.md, shared decisions, Git integration, verification, aggregate evidence and publication. Record review, coverage, limitations and session details in the local run log. Review combined diff and validate compatibility with #79. No PR merge.

## Preflight review · #80

U closes the modal topic menu before navigating, restores focus, and updates Ready, no-card initialization and E5 lifecycle. Keep E5 available locally without requiring a key. Test keyboard operation and preserve the existing Keychain checks.

R fixes k=10 and records deterministic order and per-stage ID mapping. Only a valid choice of zero unlocks drafting. Count partial card selections as composite failures and any answer on negatives as a false accept. Report the full denominators and stage reach. Inspect each claim against its cited card. Limit to 48 requests (24 per stage), 512 selection and 1024 draft output tokens. Include local retrieval measurements and sequential API time separately. No spend for repeats.
