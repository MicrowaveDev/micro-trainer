# Micro Trainer development plan

[Simplify Suggestions · #163](suggestions-review.md) keeps the active AI-assisted choice unchanged on repeat selection. [Knowledge Pack](ui.md#suggestions) now offers a separate action to extend access. Build and all four browser scripts passed with synthetic IPC. Chromium checks covered supported and blocked mode changes, Start payloads, scoped grants, opt-out, failed writes, restart and keyboard and pointer help. Visual self-check at 360 × 460 and 440 × 540 in both themes confirmed the active mode, scope and expanded action fit together. Native WebView and coordinator review remain open.

[Interview JSON · #157](../contracts/README.md#interview-v1) adds local discovery,
selection and refresh in the existing folder flow. Older grants retain their
original scope. Verified with synthetic native tests and mocked browser IPC.
Native picker interaction and live capture remain untested.

[Knowledge Packs · #145](knowledge-plan.md) tracks optional background evidence and the A–G acceptance criteria. [Stage E · #151](knowledge-e.md) adds opt-in evidence for AI-assisted drafts and records verification limits. [Stage F · #153](knowledge-pack-authoring.md#attach-and-remove-the-pack-offline) covers offline attachment and removal. [Stage G and folder reconnection · #155](knowledge-g.md) cover optional local review and reuse of a trusted directory.

[Card coverage H · #133](luna-card-coverage-h.md) completed 30 fresh triples separately from the 18-call pilot. H2 reached 19/24 with one regression and three unsupported answers. No rollout.

[Actor attribution F · #129](luna-attribution-f.md) compares paired instructions and separates frozen scores from alternative-source credit. No rollout.

[Stage D · #125](luna-quality-d.md) compares answer quality across six groups using frozen references and saved assessments.

[Stage C · #123](luna-replay-c.md) checks the desktop response reader against 180 archived responses. No runtime change.

[Draft revision J · #137](luna-revision-j.md) kept routing fixed. One useful answer was lost and the net gain depended on a disputed grade. No rollout.

[Reference audit G · #131](luna-reference-g.md) checks alternate evidence and diagnoses incomplete card selections on the frozen F responses.

[Draft fidelity I · #135](luna-fidelity-i.md) repaired three unsupported drafts but lost three ready answers in the paired review. No rollout.

[Stage E · #127](luna-capture-e.md) adds opt-in capture and verification for new experiment scripts.

[Offline audit K · #139](luna-audit-k.md) found two historical H2 readiness disputes and four reference flags. All three variants reached 18/24 under one review.

[Luna workflow and archive inventory](luna-fixture-ab.md) records stages A and B. Use the [testing guide](luna-testing.md) for future changes.

[Context enrichment L · #141](luna-enrichment-l.md) reproduced H2 retrieval and compared verified prefixes. L reached 21/24 versus 18/24 with one regression. No rollout.

[Project links M · #143](luna-project-links-m.md) recovered Q24 but introduced unsupported attribution on Q20. Both arms scored 22/24 in the paired review.

[Luna fixture review · #120](luna-fixture-review.md) covers synthetic effect tests, exact replay and the boundary between offline checks and live evaluation.

[Simplified typed Luna results · #118](simple-luna.md#results--118) records the nested format failure and parser checks. No runtime change.

[Source typing and original cards · #116](typed-return.md#results--116) tests evidence-only sources and local substitution on fresh questions. No runtime change.

[Paired Luna instructions · #114](luna-prompt-pair.md#results--114) compares desktop and revised wording with fixed retrieval and masked assessment. No runtime change.

[Luna evidence use · #112](luna-use.md) separates retrieval availability, grounded answers and abstentions on the frozen questions.

[Automatic L2 holdout · #110](auto-l2.md#results--110) records split accuracy and evidence lost after reranking. Retain the original retrieval baseline.

[Wide retrieval at ten · #108](wide-rank.md#results--108) records paired reranking gains, early-position losses and remaining coverage gaps. No runtime change.

[Offline trials I–K · #106](offline-ik.md#results--106) compares original-card display, split queries and dual report representations. No rollout.

[Joint and split Luna strategies · #104](luna-eh.md#results--104) compares one call, parallel selection and drafting, and sequential or optional replay. No production change.

[Interview retrieval A–D · #100](knowledge-ad.md#results--100) documents offline source coverage, ranking misses and the limits of reserving interview slots. No runtime change.

[Live recording help · #98](ui.md#interview-window) moves the recurring AI explanation into inline help on the recording screen. Settings and Terms retain the scope and charges. Verify hover, focus, pinning and dismissal with synthetic IPC. Native WebView and device permissions remain manual checks.

[Compact Live · #96](live-copy.md#results--96) covers readiness, waiting and recording outcomes.

[Settings copy and contextual help · #94](settings-help.md#results) covers compact controls, accessible help, disclosures and verification.

[Home folders and Suggestions · #92](home-and-suggestions.md) covers the recording default, verified model migration and compact setup. See [results](home-and-suggestions.md#results--92).

[Answer support across retrieval pools · #102](luna-bcd.md#results--102) compares typed answers, report selections and historical offline displacement. No production change.

[Unified Suggestions and grounded drafts · #80](suggestions-rag.md) covers the shared matching and timing controls, the topic menu shortcut and the [private pilot results](suggestions-rag.md#r--observed-results). Runtime generation remains outside this change.

[Local + AI-assisted readiness · #90](assisted-readiness.md) explains setup blockers on the start screen and links to the relevant control. See the [follow-up UX review](assisted-readiness.md#follow-up-ux-review-proposal-only).

[AI-assisted answers in Live · #88](ai-assisted-v1.md#integration-results) brings prepared answers, cited drafts and abstention to the existing AI-assisted mode in one request.

[Final answer retrieval with paraphrases and abstention](retrieval-ad.md) · #66 · [Results and follow-up](retrieval-ad.md#results). E5 ranked 94/99 targets in its raw top three, but accepted 17/33 unsupported near-neighbors. Keep production unchanged.

[Unified topic menu and automatic interview discovery](unified-topics.md) · #59 · Implemented and verified locally. See the [verification results](unified-topics.md#implementation-and-verification).
Micro Trainer is an experimental open-source project. The first release should take a user from selecting a company to saving a complete interview on macOS. Check the architecture and builds on Windows and Linux from day one. This is the main plan for issue #1.

This document incorporates the [initial review](plan-review.md) and defines the requirements. The original Stage 0 targets below are hypotheses to test. The [decision log](#decision-log) records work in progress, measurements and later changes.

[Single-call Luna pilot · #82](luna-single-call.md) stopped after a mixed response. The proposed stricter schema has only offline coverage.

## Contents

- [User journey](#user-journey)
- [Stage 0 — end-to-end experiment](#end-to-end-experiment)
- [Session states](#session-states)
- [Saving interviews](#saving-interviews)
- [Audio and questions](#audio-and-questions)
- [Answers and data](#answers-and-data)
- [Release stages](#release-stages)
- [Work allocation](#work-allocation)
- [Acceptance criteria](#acceptance-criteria)
- [Decision log](#decision-log)
- [Early release preparation](#early-release-preparation)
- [Keychain startup](#keychain-startup--72)

## User journey

1. On first launch, set up the knowledge source, load a local model and check OS permissions. Before Start, explain that the app saves both channels and identify any data that may leave the device. Let users inspect and change the recording folder in Settings. Include a check for participant consent and meeting rules.
2. Before the meeting, choose one company or topic tag, or all materials. Preload the library. Press Start. Call and Mic show activity on each channel. Keep a separate recording indicator visible throughout.
3. In Live, show the interviewer's latest complete utterance, one readable answer and the available Simple, Senior and Example styles (keys 1, 2, 3). For multiple matches, show up to three questions, expand the first and keep its number in the heading. Selecting another question collapses the previous answer. See the [Live plan](live-matches.md). Left and Right move between cards. Up and Down scroll the text. Late results must preserve the version being read.
4. All Q&A lists every pair under the selected tag. Users can search and expand answers. Flag new utterances on Live while the user stays in the library. Cmd/Ctrl+1 and 2 switch tabs. Preserve scroll positions.
5. Press Stop. Show the recording outcome and elapsed session time. Offer explicit actions to open the recording folder, reveal its selectable path or prepare a new session. See the [completion review](ui.md#interview-context-and-completion-review--62). Skip save dialogs, reports, automatic folder opening and rating prompts.

Use a resizable window around 440 × 540 logical pixels, adjustable type size and optional always-on-top. Keep one Start/Stop control on the main screen. Put device, model, folder, network and shortcut choices in Settings.

Live follows the latest question until the reader scrolls manually or changes a selection. Pin the chosen answer and offer **New question** to catch up. Keep history and selections by ID for the meeting. Alt/Option+Up and Down navigate questions. Preserve the All Q&A query, expanded items and scroll position. Navigation shortcuts must leave text input alone.

## End-to-end experiment

Stage 0 measures real latency and recording integrity before building the full UI. The lead prepares an isolated Memora instance, at least 51 fictional tagged cards, reference signals, the 30 annotated utterances in [Acceptance criteria](#acceptance-criteria) and a shared reporting format. Keep personal interviews and production data out of tests. The minimum interface for parallel work includes session and turn IDs, monotonic time, channel, sample rate and sample format.

Run three experiments in parallel. Each contributor owns one directory and returns reproducible commands, results and limitations to the lead.

| Experiment and scope | Input | Output and checks |
|---|---|---|
| 0A, experiments/audio | Two Mac devices and reference signals | Two WAV tracks on a shared timeline. Check speech quality, duration, recovery after interruption and storage cost |
| 0B, experiments/speech | Annotated audio, whisper.cpp and Silero VAD | Turn events and silent intervals. Compare latency and load for Call alone and both channels |
| 0C, experiments/search | Test Memora, cards and reference text | Check Rust login, pagination and Memora retrieval. Compare simple in-memory text search on the same examples. Limit the prototype to benchmarking |

The lead integrates 0A–0C in a minimal window. On a test call with consent, exercise Start → two channels → Call pause → final transcript → Memora request → card rendering → Stop → open folder. Repeat with recorded test audio, offline and after a forced exit. Record model, OS, stage timings, CPU, memory, file sizes, errors and reproduction commands.

**Entry criteria for A.** Require a reproducible run, verified authentication, a readable recovered recording and a quality table. If a check fails, isolate capture, recognition, search or UI, rerun the failing test and update the log. Implement and verify API changes in Memora before connecting the client.

## Session states

Rust owns the state. React sends commands and renders events. Each event includes sessionId, a monotonic sequence and elapsed time. Each turn and answer requires turnId and revision. Ignore old sessions, duplicates and obsolete versions.

| State | Transition and guarantee |
|---|---|
| Idle | Start creates a unique sessionId and enters Preparing. Block repeated Start |
| Preparing | Check permissions, path, free space and model availability. Open the archive and start both channels. Release the first if the second fails. Stop cancels startup without reporting a successful save |
| Recording | Show the indicator only after the files open and both channels start. Network failure leaves recording active. If search is unavailable before Start, offer Record only |
| Finalizing | Stop and window close share one operation. End capture immediately, cancel searches and flush buffers. Repeated Stop is safe. Initially allow 3 seconds for the last turn, then mark the transcript incomplete. Never wait for the network |
| Saved | Both tracks passed verification. Text and metadata are saved. Confirm success and offer folder access |
| Partial | Useful files exist but some data or transcript is missing. Show the warning and reason alongside folder access |
| Failed | No usable recording exists. Show an error and retry instructions without a success message |

Enable Start again after the previous session finishes and releases resources. Closing during Preparing cancels startup. Closing during Finalizing waits for the operation already underway.

## Saving interviews

**Save each interview from Start by default** in `MicroTrainer/records` under the current user’s home directory. If unavailable, offer another location before capture. Warn about possible iCloud or OneDrive sync. Create the directory exclusively with access for the current user, using local time and a unique suffix. Never overwrite an existing folder. Keep the company tag in metadata to avoid exposing the company name in the path.

```text
~/MicroTrainer/records/2026-04-15_14-30-02_a18f/
  call.wav
  mic.wav
  transcript.jsonl
  interview.md
  session.json
```

- Stage 0 starts with two mono PCM WAV files, 16 kHz, 16 bits. Combined storage is about 230.4 MB/hour. Write directly without a second full copy at Stop. Plan rotation before the RIFF limit and record part order in session.json. Defer FLAC export.
- Write session.json before the first buffer. Include format version, ID, time and time zone, tag, status, gaps, file offsets, and displayed card IDs and hashes. Exclude tokens and hidden provider settings.
- Append completed turns to transcript.jsonl with channel, time, turnId and revision. Build interview.md from the latest revisions in spoken order, including unanswered questions. Use Interviewer and You. Exclude suggestion text from spoken turns.
- Flush audio and the journal periodically, then update checkpoints atomically. Start with a 2-second interval. On low disk space, preserve the available portion and report the error. At Stop, finalize headers, verify readability and duration, then write final status last.
- On launch, recover only unfinished directories without a live owner. Validate complete audio frames, repair WAV headers, ignore a truncated last JSONL line and rebuild Markdown without duplicates. Preserve originals on recovery failure. Leave completed archives untouched.
- Recordings and transcripts stay with the user. Never upload an archive automatically to Git, telemetry, Memora or an index. Adding reviewed materials is a separate action.

## Audio and questions

[#76 · Transcription under load](transcription-queues.md) implements separate recording and text outcomes, per-track sample limits, bounded Call priority and automatic local restoration after eligible queue loss. [Synthetic results](transcription-queues.md#measurements) include service during capture, Stop and overload. Physical input, native window close, OS folder opening and performance on slower devices still need verification.

Use Rust and Tauri 2 with React and TypeScript. Audio stays in Rust. The UI receives levels, text and session events. Provide a common capture interface for Core Audio Process Taps on macOS 14.2+, WASAPI Loopback on Windows and PipeWire monitor on Linux. Use CPAL for the microphone. Offer per-application capture only on verified configurations. Clearly identify system-wide audio when isolation is unavailable.

1. Lock in the chosen devices. A disconnect must never broaden capture to the entire system. Keep the other track running, mark gaps on a shared monotonic timeline and compensate for drift. Separate recording and transcription threads. Keep disk, model and network operations off the audio callback. Timestamp samples before resampling.
2. Bound queues by audio duration. Prioritize archiving both channels, then Call recognition and suggestions, then Mic recognition. Under load, defer Mic and record omissions. A recording queue overflow makes the outcome Partial.
3. Test whisper.cpp and Silero VAD for local recognition. Use Mic for transcription and context. Only the interviewer's speech triggers automatic search.
4. Start with final text after a 600–900 ms pause. Measure short and compound questions. Join continuations, recognize requests such as “Walk me through…” and skip interjections. Support manual submission via Cmd/Ctrl+Enter.
5. Manual and automatic submissions share a turnId. A continuation changes revision and cancels the obsolete request. A new question gets a new turnId. Avoid duplicate requests for partial transcripts. Stale answers cannot replace new ones. The user's own speech leaves the suggestion visible.

## Answers and data

Local semantic search is planned as a separate Rust library, [Micro Memora](https://github.com/MicrowaveDev/micro-memora/blob/main/docs/plan.md), a sibling submodule in the hub. After quality evaluation, Micro Trainer will use Cargo to pin a verified revision. The [Live integration plan](live-matches.md) separates match presentation from replacing the search engine.

### MVP path

Connected is the original primary mode. Send the completed Call question to Memora. The client keeps the library in memory for All Q&A, full answers and navigation. Compare local and server search in Stage 0. Avoid parallel searches for every question and silent provider changes.

1. In Rust, check POST /login with form data, an exact Origin, a 303 response and an 8-hour Secure/HttpOnly viewer cookie. Check HTTP loopback and HTTPS separately. Block credentials across origin changes. If incompatible, retain Secure and test a separate library read token. Keep secrets in the OS vault and cookies in Rust memory. Never issue the management token to the client.
2. Before the meeting, load every page of GET /api/library?type=questions_answers without a company filter. Use documentKey and blockKey together. Verify total and uniqueness. Never add up global tag counts across pages. On mismatch, retry the full load once. Keep the complete set if a refresh is partial. Freeze the tag and cards for the meeting. An API without revision cannot guarantee a single server snapshot.
3. Filter All Q&A strictly by the selected tag. Mark question-only cards **Answer not prepared**. Exclude these cards, projects and missing keys from Live. For matching pairs, show the full cached text labeled **From library**. The Q&A type alone guarantees neither language nor fact-checking. Use English data in Stage 0 and define language and status fields before mixed libraries.
4. By default, POST /v1/materials/search accepts a query with a separate search bearer and returns up to three snippets without scores or tags. Send only the question, excluding the recording, Mic answers and history. See [filter and tag rules](connected-resolution.md). Even localhost can call an external embedding service. Until the user permits external processing, use only verified local search. Otherwise offer browsing and Record only. Avoid silent external retries and logging utterances.
5. Test existing results first. For company preference, reject irrelevant hits before applying the tag. A strong general match should outrank a weak topical match. Full Q&A filtering and tag preference belong on the server before truncating to three. The [Live plan](live-matches.md) covers a compatible search extension, company tags, priority translation of the expanded answer and prepared styles. Preserve the original request until server support is verified. Tell users when no card fits and distinguish this from server failure.

### After MVP

Standalone uses SQLite and Markdown/JSON import without a required server. Generation grounded in experience and previous turns is a separate stage. Clearly label adapted text and sources, preserve the answer being read and never index generated results automatically. Defer additional providers, CV import and meeting analysis.

## Release stages

| Version | Outcome |
|---|---|
| 0 | CI on three operating systems, key risks tested on Mac and a measurable end-to-end run |
| 0.1 | UI, tag choice, two tabs, question history, typed requests and Memora connection |
| 0.2 | First Mac voice release with two channels, autosave, recovery, recognition, search and the path after Stop |
| 0.3 | Verified Windows and Linux audio adapters, local library, import and standalone mode |
| 0.4 | Follow-up questions, context, streamed generation with sources and more providers |
| 0.5 | Public beta, installers, signatures on target platforms, documentation, upgrade tests and interview integrity checks |

## Work allocation

The lead coordinates contracts, maintains this plan, integrates changes and owns final verification and handoff. File issues in the relevant repositories before Stage 0. Paths are relative to the project root.

| Stream and write scope | Inputs and dependencies | Output and completion checks |
|---|---|---|
| A. Lead, root, contracts, CI | 0A–0C and joint run | Event, session format and provider contracts, synthetic recordings, builds on three operating systems |
| B. UI, src/ | A, events and fixtures | Both tabs, shortcuts, indicators and path. E2E tests with delays and disk failure |
| C. Audio, crates/audio/ | A, reference signals | Two timestamped streams. Check channels, permissions and device changes on every OS |
| D. Archive, crates/archive/ | A, format and test streams | Recording and recovery. Check forced exit, collisions, write failure and playback |
| E. Speech, crates/transcription/ | A, test utterances | VAD, local model and turn boundaries. Test pauses, echo, interruptions and repeats |
| F. Knowledge, crates/knowledge/ and crates/memora-client/ | A, API contract | Tags, pagination, ranking and authentication errors. Test 51+ cards and an empty result |
| G. Integration, crates/session/ and src-tauri/ | B–F, lead | End-to-end session and acceptance check. One owner for final build and publication |

After A, B–F run in parallel on synthetic data. C can split by operating system with one owner of the common interface. Coordinate Memora API changes separately before switching the client. Each contributor returns results, measurements, decisions and open risks for the log.

## Acceptance criteria

### Quality and latency

The lead versions 30 synthetic examples. Specify channel, turn boundaries, reference text, tag, expected request count and acceptable answer keys or abstention. Include conflicting tags, incomplete phrases, follow-ups, interruptions, neutral acknowledgements and user speech. Run text first, then the same cases in audio. Track boundary, recognition, search and display errors separately.

| Set | Initial target |
|---|---|
| 8 exact questions, 8 paraphrases, 4 challenging pauses or STT errors | Correct top answer on at least 16/20, correct top three on at least 18/20. Count omissions as errors |
| 5 questions without material | 0 unsuitable answers displayed |
| 5 utterances without requests | 0 searches. Check Mic suppression and duplicate manual submissions separately |

Measure median and p95 from the last sound to the first suitable answer rendered, including VAD. Target p95 at or below 2 seconds. Report successful measurements, misses and wrong answers. The small set supports comparisons. Before beta, repeat on a larger independent set and revisit thresholds using those results.

### Required scenarios

- **UI.** Deliver two questions while reading the second variant, follow the marker, return to the previous question and preserve the All Q&A filter and scroll. Test a stale answer after a new meeting starts.
- **Session.** Double Start and Stop, cancel Preparing, fail the second device, close during Finalizing, hang the model and restart within the same second. On success the path opens and both tracks play. Report errors explicitly.
- **Archive.** Fill the disk during capture and just before Stop. Kill the process during recording, finalization and a second recovery. Target at most 5 seconds of loss after a process crash. Preserve active and completed directories.
- **Audio.** Run an hour-long call with reference signals, headphones and speakers, 44.1/48 kHz, a Bluetooth headset switch, sleep and wake. Target at most 100 ms of drift outside gaps. Slow STT by a factor of three and check bounded memory, continuous recording and Call priority.
- **API.** Change data between pages, interrupt page two, test empty and question-only libraries and truncated results. Check 401, 403, 429 and session expiration. Prevent endless retries and secret leaks. Disconnect after load. Recording and All Q&A must keep working. On reconnect, never send queued utterances.
- **Platforms.** Before claiming support for an OS, run a consented test call on physical hardware with agreed test audio. Record model, OS, versions, CPU, RAM, recording size and outcomes. Report CI builds separately.

## Decision log

- User requirements include an open-source cross-platform client, autosave to the home recording folder by default and just the path after a successful Stop.
- The initial review adopted Stage 0, Connected as the primary path, WAV for the first run, separate queues, a single Rust state, recovery and quality measurements. Validate WAV speech quality and storage cost before implementing the archive.
- Memora e34f9db exposed the library through viewer. Stage 0 still needed to check the Rust client, tag ranking and fully local search. Experiment f0fbc84 used a different corpus and could not establish interview performance.
- Pika triggers on the user's pause. Live uses the interviewer's pause. Check code, model and dependency licenses before publishing. The proposed standalone client license is MIT.
- The lead records the version, configuration, commands, measurements, open risks and next decision after each stage.

### Implementation #1

- Base 0815e8a, feature/interview-session. Separate worktrees .workers/a, b, c for zero_a (0A → C), zero_b (0B → E) and zero_c (0C → F). The lead owned contracts, A/B/D/G, integration and checks. Inputs and criteria appear above. No live capture in tests, production data or paid processing.
- Fixed the [comparison format](../contracts/README.md), 52 cards and 30 examples. Replay distinguished a reference tone with reference text from synthesized speech through a model.
- 0A (48c1173), macOS 15.7.7 arm64, `python3 experiments/audio/probe.py --seconds 3600`. Two tones, 230400088 bytes, forced exit and truncated frame repair, wall time 2.72 s, RSS 13.6 MB. Retained PCM16 for the experiment. Live speech quality and device drift remained unmeasured.
- D, `cargo test --manifest-path crates/archive/Cargo.toml`. Two tests passed, including a child with exit(53), truncated WAV and JSONL files, active owner lock, timestamp collisions, Markdown creation failure and repeated recovery. Actual disk exhaustion remained untested.
- 0B/E (62aecae, 5b909f2), [methods and tables](../experiments/speech/README.md). Samantha synthesis gave 30/30 boundaries. Tiny.en delivered 24 exact transcripts and 24/25 requests. Base.en delivered 27 and 25/25. Load effects on latency need a separate check.
- 0C/F (7758f12, ec27bc3), [temporary server and TLS](../experiments/search/README.md). Memora e34f9db, local embedding stub, isolated Postgres 17, HTTPS 303, 52 cards across 2 pages. HTTP without the Secure cookie returned 401. Reference text scored 20/20 for both top one and top three. Tiny.en scored 17/20 (misses 1, 14, 15), base.en 19/20 (16). Both implementations returned 0 false answers in 5 cases. Results apply only to this corpus.
- C (cb91bc6), [device checks](../crates/audio/README.md). Simulated hour-long clocks at 44.1/48 kHz with ±120 ppm skew yielded −21/+20 ms. This tested the converter. Hardware acceptance still requires a consented call.
- D (b84e93f), independent fix from 8a84259 isolated damaged folders and recovered each intact track independently of the other.
- A/B/G. Continue synthetic builds until hardware acceptance. Separate mock IPC visual checks from native window launches. Keep secrets out of persistent storage. HTTP installations can import local JSON. Connections require HTTPS.
- After the owner merged #2, work continued from 0223ca1 on fix/session-reliability. Review found Stop lagging behind disk sync, lost timestamps on overflow and misclassification of normal PipeWire EOF. Capture now sees the shared Stop boundary independently of the writer. Drain the queue before join and fill gaps with silence. Device-free regressions live in crates/audio and src-tauri.

### Interview language (#3)

- From 21982bb, .workers/ru went to zero_b for recognition and .workers/translate to zero_c for the local client. The lead owned session language, UI, freshness checks and presentation. Results in 8bebec6, 9bfab7d and fd6fd8b.
- Before Start, choose Auto, English or Russian. Auto uses Call text to determine the answer language and retains context for short follow-ups. A typed question counts as Call. Mic words never change the language. All Q&A retains English originals. Auto and Russian require multilingual Whisper. On three synthetic utterances, tiny and base identified the right languages and generated 2/2 requests with none from Mic. Base transcribed only one phrase exactly.
- Russian search queries and answer translation use an explicitly selected cloud-disabled local Ollama. Tests used Ollama 0.40.26 and qwen2.5:1.5b with fictional data only. A load balancing question translated, matched b3 and returned a Russian variant with the original intact. The translation of “round robin” was inaccurate. A separate cold request took 8.14 s. This sample cannot establish translation quality.
- An additional end-to-end replay with multilingual Whisper base and local qwen2.5:1.5b reached Saved. The window showed b3 twice, first RU and then EN, with no Mic search. UI acknowledgements came 3683 and 2106 ms after the annotated ends. In a separate qwen3:4b attempt the first translation exceeded the 30-second timeout. Quality and speed vary by model.

### General questions without a card (#4)

- The lead connected mt-gpt-fallback from 4c1bdee to Rust and React. Users opt in for one session with their own in-memory key and a price warning. Only a successful empty search for Call, WAV or typed input qualifies. Exclude automatic demo utterances. The model receives the original question and an instruction in the selected language. Keep GPT output separate from cards and transcripts.
- Fixtures covered waiting for GPT, attribution of “The capital of Peru is Lima,” refusal, key reset and suppression on search error, disabled mode, stale request or a matching card. No paid calls ran. The personal question filter is heuristic. Enabling text transfer requires participant permission.

### Application verification

The owner merged #2 and #5. Final package verification used 93ea6af, with a tree identical to main 9bd73c9. See [launch and settings](../README.md) and [measurement reproduction](../experiments/search/README.md#desktop-measurement-on-macos).

| Run | What it tested | Result |
|---|---|---|
| macOS 15.7.7 arm64, Tauri, base.en, 618c767, parallel builds | Overloaded 179.5 s replay | Partial, incomplete transcription. Only 7 UI acknowledgements. Both WAV files matched their inputs. Wall 197.28 s, CPU user/sys 80.80/7.95 s, RSS 437403648 bytes |
| Repeat 21982bb, base.en, Silero v6.2.0, temporary Memora e34f9db, local test embeddings | Larger bounded STT queues, pinned window and added delivery timestamps. Individual effects were not isolated | Saved, 25 requests, 19/20 correct first answers, t16 missed, 0 false answers in 5, 0 extra requests. 2872000 matching samples per channel. Archive 11494592 bytes. Wall 181.98 s, CPU 64.67/6.79 s, RSS 417103872 bytes |
| Packaged macOS arm64 debug .app, 93ea6af | Multilingual base, Auto, Milena and Samantha, local library, cloud-disabled Ollama qwen2.5:1.5b | Saved, 280000 samples per channel. Card b3 appeared in Russian after 2856 ms and English after 1731 ms. The transcript included Mic with no request. Signing and distribution remained untested |
| Chromium UI with mocked IPC | Pinning, history, filtering, expansion and scroll, stale events, path, disk error and one-session key | Passed. gpt-5.4-mini coverage was limited to request construction and fixture parsing. No real OpenAI calls |

For the 19 correct English replay answers, measure from annotated audio end to the two-frame React acknowledgement. Independent median / p95 values in ms were 1503 / 3673 for recognition, 18 / 48 for search, 62 / 114 for UI and 1580 / 3819 overall. The run missed the p95 ≤ 2 s goal. Recognition contributed most to the tail. Repeat on an independent set and compare inference times and misses under fixed load.

Outstanding checks include hardware acceptance on all operating systems, an independent hour-long device run, reconnection and sleep, forced termination at every stage, real ENOSPC and the loss bound. Also test long sessions, bilingual speech quality, authentication in the user's configuration and mid-call disconnection. Model settings and secrets do not persist across launches. JSON import works in memory. SQLite, Markdown import, experience-based generation, updates, signing and public beta remain future stages. Issue #1 stays open.

### Simpler startup and answer styles · [#10](https://github.com/MicrowaveDev/micro-trainer/issues/10)

- Before a meeting, choose audio and library in Settings. Consent stays in Live. Without a model, Start without transcription enables typed input. With Whisper and Silero paths filled, Start session triggers Rust validation. Selecting a mode alone records nothing.
- In Live, keys 1, 2 and 3 change the wording of one answer. Simple gives a short spoken answer, Senior explains reasons and constraints, and Example offers a clearly hypothetical scenario. Arrows navigate separate matches. The first eight test cards contain prepared styles. [docs/ui.md](ui.md#answer-styles) describes format and shortcuts.
- A plain Memora card immediately shows its original. A separate local Ollama model generates styles on **Generate styles** only after the cloud-disabled check. Bind results to session, turn, revision and card. OpenAI receives only an authorized question after a successful empty search. One call asks for all three texts.
- Synthetic Playwright tests with mock IPC covered both themes at 360 × 460 and 440 × 540, style selection, scrolling, history, late local responses, folder recovery and separate consents. Synthetic Rust checks included loopback Ollama simulation and offline GPT response parsing. Real model quality and latency, physical devices and OS permissions still need verification.

### Compact settings · [#14](https://github.com/MicrowaveDev/micro-trainer/issues/14)

- Five sections open one at a time. Normal entry shows a summary. Links from Live focus the relevant field. Appearance, shortcut help, indicators and Stop remain available while recording.
- Use system dialogs to choose Whisper and Silero files and WAV and archive folders. **Files selected** confirms paths. Recognition startup validates models. **Clear files** restores manual input. Folder selection checks for interrupted sessions immediately. Successful startup saves the folder preference.
- Refresh the microphone list on request. The library summary distinguishes source selection, loading, failure and card count. Translation, styles and GPT have independent controls. Recording and Memora question permissions stay in Live.
- Synthetic checks covered both themes at 360 × 460 and 440 × 540, expansion, focus, cancellation, hints, key reset and archive recovery through mocked IPC. The scroll test waits for the browser event before changing style. Live scrolling remains separate work under #12.
- Rust passed 9 checks. The local Ollama network experiment was skipped. The macOS Whisper app built successfully. Native dialogs on target operating systems, permissions, devices and real models need manual checks. Automatic model setup was outside scope.
- After reviewing layouts, we removed duplicate source menus from Live. The startup screen retained topic and language. Demo and WAV replay appear beside the tabs. Settings explains Sample library. Playwright checked source list height and option counts at both sizes. On macOS WKWebView, the old build reproduced zero-height lists and synthetic data confirmed the fix.
- [#16](https://github.com/MicrowaveDev/micro-trainer/issues/16). Terms of Use replaced the recording consent row in #36. Settings → Audio & recording → Recording folder contains the destination and sync warning. If the folder is unset, Live offers a link to select it. Stop shows the full session path. Tests covered click-to-open through mock IPC and a partial recording error.
- Both themes use graphite tooltips with a thin lavender border. Checks covered hover, click, focus, Escape, window bounds and long path wrapping.
- Settings headings show keyboard focus through background and text colors. Forced colors retain an outline. Tested Tab and Enter in both themes.
- Settings row highlights sit 4 px inside edges and separators. Only the hovered row keeps its fill. Live and All Q&A have larger hover targets without moving labels or underlines. Checked both themes at 360 × 460 and 440 × 540.

### First launch and independent GPT source · [#20](https://github.com/MicrowaveDev/micro-trainer/issues/20)

- The opening screen offers speech setup, a sample question without recording, or preparation for recording without transcription. Launch requests no devices and starts no downloads. Preparation retains topic, language and an explicit recording start. Verified models take users directly to preparation.
- Question input and Answer source are independent. Typed sessions stay in memory, create no archive and start no audio engine. The trial temporarily uses English and sample cards. Stop restores prior settings without permissions. Interview recording retains both channels, demo and WAV replay.
- **Download & set up** downloads two pinned versions from Hugging Face only on request. Check sizes, SHA-256 and engine startup in Auto. Replace the saved pair atomically. Cancellation and errors preserve the working selection. Reset removes only installed files. Advanced accepts user files.
- **Ask GPT directly** requires separate consent and a session key. Send only an eligible Call question or a manually submitted question with an instruction. Skip search, Ollama and history. **Ask GPT if no match** remains available after successful empty searches. Never retry paid requests. Personal question detection is heuristic and answer quality still needs review.
- Synthetic Rust and mock IPC Chromium checks covered both themes at 360 × 460 and 440 × 540, Live at 150% scale, installation, cancellation, failure, retry, reset, typed sessions and separate GPT access. A separate real_speech_setup run downloaded Whisper base and Silero v6.2.0, verified SHA-256 and opened the saved pair. On synthetic contracts/cases.json, synthesize.py, release `speech-replay both auto` and `evaluate.py both` yielded 28 exact matches out of 30, with no missing or extra turns or requests. Physical devices, OS permissions, WebView and actual third-party services still require manual checks.

### #23 · Offline search evaluation

Base 2fd1981. See [client diagnostics](https://github.com/MicrowaveDev/micro-trainer/pull/22) and [architecture review](https://github.com/MicrowaveDev/memora/pull/4). The goal was to find up to three suitable prepared English answers from an English or Russian query and abstain when no answer exists.

- S1 · Research complete. The existing server test simulated embeddings. The next comparison needed a real local multilingual model against Rust local_search.
- S2 · A separate session owned experiments/semantic-search on synthetic data. Compare lexical, semantic and hybrid methods. Separate threshold selection from evaluation. Check paraphrases, Russian, recognition errors, abstentions, keys and answer text. Record top-1/3, false answers, misses and p50/p95. Preliminary targets were ≥90% top-3 and ≤150 ms warm p95. Preserve failures. Leave the app unchanged and keep real interviews, paid APIs and committed weights out of the experiment.
- S3 · The coordinator maintains this plan, reruns offline, reviews failures and publishes results. Production Memora comparability requires paired tests on the same corpus.

#### Independent S3 verification

S2 session `01a2af37-2be2-78c2-84df-55bcad85cc94`, worktree `micro-trainer-semantic`, base 58e074a. See [code, methods and results](../experiments/semantic-search/README.md).

The coordinator selected the following questions before seeing results. Each check examined the top three hybrid candidates and the output after applying the development threshold. Keys refer to blocks in the guide document. Rows marked RU show English translations of questions originally tested in Russian.

| Question | Expected | Rank before threshold | After threshold |
|---|---|---|---|
| RU — Which failures should we retry, and how can we avoid writing the same data twice? | b1 | 3 | Empty |
| RU — How can we prevent a result from depending on which thread finishes first? | b7 | 1 | Empty |
| Why would speeding up reads make updates to a table more expensive? | b2 | Outside top three | Empty |
| How do I keep a bad release from affecting every customer at once? | b4 | 1 | Empty |
| RU — How do I set up Redis Sentinel on three servers? | Abstain | — | Empty |
| How much does a managed message queue cost per million requests? | Abstain | — | Empty |
| What is the capital of Peru? | Abstain | — | Empty |

After viewing the evaluation results, we tried requiring a margin between the first and second hybrid candidates and showing only the first answer. With the same objective and a grid from 0 to 0.199 in 0.001 steps, development data selected a 0.034 margin. On 36 evaluation questions, this yielded 10/24 correct and 2/12 false answers. The system again abstained on all seven additional questions. This exploratory result needs fresh evaluation data before choosing an algorithm.

**Decision.** Keep the prototype separate. The next test must distinguish topic similarity from explicit answer coverage. For example, a card may explain what a queue does without stating its price. Test reranking question–answer pairs on more diverse cards and compare Memora on identical queries.

S2 finished in 71423cf. S3 reran on local weights, with 3 Node tests and 7 memora-client tests passing. Before thresholding, hybrid search found 21/24 in the top three. After thresholding, it found 6/24 with 3/12 false answers. Russian questions scored 6/8 and 0/8 respectively. The repeat hybrid run reached p95 of 5.915 ms. The test met the latency goal and missed the quality goal. Live Memora and actual audio remained untested.

### Live match selection [#27](https://github.com/MicrowaveDev/micro-trainer/issues/27)

- [Stage A](live-matches.md) from 08cf34c included #21. Live expands one of three retrieved answers. The card key pair identifies the selection within the session, turn and revision. Search, translation, GPT and archive format stayed unchanged.
- For a long utterance, leave room for the start of the answer on first display. Switching rows reveals the heading. The first style change on a lower row keeps its heading visible. Returning to a previously read style restores scroll.
- Synthetic Stage A checks included `npm ci`, `npm run build`, `npm test` in Chromium 1254 with mock IPC, and `cargo test --locked --manifest-path src-tauri/Cargo.toml` (15 passed, Ollama experiment skipped). Frames under `.local/matches-*.png` show selection 1 → 3, Senior and a new utterance arriving while reading in both themes, 360 × 460 and 440 × 540, at 17 and 32 px.
- Native WebView verification and independent review were still pending. These tests did not evaluate recognition or retrieval quality. Stages B and C run separately.

### B3 · [#34](https://github.com/MicrowaveDev/micro-trainer/issues/34)

With Memora search, a compatible server receives the selected company tag alongside the question. All topics omits the tag. All Q&A strictly filters cards and shows available styles in the expanded answer. Live uses hasStyles to check for three distinct texts. An incomplete set leaves Simple and disables generation. Example carries a hypothetical label.

Checks included `npm run build`, `npm test` with mocked IPC, Rust tests and [isolated replay against three Memora revisions](connected-resolution.md). Manual native WebView checks and quality evaluation on other corpora remain open.

### [#36](https://github.com/MicrowaveDev/micro-trainer/issues/36) · Terms of Use

For consent, the device stores only the accepted version in termsVersion, separate from theme and other settings. Users can withdraw acceptance in Settings. Without storage, acceptance lasts until the app closes. Before each recording, the user obtains consent from every participant and explicitly presses Start. Accepting the terms grants no question transfer permission, processing access or keys. GPT costs appear at opt-in and in the terms. The source, company and input mode are visible before startup. Tests in tests/ui.mjs cover mode changes, relaunch, outdated terms, withdrawal and unavailable storage.

### [#37](https://github.com/MicrowaveDev/micro-trainer/issues/37) · Offline replay

Base 63ed3d9. The [Unix CLI and contract](interview-eval.md) validate restricted inputs and produce a separate local report for Markdown, prepared queries or accelerated paired WAV files. Live shares detection, language and lexical retrieval functions. Synthetic checks cover roles, translation failures, revisions, styles, alignment without inferred timing, file permissions and macOS isolation. Browser verification used mock IPC. Answer meaning, labels, real boundaries, 1× speed, window display and server search require independent verification. Keep private results out of this document.

### [#39](https://github.com/MicrowaveDev/micro-trainer/issues/39) · Live context during 1× replay

The [comparison plan](contextual-replay.md) and [run instructions](../experiments/context-replay/README.md) describe three debug modes. Leave Follow live enabled and aim to receive a useful answer before speaking. Measure decision arrival separately from acknowledgement after rendering. Two WebView frames and first-line geometry estimate visibility. They cannot establish whether a person had time to read the answer.

Commit 7ed3887 added the probe, local selection from five cards and a synthetic scenario. Commit c39ba27 added both track comparisons, model component fingerprints and a request deadline check before computation. Local checks covered the frontend build, Chromium with mocked IPC, four Python tests, Tauri with and without Whisper, a build without debug assertions and native synthetic replay on macOS. Separate checks verified candidate order and history availability at request time. Changing regular retrieval requires independent data. Microphone and call capture, manual navigation in the native window and quality on other interviews remain outside this experiment.

## Early release preparation

[Early with P](early-live.md) is opt-in. [Acceleration and CPU fallback](early-metal-auto.md) were checked on macOS arm64. Standard remains the default.

A 1× background control exercised both tracks through the standard processing path, the archive and Live acknowledgement with two simulated frames. No audio loss was detected. Search exceeded the p95 target and skipped work under load. Track E5 latency separately for the optional mode and repeat the control after changes. Check stale suggestions, reading in the native window and less powerful machines separately. Private results stay outside Git.

[Research plan for A, B and C](early-experiments.md) under [#41](https://github.com/MicrowaveDev/micro-trainer/issues/41).

### [#51](https://github.com/MicrowaveDev/micro-trainer/issues/51) · Streaming speech comparison

[TinyASR results](early-tinyasr.md#results) support keeping Whisper Base. Changed partials improved lead on one question but missed another. The false card survived all policies. Dual-channel processing showed multi-second bursts of queued work.

### Follow-up findings

The [experiment history](experiment-history.md) records the baselines, incomplete runs, alternative policies and measurement limits. A found a promising clearing rule on fixed publications. B found no demonstrated increase in timely answers. C found no independent pair among the available candidates. Keep the publication policy unchanged pending a replay with fresh decisions and an independent evaluation.

Review also reproduced a Stop race. The archive could omit a card whose display acknowledgement was queued before Stop. The regression test failed with zero cards and now records one card hash without changing Live or holding a late result. Frames arriving after Stop are ignored. The fix was checked in the Tauri test suites, separately from the earlier background run.

### [#43](https://github.com/MicrowaveDev/micro-trainer/issues/43) · Automatic clearing

[Implementation and comparison plan](early-clearing.md) for a new Call segment versus a combined rule.

Selected the [new Call segment rule](early-clearing.md#results-and-selection) after two complete native background replays. Both kept five of seven answers timely, while Combo's extra reduction fell below the decision threshold. Early stays opt-in. The publication rule and Standard are unchanged.

### [#45](https://github.com/MicrowaveDev/micro-trainer/issues/45) · Publication evidence

[Offline comparison protocol](early-publication.md) for early answers and weak matches with Call clearing fixed.

The [publication study results](early-publication.md#results) reproduce both controls and recover all 44 missing searches. Recent top-five support added one timely hit with unchanged wrong-display time. Combining the rules reached seven timely hits, but every variant retained a false display. Keep the product policy unchanged.

The [native comparison](early-native-comparison.md#native-results) confirmed six timely answers with K and seven with UG. Both retained the false display. The [semantic investigation](early-native-comparison.md#semantic-results) found regressions from indexing questions alone. Retain P, Call clearing and the full index. Test request relevance on independent examples.

### [#47](https://github.com/MicrowaveDev/micro-trainer/issues/47) · Local relevance check

[UG and Qwen3-Reranker-0.6B](early-ug-reranker.md) on frozen traces.

[Results](early-ug-reranker.md#results) show that the veto removed the false episode but lost three timely answers even at zero cost. Keep P with Call clearing.

### [#49](https://github.com/MicrowaveDev/micro-trainer/issues/49) · Conservative relevance veto

[Selection and evaluation protocol](early-ug-soft-veto.md) for a local UG veto.

[Results](early-ug-soft-veto.md#results) show a recovery from four to six timely answers with no extra. The veto still lost a valid answer and failed both synthetic targets. Keep P and Call clearing.

### [#53](https://github.com/MicrowaveDev/micro-trainer/issues/53) · Automatic Live suggestions

[Reviewed plan and verification](automatic-live.md) for unified settings and safe final-answer fallback.

Implemented U1–U4. [Verification results and remaining checks](automatic-live.md#results) include native synthetic replay, continuous input under search stalls and an isolated TinyASR delivery test.

### [#55](https://github.com/MicrowaveDev/micro-trainer/issues/55) · Interview setup

[Reviewed plan](interview-setup.md) for the first import, replacement, optional suggestions and managed installation.

Implemented S1–S4. [Results and verification limits](interview-setup.md#results) cover first use, recovery, managed files and synthetic replay.

### [#57](https://github.com/MicrowaveDev/micro-trainer/issues/57) · Interview folder

[Integration plan](interview-folder.md) for private local preparation and automatic reload.

Completed I1–I4. [Verification and limits](interview-folder.md#results) describe source isolation, automatic reload, local lookup and synthetic replay.

### Refresh the selected interview on focus (#64)

Returning to idle Live or All Q&A rereads the active local preparation. No polling, network requests or automatic source changes. Keep valid filters, the search query and expanded questions by title. Manual operations and Start wait for an outstanding read and retain their own validation. Keep active and completed sessions fixed. See [Interview folder](ui.md#interview-folder) for recovery.

Implemented in bb65b85 from 8becac5. Build, formatting and full mocked IPC tests passed. The coordinator repeated the interview suite in light and dark at 360 × 460 and 440 × 540. Tests cover quick returns, invalid edits, retries, delayed reads during Start and source changes, stale consent and session boundaries. In an isolated macOS build during development two synthetic edits appeared on refocusing the window by click with the answer still expanded. Bringing a window forward without keyboard focus did not demonstrate a refresh. The final installed macOS build restored the selection and question list. No live capture or other operating systems tested.

## Optional Luna selection · #68

[Implementation and evaluation plan](luna-selection.md). Implemented in 5eb7f5c. [Text evaluation and remaining checks](luna-selection.md#observed-results).

## Card selection settings · #70

[Setup and verification](luna-settings.md). Implemented in f3eca8e and 53a97c7. Native Keychain prompts remain unverified.

## Keychain startup · #72

[K1 and K2](keychain-startup.md) implemented. The app shares one native Keychain check across interviews. Local defers the first read. After denial, only Retry or a new launch requests access again. E5 setup proceeds independently. See [Settings](luna-settings.md#keychain-access-across-interviews--72) for replacement, removal and restart behavior.

Offline vault and transport tests counted one read across five typed sessions and 100 dispatches after credential resolution. Denial blocked assisted Start and Local dispatched nothing. Tests also cover concurrent checks, stale reads, conflicting writes, failed persistence and a fresh process state. Locked offline desktop Rust tests passed with default features (38), whisper-cpu (73) and whisper (73). Real macOS permissions, signing changes, native WebView behavior and paid requests remain unverified.

The frontend build and Chromium mock IPC suites passed in both themes at 360 × 460 and 440 × 540. Checks covered Local and assisted startup, unreadable preferences, Local Start during a pending check without E5, delayed Retry, replacement, removal and repeated Live sessions through Stop. A visual self-check confirmed that the unavailable message and Retry, Replace key and Remove key fit together at both sizes. Both Whisper variants passed offline cargo check.

## Recording folder · #74

Issue #74 introduced `~/MicroTrainer-recordings`. [The new home layout](home-and-suggestions.md) supersedes this default. Keep the last recording location for recovery until a matching session confirms an archive. The UI tests cover new installs, the old Documents default, a custom folder and deliberately choosing the old location again. Frontend build, Chromium mock IPC suites, desktop Rust tests (default, whisper-cpu and whisper) and the macOS debug build passed. No live capture was performed.
