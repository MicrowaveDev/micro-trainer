# Live · Choosing a prepared answer

Plan [#25](https://github.com/MicrowaveDev/micro-trainer/issues/25) at `2fd1981`. The reader should see the closest answer immediately and reach another in one action. The interface succeeds when readers can identify other matching questions and switch without losing context.

## What to display

This example shows two matches with the first expanded. Labels illustrate the structure. The existing theme determines exact dimensions.

```text
How do you track slow requests?

▾ How do you monitor latency?    1/2
  Simple   Senior   Example
  Track request duration histograms by
  route. Compare tail percentiles with
  a service objective.

▸ How do you monitor latency on Orbit?
```

- Keep the interviewer's question at the top. Below it, show up to three matching questions in the filtered order of `current.cards`. Remove the separate Previous/Next match buttons. With several matches, put a compact 1/3 counter on the right of the active heading so the number of choices remains clear during a long answer. Distinguish identical headings with a short tag, falling back to document and block keys if the tags also match. Omit percentages, extra panels and mode settings. Vector similarity is not a probability, and Memora supplies no score.
- With one match, show the answer immediately without a disclosure arrow or a duplicate heading. With two or three, expand the first. Selecting another heading opens it and closes the previous one. Selecting the open heading again leaves it open. Keep the row order stable.
- Use the existing answer area only in the active row, including the Library / Translated source, Simple / Senior / Example styles and available actions. Keep the hypothetical example, local generation and Original labels. Show style controls under the existing `hasStyles` rule requiring three distinct nonempty texts. Remember the prepared style within the turn. Temporarily show the plain answer when that style is unavailable. Locally generated text and its selection belong to the individual card.
- Keep the distinct existing states for empty results, errors, pending requests and GPT answers. GPT is separate from library cards. Leave All Q&A unchanged.

## Stage A · Using existing results

**Status of [#27](https://github.com/MicrowaveDev/micro-trainer/issues/27).** Implemented from 08cf34c, including #21. See [results and verification limits](plan.md#live-match-selection-27). Review was pending at the time of this plan.

Use one Micro Trainer PR. Start from the latest main and check [#21](https://github.com/MicrowaveDev/micro-trainer/pull/21), which also changes Live and adds direct GPT. Coordinate with open UI PRs without copying their code into this task. This stage does not require [#24](https://github.com/MicrowaveDev/micro-trainer/pull/24).

1. In [main.tsx](../src/main.tsx) reuse `current.cards`, the existing answer area, style handlers and history. Replace numeric selection with a stable `documentKey` and `blockKey` pair scoped to `sessionId`, `turnId` and `revision`. Derive the arrow navigation index from the current order. Avoid duplicating the card array in React state. Reuse spacing, fonts and colors in [style.css](../src/style.css) without introducing a component library.
2. Open the first card when a new revision first appears. On a repeated event for the same revision, preserve the selected keys or open the first available card if the selection disappeared. Late events, translations and local generation must leave the active answer intact. Reset state on session change. Restore selection and reading position in history.
3. Use a single Live scroll container. On explicit selection, wait for the rows to resize, then scroll Live to the heading and start of the answer. A saved `scrollTop` must not override explicit switching. Store style positions with the existing `positionKey`. Restore the previous position on return through history or from All Q&A. Manual selection, scrolling and style changes pin the turn. The existing jump button then leads to a new question. Follow incoming questions automatically until the reader interacts.
4. Use a full-width button for each heading, with `aria-expanded`, `aria-controls` and visible focus. Enter or Space selects the row. Mark the active button `aria-disabled` and keep it focusable. Remove hidden panels from the Tab order. Use ←/→ for adjacent cards without wrapping, ↑/↓ for scrolling, Alt/Option + ↑/↓ for history and 1/2/3 for styles. When navigating from a heading, move focus to the selected heading. Preserve text input and avoid stealing focus on incoming turns.
5. Keep `control("shown")` after paint only for the expanded answer. Send its original index in `current.cards`, `turnId`, `revision` and field according to the existing [archive contract](../src-tauri/src/session.rs). Retain the source field `answer` for local rewrites. Cancel the previous card's pending display event on a rapid switch.
6. In stage A, expanding a card does not repeat search, translation or generation. Stage B2 introduces deferred translation separately. Preserve the [GPT rules](../src-tauri/src/fallback.rs) for library search. Automatic requests require a successful empty search and explicit permission. Search errors remain separate from misses. A manual Ask GPT action alongside cards would require a separate decision on consent, request contents and how to display both sources.

### Stage A acceptance

- In [tests/ui.mjs](../tests/ui.mjs), replace assertions on the old counter and Next match with heading and `aria-expanded` checks. Add `question` to fixtures missing headings, including mock/plain. Update the [controls guide](ui.md) during implementation.
- With mocked IPC, supply 0, 1, 2 and 3 cards, including identical `blockKey` values from different documents. Navigate 1 → 3 → 2 with mouse and keyboard. Verify order, a single visible answer, correct text, index and field in `shown`, no display events for collapsed cards and no repeated search. Check identical headings and selection through reordering. Test Senior → card without styles → return, late generation, a new revision, history and a new session.
- Cover typed and recognized questions, English and translation, GPT, refusal, errors and absence of unsolicited requests. If available, test practice mode separately without recording.
- Capture short and long answers at 360 × 460 and 440 × 540 in light and dark themes with default and maximum text sizes. Headings wrap, focus remains visible, scrolling reaches the other rows, and input and Stop stay accessible. Check tab changes and a stable header. Follow the hub guide `docs/agent-playbook/ui-design-review.md` to compare frames of the same window during 1 → 3 selection and when the next turn arrives during reading.
- Run `npm run build`, then `npm test`. Record results and attach screenshots to the PR. Mock tests do not establish retrieval or recognition quality. Roll back by restoring the previous display.

## Stage B · Finding more useful matches

### B1 · Result order and coverage

**Stage A limitation.** The [client](../crates/memora-client/src/lib.rs) applies another word filter to server results. The interface cannot recover discarded cards. Before applying a threshold, the hybrid [prototype](https://github.com/MicrowaveDev/micro-trainer/pull/24) found 21/24 targets in the top three but offered an answer for all 12 unanswerable questions. After filtering it retained 6/24 with 3/12 false matches. Russian top-three hits fell from 6/8 to 0/8. Equivalence with production Memora remains unverified.

First, replay saved synthetic Memora responses separately, preserving server order without a second lexical threshold. Keep checks on type, key pair, uniqueness, complete nonempty answer and result limit. Compare with the current `resolve` on paraphrases, near misses, different tags and stale keys. Also count lost correct answers and potential GPT calls without sending any requests. Change behavior only if losses fall without more false suggestions.

For local search, first check the same scenario on a newly labeled Russian/English set with independent threshold tuning. Measure top 1, top 3, empty results, false suggestions and p95 separately. Targets are ≥90% top-three hits after selection, warm p95 ≤150 ms and no increase in false answers over current search on the same set. Keep E5 experimental until then. Stage A requires no automatic sync, Memora rewrite, second ranker, model installation or parallel search.

**Reconciling sources.** Live shows 0–3 distinct cards. Each card can have multiple formulations. Keep the order after selection and retrieve full text from the loaded library using the `documentKey` and `blockKey` pair. Distinguish three outcomes.

| Outcome | Action |
|---|---|
| Suitable cards found | Expand the first, keep the others accessible and skip GPT |
| Successful search with no matches | Show that no answer was found or invoke permitted automatic GPT |
| Error, stale keys without usable cards or unavailable library | Show the source problem, skip GPT and keep recording |

Keep any usable subset. A resolution error must remain distinct from a successful empty search. Ignore late responses from the previous turn. Compare automatic GPT call counts with mocks before and after the change.

**Server search.** Follow the [Memora #6 plan](https://github.com/MicrowaveDev/memora/pull/6). Send only `query` until the server supports the new parameters. Once compatibility is confirmed, request `type=questions_answers` and `answeredOnly=true`. Avoid probing support by resending a question. Test results containing projects, unanswered questions and a suitable fourth block. Keep the three-result limit. Roll back by restoring the original request.

### B2 · Reading the first answer while others wait

At the time of this plan, [translation](../src-tauri/src/language.rs) processed every matching card before returning. In a separate PR, keep question translation for the English Memora library while separating card retrieval from answer translation.

- Show headings and the first card's original immediately. Translate the main answer of the expanded card first. Translate other answers and styles on selection without another search. Until translation is available, show the correctly labeled original. Keep other formulations visible if one fails.
- Cache translations in session memory by turn ID, revision, card keys, field and language. Deduplicate in-flight requests. Once readers make a selection or start reading, let them open the completed translation without changing the text under the cursor. Preserve scroll position. Stop ends the wait and discards late results. Translation leaves the library unchanged and never triggers GPT.
- With controlled delays, verify that the first answer is visible while the third is unavailable, 1 → 2 → 1 creates no duplicates, and a failure on the third preserves the first two translations. Verify that a new turn and Stop prevent stale replacements. Check the source label and `shown` for the text actually displayed. Measure time to first original and first translation separately from search latency.

### B3 · Company preference and prepared styles

After Terms of Use acceptance and explicit start with Memora search, include the selected `company:` tag with the question only when the server supports `preferredTags`. A tag change alone sends no request. Omit the preference for All topics, ordinary topics, browse mode and older servers. Keep strict filtering in All Q&A. In Live, the tag only breaks relevance ties.

After updating the Memora schema and CLI, verify Career Workspace export with fictional data. A card contains `body` (Simple) and optional `senior` and `example`. Update library reading and test legacy cards, partial sets, complete sets and field preservation on reimport. Use the existing `hasStyles`. Skip generation for prepared variants. Label hypothetical examples explicitly.

## Stage C · Integrating Micro Memora after quality checks

Development of the local engine takes place in the separate [Micro Memora](https://github.com/MicrowaveDev/micro-memora) repository. Its [library plan](https://github.com/MicrowaveDev/micro-memora/blob/main/docs/plan.md) covers Rust reproduction of the experiment and the stage B quality check. Library development can proceed alongside the accordion. Stage A has no dependency on it.

1. **Library.** Accept documents with stable IDs and text, build a local index and return up to three ranked IDs with similarity scores. Keep company tags, answer styles, GPT and Memora formats outside the library. For a multilingual model, test original Russian and English questions without query translation. The application decides what to show using a separately validated threshold. See the [local verification plan](https://github.com/MicrowaveDev/micro-memora/pull/2). The prototype from #24 remains in Micro Trainer as the experiment reference.
2. **Application.** After meeting the stage B criteria, integrate the verified commit through Cargo with a pinned `rev` and commit `Cargo.lock`. Verify the build from a standalone Micro Trainer clone without the hub or adjacent folders. The submodule is only for coordination in the hub. Users install one application.
3. **Data.** Start with Sample and Local JSON. When the library or model changes, build an index of nonempty cards once, off the UI and audio capture threads. Map each ID to the `documentKey` and `blockKey` pair. Keep index versions separate. Resolve full answers from the same library and pass them to the existing `current.cards`. Ignore stale results on turn or session changes. The app manages model weights and download consent.
4. **Verification and rollback.** After setup disconnect the network and test Russian and English, no answer, a damaged model, a library change and ending a session during retrieval. Index failures must never trigger GPT or stop recording. Keep the previous local search available for rollback. Memora server search remains a separate choice. Synchronizing the library with the server needs its own plan.
