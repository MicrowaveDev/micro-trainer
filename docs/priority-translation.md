# B2 · Prioritizing translation in Live · [#29](https://github.com/MicrowaveDev/micro-trainer/issues/29)

This work started from e2f9206. Readers see the original answer immediately and can open a Russian translation without losing their place. Once they start reading, a translation arriving in the background leaves the text, scroll position and focus unchanged.

## Behavior

- Question translation for an English library still precedes search. Search returns original texts. The `Client.search` contract, consent requirements and GPT rules remain unchanged.
- After painting the expanded field, the UI sends `shown` with the turn ID, revision, document and block keys, index, field and translation flag. The handler validates these in sequence within the current session. If the target language is Russian and a model is selected, it marks the field pending and starts translation on a separate thread. Hidden cards and styles stay out of the queue.
- The session snapshot stores per-field state on each card. Russian is the only supported target for answer translation. Redisplaying the field does not repeat the request, even after an error. **Retry** is available only on failure. Checking the attempt number prevents duplicate retries from a single click. A new revision gets fresh cards. Reordering preserves the association by key pair. The source library stays intact.
- The archive records the key and SHA-256 hash of the displayed version. For local rewrites the UI supplies the displayed text for hashing. Typed sessions have no archive. Stop ends the wait and discards late results. An HTTP request already sent to the local model may continue until it receives a response or times out.

## Verification

From the Micro Trainer root run `npm ci`, `npm run build` and `npm test` with Playwright Chromium or `MT_BROWSER`, then `cargo test --locked --manifest-path src-tauri/Cargo.toml`. Use synthetic data. Review against the [checklist](ui.md#interface-review-checklist) and [shared guide](https://github.com/MicrowaveDev/microwave-hub/blob/main/docs/agent-playbook/ui-design-review.md).

1. Compare `.local/matches-{360,440}-{light,dark}-{17,32}-ru-{first,translated,reading,ready,error,retry,recovered}.png` at 360 × 460 and 440 × 540. On the first card wait for translation without interacting. Check the positions of tabs, labels, styles and the start of the answer.
2. Select 2 → 1 → 2, scroll the second answer, wait for the translation and open it explicitly. Switch between Senior and Simple. An error on the third card must preserve the first two translations. Click Retry, cause another error, press Enter on Retry and open the completed translation. The error area should have the same height at 17 and 32 px, with 13 px status text. Verify access to Stop and the input field.
3. Open All Q&A, wait for a new question and return to Live. No `shown` event should precede the first display. On the next question press Page Down in the reader and with the heading focused. Translation must preserve the original and the scroll position. Check a late result after a change of question and a delayed response during Stop.
4. Rust tests check unchanged search results, deduplication, hashes of displayed versions, reordering, a single-style failure, a stale revision and Stop.

In debug replay the time to results is `resolvedMs − finalMs`, including query preparation. For each question revision, measure the first `shownMs − resolvedMs` separately for the original and translation using `translated`, excluding `rewrite`. This measures time to UI acknowledgement. In the Chromium test the results are synthetic and the intervals to both displays include navigation and screenshot capture. They do not measure model speed.

This verification did not cover real Ollama, Memora, GPT, speech recognition, devices or the native WebView.

## Results

The main stage reached main through #32. Retry support was prepared for review from 1d10609. The team ran `npm ci`, the build, the full Chromium 1254 UI test with mocked IPC, Rust formatting checks and `git diff --check` successfully. Rust passed 19 tests and skipped one requiring a real Ollama instance. Across eight size, theme and font combinations, the first `shown` arrived 53–89 ms after synthetic retrieval for the original and 169–239 ms for the translation. These observations came from a single run without a performance threshold.

In `.local/matches-{360,440}-{light,dark}-{17,32}-{first,third}.png`, neither Library nor an empty source row appeared above short or long answers. The source name remained in the header. At 360 × 460 and 32 px, the last translatable card showed its heading at the top without a fragment of the previous row.
