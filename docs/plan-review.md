# Micro Trainer pre-implementation review

The line numbers refer to the [original plan](https://github.com/MicrowaveDev/microwave-hub/blob/eaaeff7e1d14bd9df09e19ba29c27c7bfcc4f5f0/docs/plans/memora-live.md). Three independent reviews covered audio and archiving, the Memora API and the initial app. This historical review records the proposals. The [updated plan](plan.md) records decisions and verification order.

**Conclusion.** The plan was ready for a short end-to-end experiment. Parallel implementation needed shared rules for search, session boundaries and recording integrity. The main risks were losing the conversation or sending text off the device while the interface indicated normal operation.

## Contents

- [What to retain](#what-to-retain)
- [Blocking decisions](#blocking-decisions)
- [Before voice support](#before-voice-support)
- [Quality checks](#quality-checks)
- [Work sequence](#work-sequence)

## What to retain

Choose one tag before Start, keep Call and Mic separate, search only on the other speaker's utterances, offer English answer variants and retain All Q&A. Enable autosave by default. After a successful Stop show only the full clickable Documents path. Warn explicitly about failures and partial recordings. Treat FLAC, silence thresholds and library choices as hypotheses.

## Blocking decisions

### P0.1. Where questions go · lines 58–62

In the original design Memora received the completed question. At e34f9db, search generated a query embedding through the configured provider (memora/src/modules/memories/memory-search.service.ts, 41–56). A localhost endpoint alone does not ensure local processing. Permission to index reviewed material does not automatically cover live speech.

| Mode | Implementation | Limitation |
|---|---|---|
| Connected, original design | Send only final Call text to Memora. Use an explicitly authorized provider configuration or verified server-side local search | The API accepts only query. Projects can take up the three result slots. Reranking those three cannot recover an omitted company card |
| In-memory alternative | Fetch all library Q&A before the meeting and search in the client without sending speech | Changes where retrieval happens. Test paraphrases and decide explicitly before replacing Connected |

Keep Connected as the target and compare it with simple text search on synthetic questions. Experimental scripts on codex/local-materials-search at f0fbc84 used a different corpus and cannot establish interview quality. If processing must stay local while Memora receives questions, evaluate a separate server-side contract without external fallback. Avoid building two production engines up front.

Until external processing is enabled, keep live utterances away from external providers, including retries. Explicitly offer recording only when search is unavailable. Test disconnection after loading and check that logs and telemetry contain no text, tokens or audio.

### P0.2. Authentication and loading · lines 58–59, 85

In memora/src/modules/materials/library.routes.ts (51–93) and library.auth.ts (13, 45–59), library access uses a form login with an exact Origin, a 303 response and an eight-hour Secure/HttpOnly cookie. The search bearer cannot access the library. During review, curl with an in-memory cookie fetched 96 cards across pages of 50 and 46. This verified HTTP loopback on one installation. Rust client compatibility remained open.

- Before UI integration, test the Rust client on HTTP loopback and HTTPS. Prevent credential redirects to another origin. Keep Secure enabled and avoid management tokens. If incompatible, consider a separate read-only library token.
- Exercise 401, 403, 429, session expiry and a lost second page. Avoid login loops and keep recording. Secrets and cookies stay in Rust.

### P0.3. One session owner · lines 18–24, 43–44, 54

Rust owns state. The UI displays events and sends commands. The main path is Idle → Preparing → Recording → Finalizing → Saved, Partial or Failed. Assign each session a new sessionId. Include sessionId and sequence on every event, plus turnId and revision on answers. Ignore stale events on the client.

| Event | Expected behavior |
|---|---|
| Start | Check permissions, directory, disk writes and both sources. Show Recording once both channels start. Release the first if the second fails |
| Stop during Preparing | Cancel startup and free resources. Avoid reporting an empty interview as saved |
| Stop, window close, repeated Stop | Finalize once. Stop capture immediately, drain the archive queue, bound transcription time and cancel search. Block another Start until completion |
| Saved | Both tracks are readable, durations verified, journal and metadata saved. Show only the path |
| Partial / Failed | Show the path and reason if useful files survive. If nothing is recoverable, report the error without a misleading path |

Test double clicks, a stalled model, closing during save and a late answer from the previous meeting. Preserve audio and mark transcript gaps if transcription is incomplete.

### P0.4. Recording in one pass · lines 40–45, 83

Combining FLAC fragments can require space for both the fragments and the output, especially risky near Stop on a full disk. Compare two directly written mono PCM WAV files, an append-only transcript journal and atomic session.json updates. At 16 kHz and 16 bits the two tracks require an estimated 230.4 MB per hour excluding headers. Rotate before the RIFF limit. Compare quality and storage with FLAC before selecting a format.

- Create a unique directory and metadata before the first buffer. Omit company names by default if tags could leak through a synced directory. Warn about possible Documents synchronization before the first meeting.
- Record positions in both files and completed utterances on a shared timeline. On startup recover only unfinished directories without a live owner. Repair WAV headers using whole audio frames and rebuild interview.md from the journal. Repeated recovery must not duplicate utterances.
- Proposed maximum loss on forced process termination is five seconds. Test interruption during Recording, Finalizing and recovery. Fill the disk during recording and immediately before Stop. Storage failure resilience requires separate testing.

## Before voice support

| Priority and lines | Details | Verification |
|---|---|---|
| P1, 49–54 | Bound queues independently. Prioritize archive writes, then Call. Defer Mic transcription and mark gaps if needed. Never lose audio silently | Slow STT by a factor of three and measure memory, queue depth and track integrity |
| P1, 49–52 | Pin devices, use monotonic time and mark gaps. Losing an app must not expand capture to all system audio. Mic can pick up speakers and system audio can include notifications | Headphones and speakers, 44.1/48 kHz, Bluetooth, sleep and an hour-long run. Suggested drift limit 100 ms outside gaps |
| P1, 53–54 | Share turnId between manual and automatic submission. A continuation changes revision. A separate question gets a new ID. Late results cannot replace newer ones | Unfinished phrases, clarifications, consecutive questions, short acknowledgements and manual submission during finalization |
| P1, 20–21 | Pin the answer after scrolling or selecting another variant and show New question. Track selection by ID. Leave arrow keys to the search field | Receive two new questions while reading the second variant. Preserve the query, expanded items and scroll in All Q&A |
| P1, 58–61 | Fetch unfiltered pages and validate total and uniqueness of documentKey + blockKey. Avoid summing overlapping tag totals. Retry once on mismatch. Keep the complete set if a refresh is partial | Change the library between pages. Without a revision from the server a strict snapshot is not guaranteed |
| P1, 58–61 | Exclude project and question-only entries from Live. Mark unanswered library questions. Q&A lacks review and language flags. Label results From library. Apply the company bonus after the relevance threshold | A sole empty hit, exact generic versus weak company match, a truncated snippet and a missing key |

Memora references include src/modules/materials/library.repository.ts (28–65), library.routes.ts (85–93), materials.schema.ts (33–47, 61–84) and materials.service.ts (139–168). Store a hash of the displayed text version alongside card IDs for later comparison.

## Quality checks

Before choosing an engine, create 30 reproducible synthetic utterances without personal data. Store audio boundaries, text, tag, expected query count and acceptable answer IDs or expected abstention. Include eight exact questions, eight paraphrases, four difficult pauses or recognition errors, five unsupported questions and five non-requests. Add conflicting tags to some cases.

1. Run the reference text and then the same audio. Separate question detection, transcription and retrieval errors.
2. On the 20 answerable questions report top-one and top-three accuracy, counting omissions as errors. Separately count incorrect answers to unknown questions, false triggers and duplicates.
3. Measure median and p95 from speech end to rendering the relevant card, including silence. Report the number of successes, device and model. A two-second p95 target leaves 1.1–1.4 seconds after the pause. With 20 examples the percentile is preliminary.
4. Proposed first comparison thresholds were 16/20 correct first answers, 18/20 top-three hits, zero false triggers on five neutral utterances and zero answers on five unknowns. Review these thresholds on independent data before public beta.

## Work sequence

1. **Before A**, the lead prepares fictional cards, synthetic tracks and a results form. In parallel check Rust login and dual-channel Mac recording in an agreed test call.
2. **Run one end-to-end test** through a minimal window. Start → two tracks → Call recognition → fixture search → rendering → Stop → open folder. Repeat offline and with forced termination. Compare load when transcribing both channels.
3. **After measurement**, choose retrieval, archive format, session rules and limits. The lead updates the main plan and A contracts. Split B–F according to the original table and integrate through G.
4. **Defer** a persistent local index, CV import, answer generation, additional providers and FLAC export if WAV is selected. Keep three-OS CI from the start. Verify actual devices before claiming support on each OS.

This review preceded implementation. Search quality, latency, recording resilience and device compatibility were still open questions.
