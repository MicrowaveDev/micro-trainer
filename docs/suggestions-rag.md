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

## U · Navigation and settings verification

Live and All Q&A now share one Settings action before Start. The ordinary interview shortcut is gone. Manage answer sources… in the topic menu opens the library controls and returns to the original view. Direct GPT and Record only retain access through Settings. The active recording header remains unchanged.

Suggestions keeps Local and AI-assisted matching independent of timing. One expandable E5 control serves both. With manual input, timing is hidden. Typed Local can run without E5. With early local suggestions and Luna enabled the UI explains that AI-assisted matching waits for a final question. The experiment adds no runtime generation control.

Review covered disclosure and key entry, keyboard focus, no cards, manual input, unavailable AI-assisted, replay, local speech and the topic menu. Initial mock runs found stale test selectors for menu items and the renamed E5 control. The updated tests exercise navigation, key clearing and one setup instance. Final verification uses the production frontend build and Chromium with mocked IPC in light and dark at 360 × 460 and 440 × 540. This does not verify native WebView focus, physical audio capture or real Keychain access.

## R · Observed results

The private English pilot used 33 previously authorized cards and 24 newly authored questions. Each supported question had disjoint source IDs. This is a feasibility study on the same library as the earlier work. It is not an independent interview. The experiment ran the [offline harness](../experiments/grounded-drafts/README.md) with the app's E5 implementation. Two repeat runs reproduced all 48 ordered lists. None of the 24 questions repeated any of the earlier 165 after case and whitespace normalization. The coordinator used a private serial Responses harness with no application session, audio or Local result on screen.

For selection, the production instructions, short-lived integer IDs and a strict single choice were used with the question index. For drafting, only a valid zero triggered a second request. That request used a fresh top ten from the question-and-answer index. The model was asked for up to four first-person sentences with source IDs per sentence, no outside knowledge, and an empty list if essential facts were missing. The response validator checked structure and ID membership. The coordinator checked the statements against the cited cards and the expected facts fixed before inference. No answer key, tags or other workspace data went to the model.

| Fixed case group | Selection alone | After the optional second step |
| --- | --- | --- |
| 6 single-card | 6 correct | Same 6 cards, no drafts |
| 9 two-card | 8 misses, 1 partial selection | 8 useful drafts, including 7 covering every detail in the rubric. One partial selection remained |
| 9 insufficient | 9 misses | 9 abstentions, no false selections or drafts |

Eight of nine composites reached drafting. All eight cited both intended sources. All 16 generated statements were supported by the referenced Q&A pairs. In one case a pronoun in the answer required the card title to identify the named platforms. One useful answer covered both parts but omitted one explicit validation step. Count it as incomplete under a strict rubric. The remaining failure was a partial single-card selection covering only one of two required procedures. Both source cards were in the first ten. The selected card prevented the generator from running.

| E5 evidence coverage | Question only | Question and answer |
| --- | --- | --- |
| Direct at 10 | 6/6 | 6/6 |
| Both composite sources at 3 | 5/9 | 5/9 |
| Both at 5 | 7/9 | 6/9 |
| Both at 10 | 9/9 | 9/9 |

The smaller cutoffs are exploratory. This pilot supports combining evidence. It does not show a benefit from a second index at ten, or establish that drafting from the first ranking would produce the same answers. Compare reusing the title candidates and explicitly checking for a partial match on fresh examples before adding another index. Keep a generated draft distinct from a prepared answer. Do not replace an answer someone is reading. Test negatives with misleading partial evidence and compare the actual Local and AI-assisted display before rollout.

| Sequential API round trips | Count | Median ms | p95 ms |
| --- | ---: | ---: | ---: |
| Selection | 24 | 919 | 2040 |
| Draft stage including abstentions | 17 | 831 | 1345 |
| Both stages when reached | 17 | 1901 | 3246 |
| Both stages for nonempty drafts | 8 | 2135.5 | 3046 |
| Entire pilot, one or two stages | 24 | 1597 | 3046 |

These are measured HTTP times including connection setup, summed per question, excluding retrieval, recognition and rendering. With so few questions p95 can be the maximum. Separately, local pack verification and loading took 5.72 s. Building the two indexes took 92 and 419 ms respectively. Median local query times were 3.96 and 3.57 ms. The two rankings were measured offline before API use.

All 41 unique calls settled. No retries, malformed outputs, unresolved charges or transport errors. Usage was 48,356 uncached input tokens and 2,845 output tokens. Estimated USD 0.0062581 at [standard Luna rates](https://developers.openai.com/api/docs/models/gpt-6-luna), without invoice verification. Authorization closed. Synthetic checks covered out-of-range IDs, invalid choices, empty citations and keeping untrusted content separate from instructions. They do not measure resistance to adversarial prompts in a live model.

The pilot clears the threshold for a larger independent evaluation only. The shipped selector contract stays unchanged. There is no runtime RAG toggle or new data transmission.
