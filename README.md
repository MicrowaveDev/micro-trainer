# Micro Trainer

Experimental Tauri 2 interview assistant. Try an English sample question without an account, models, audio or recording files. Use only in sessions that allow recording and assistance.

[Plan and evidence](docs/plan.md) · [Early experiment history](docs/experiment-history.md) · [Tracking issue](https://github.com/MicrowaveDev/micro-trainer/issues/1) · [Design review](docs/plan-review.md)

## Run

Install current stable Rust, Node 22 and [Tauri build prerequisites](https://v2.tauri.app/start/prerequisites/). Linux builds need ALSA development headers. The optional speech build also needs CMake and Clang with libclang.

```sh
npm ci
npm run tauri -- dev
# Or enable local speech
npm run tauri -- dev --features whisper
```

On macOS 14.2+ this command builds a local unsigned app with embedded UI and speech support. It installs no models.

```sh
npm run tauri -- build --debug --features whisper --bundles app --no-sign
open "src-tauri/target/debug/bundle/macos/Micro Trainer.app"
```

1. Normal launch waits for you. Accept the current **Terms of Use** once on this device. Review or withdraw acceptance in Settings between sessions. Without local storage, acceptance lasts until the app closes. **Try without recording** opens a sample question. Press Enter to submit or edit it first. Stop returns to setup. For your own questions choose **Settings → Question input → Type questions**. Choose **Listen to the call** to record both tracks. **Set up speech** opens the installer. **Record without transcription** opens preparation with manual entry. Check the folder, topic, language and consent before Start. For a rehearsal, choose **Demo** under **Settings → Question input** or launch the redesigned build with `--demo` (development command `npm run demo`). Select **Start demo** to save synthetic tones and use English reference text. The first scripted question arrives after about 4.7 seconds. Try typing `What is a cache?` and pressing Enter.
2. In **Live**, use 1, 2 and 3 for [Simple, Senior and Example](docs/ui.md#answer-styles), ← and → for other library matches, ↑ and ↓ to scroll, Alt/Option ↑ and ↓ for question history. Reading manually pins the current answer. Use **New question** to catch up. Cmd/Ctrl Enter submits a typed question. In library mode it can also submit the latest skipped Call turn. An empty submission never repeats a completed search.
3. Open **All topics** in Live or **All Q&A** to find a company, role or topic across Sample, imported JSON, connected interviews and loaded Memora cards. On macOS and Linux, choose **Use ~/MicroTrainer/interviews** if offered to scan dated JSON and Markdown metadata locally. Selecting an interview there enables **Reopen on launch**. You can also connect another folder. Search by date, company, role or topic, then reopen the menu to narrow the selected interview to a topic or find new preparations. Choose a result to switch libraries and filter both views. Counts and **All topics** apply to the active library. Search or expand an answer in **All Q&A** while Live follows new questions. Cmd/Ctrl 1 and 2 switch views outside text inputs.
4. **Stop** ends capture. Check the outcome and session time. Choose **Open recording folder** or expand **Folder path** to copy it. **Back to home** returns to setup. **Recording incomplete** warns of possible gaps. **Recording failed** means you should not rely on the audio. Copy the folder path if available and check the reported problem before retrying. **Recording saved** can still show **Transcript incomplete**. With intact audio and a live recognition backlog, leave the app open to [restore locally](docs/transcription-queues.md#offline-output). A successful pass adds `transcript-restored.json` beside the original files. You can open the folder during restoration or cancel and start again. Keep the files if a write fails. After freeing space, restart with the same folder to retry interrupted recovery.

## Settings

Open Settings to review input, answers, speech and appearance. Setup links in Live open the relevant control directly. Switching sections keeps unfinished fields except for the private card selection key. During recording, only Appearance and the keyboard reference remain available alongside the recording controls.

- **Speech recognition → Download & set up** downloads 149 MB from Hugging Face only after a click. [Pinned revisions, exact byte limits and SHA-256](src-tauri/src/models.rs) cover multilingual Whisper base and Silero v6.2.0. Rust loads both models in Auto before switching the active pair in `~/MicroTrainer/models/speech`. A failed or cancelled attempt leaves the previous selection intact. Reopening checks the files offline. Retry if missing or damaged. **Remove downloaded models** clears the installation. **Advanced** accepts trusted GGML files as temporary overrides. Clearing manual selections never deletes external files.
- **Question input** lets you change **Recording folder** with a folder picker. After Stop, choose **Open recording folder** to inspect the files. Choosing a folder checks interrupted sessions there. The recovery location changes permanently only after a successful start. In the microphone menu, use **Refresh microphones** to list devices explicitly or leave **System default** selected.
- **Answer source** selects the source for Live answers and All Q&A. It shows the loaded card count or the load state. In the topic menu, **Manage answer sources…** opens this section. Use Settings directly for Record only or direct GPT. Select **Record only** to work without a library.
- **Answer source → Local JSON → Import cards** opens a file picker. Use **JSON format example** for a template. Check the count, then choose **Done** and review the recording scope before Start. A cancelled or failed **Replace** keeps your current library and topic. The import stays available in the topic menu until replaced or the app closes.
- **Answer source → [Interview folder](docs/ui.md#interview-folder)** on macOS and Linux reads [interview v1 JSON](contracts/README.md#interview-v1) or dated Markdown with adjacent metadata. Rechoose an older connection to allow local JSON scanning. Before Start, returning to the Micro Trainer window in Live or All Q&A refreshes the selected preparation. Reopening on launch is optional. If you connected a folder before metadata indexing was available, choose it again to enable discovery. Search stays local unless you authorize AI-assisted answers. Use a separate recording folder. Disconnect keeps recordings, including any archived tags and card identifiers.
- **Suggestions** brings card matching and answer timing together for local libraries. On supported Macs you can set up E5 before loading cards, even in Local mode without a key. You can start without this optional setup. With recognition, answers normally appear [after speech](docs/ui.md#answer-timing). On Apple silicon with Whisper, **Automatic** can suggest an answer during English speech. Under **Local card search**, choose **Download & enable** for 215.4 MB from Hugging Face and npm, or use **Advanced** for a [trusted local folder](docs/early-live.md#offline-pack). Start checks the files again. Answer tools use completed questions and preserve your timing choice. Review timing and its **?** in Suggestions before Start. Live still reports any fallback during the session.
- **Answer tools** keeps translation, answer styles and GPT fallback separate. Expand **Local Ollama** for the offline command and an example model. Disable cloud access before using either local tool. Enable each option to enter its model or session key. Switching it off clears that field.
- **Appearance** controls theme, text size and **Always on top**. Open **Keyboard shortcuts** below the sections for the reference. Hover or focus **?** for details and full paths. Click to keep the explanation open. Escape dismisses it first, then closes Settings when available.

## Inputs and privacy

- **Settings → Question input** offers scripted tones, WAV replay or opt-in system audio and microphone. Replay expects a folder with `Call.wav` and `Mic.wav`, mono PCM16 at 16 kHz. A blank Whisper path means audio only. See [model hashes, synthetic voices and replay](experiments/speech/README.md). Use a multilingual model without the .en suffix for Auto or Русский, plus Silero VAD. Only Call or manual text can trigger a search.
- **Device input captures all system output**. Close unrelated applications. Choose the microphone before Start. Run the [five-second manual meter](crates/audio/README.md) with approved test signals first. macOS uses a Core Audio tap, Windows uses WASAPI loopback and Linux uses a pinned PipeWire sink via pw-record. Hardware operation is unverified.
- **Storage** defaults to `~/MicroTrainer/records` in your home directory. Change it in **Settings → Question input → Recording folder**. The old home default and the original automatic Documents location change to the new default for future sessions. Custom choices, including an explicitly saved Documents folder, stay in place. To inspect old archives, open `MicroTrainer-recordings` in your home folder or `Micro Trainer/Interviews` in Documents in the file manager. The app never moves them. Selecting a folder checks it for interrupted sessions. Automatic recovery follows the last recorded location until a new recording starts. Check iCloud or OneDrive sync and folder access. Allow about 230 MB per hour for two WAV tracks. The archive includes a transcript journal, spoken Markdown and session metadata. The hidden owner lock protects active sessions. Model files, API keys, generated suggestions and manual lookups are excluded. The app remembers the archive folder locally. Use a private folder, especially on Windows where access controls are inherited.
- **Answer source** defaults to fictional cards. For disconnected use, import a nonempty English JSON array shaped like [cards.json](contracts/cards.json). Each pair of documentKey and blockKey must be unique. Imports stay in memory. An empty answer is browse-only. The sample library and standard JSON lookup use lexical retrieval.
- [Knowledge pack v1](contracts/README.md#knowledge-pack-v1) supplies optional [background evidence for drafts](#experimental-knowledge-pack). [Create and check a fictional pack](docs/knowledge-pack-authoring.md).
- **Memora** requires an exact HTTPS origin and viewer password. Browse-only downloads the library. Returning through the topic menu uses browse only. To send questions when you start, explicitly choose **Memora · search** in Settings and supply a search bearer if needed. Loading another account clears the previous one even if the request fails. The selected company tag accompanies queries to compatible servers. The server may use external embeddings. Never enter a management token. A failed search disables further network searches for that session. There is no delayed resend. Select Record only when the server is unavailable. See [isolated server and HTTPS setup for loopback](experiments/search/README.md). HTTP-only installations can use local JSON without changing the service.
- **Company** comes from the topic selector. Selecting a tag sends no request. Select All topics to omit the company. Browse only and older servers never receive a company preference. Live uses a tag only to break ties. All Q&A requires an exact tag match.
- **Prepared answers** use body (Simple) with optional senior and example. Expand All Q&A to read available originals. Live shows the switcher only for three distinct texts. Even a single prepared variant disables local rewriting. Example is labelled hypothetical.
- **Interview language** controls Whisper and the Live answer. Auto infers the answer language from Call text and retains it for short follow-ups. Russian questions are translated to English for retrieval. Russian Live variants are translated copies. All Q&A keeps the English originals. For translation, start [cloud-disabled Ollama](crates/translation/README.md) and enter an installed model tag in Settings. Install Ollama models separately. A missing translator leaves English searches usable and reports a translation error when required. On the synthetic set qwen2.5:1.5b mistranslated some technical terms and a cold qwen3:4b request exceeded 30 seconds. Review source answers before relying on them.
- **Local answer style model** is separate from translation. Enter a trusted installed model with Ollama cloud disabled. On a plain library match choose **Generate styles** to rewrite the selected answer locally. The original remains available.
- **Ask GPT directly** under **Answer source** works without a library, Memora or Ollama. Allow direct GPT for this session and provide your own OpenAI API key. OpenAI may charge for each submitted question and each eligible spoken Call question, including WAV replay. Only question text and instructions go to the model. Mic transcripts, audio, cards and history stay out of the request. Empty submissions and scripted demo prompts never invoke direct GPT. The client requests general answers and abstention on personal questions. Review results and avoid sensitive information.
- **Optional GPT fallback** is off by default. In Settings explicitly enable it and enter a separate OpenAI API key for one session. Unmatched Call questions, including WAV replay, and typed questions can go to OpenAI and incur charges. Scripted demo prompts are excluded. Only successful empty lookups qualify. A search or translation error never invokes GPT. In both GPT modes one request asks for three formulations of the same answer. The request uses gpt-5.4-mini, store=false, a 12-second timeout and no retries. It contains the original question and language instructions, without audio, history or card text. Personal-question filters are incomplete. Keep it off for confidential meetings. GPT suggestions are labeled and never written back to the library. Stopping ignores outstanding results but cannot retract a request already sent. No real OpenAI calls were made in verification.
- Memora credentials are memory-only for the running application. GPT consent and key reset at Start in the UI. The session worker retains the key only for its requests. These session credentials are separate from the optional AI-assisted answer key.

## Managed models on upgrade

**Speech recognition → Advanced → Open models folder** opens `MicroTrainer/models` in your home directory. Speech uses a single Whisper and Silero pair under `speech`. Local card search uses `e5`. On the first check of each pack, Micro Trainer prefers a verified home installation. Otherwise, when there is no active home installation, it can copy the expected files from the previous managed app-local `speech` or `suggestions` directory. It verifies the staged files before switching the active pointer. This needs enough free space for another copy and uses no network. The original stays in place for rollback. Removing the new installation in Settings prevents automatic reimport. Keys, preferences, libraries and manually selected files stay separate.

If checks fail, inspect the folder for links or conflicts and check permissions and space. Recheck the local files or choose a download explicitly. You can still type questions with Local. If the home folder is unavailable, choose a writable recording folder before recording.

## Optional AI-assisted answers

On Apple silicon with `whisper` or `whisper-cpu`, choose **Interview folder** or **Local JSON**. Open **Settings → Suggestions**. **Local** matches on this device and keeps any saved key for later. The preference survives restarts when local storage is available.

1. Review what OpenAI may receive, including [Knowledge Pack facts](#experimental-knowledge-pack), before choosing **AI-assisted**. Paste your OpenAI API key in the masked field and choose **Save key**. Rust checks the format locally and stores it in macOS Keychain. No test request is sent. Expand **OpenAI key** to replace or remove a saved key. **Replace key** opens an empty field. If Keychain is unavailable, unlock it and retry.
2. If the [E5 pack](docs/early-live.md#offline-pack) is missing, expand **Local card search**. Use **Download & enable** to keep the managed pack across launches. A trusted folder chosen under **Advanced** lasts until quit and is checked at Start. AI-assisted matching needs E5 even for typed questions.
3. Choose **Done**. Ready shows **Local + AI-assisted** when both modes are selected for Start. Open **ⓘ** beside the suggestion hint or heading for details. OpenAI receives the question and up to 10 sources, including up to 4 eligible facts. Charges apply, data may be retained and answers can be wrong. Select the mode to review selection and drafting in Suggestions. If Ready shows **Local** with a setup hint, select it to open the relevant control in Suggestions. With a usable key source and E5 selected, compatible starts use AI-assisted automatically unless you choose Local. Rust checks the current library revision, topic and input mode each time. Stale libraries, incompatible assistance, demo and replay stay local for this selector. **Stop** cancels pending work. A request already sent can still be charged.

With a saved Keychain key, Micro Trainer checks access once per launch when AI-assisted is preferred, even before you load cards or set up E5. Local skips the check until you choose AI-assisted. If macOS denies access, you can start locally or unlock Keychain and choose **Settings → Suggestions → AI-assisted → Retry**. Reopening Settings and starting another interview leave the result unchanged.

Rust keeps the key in memory across interviews until you replace or remove it or quit the app. Restart after changing Keychain outside Micro Trainer. Saving, replacing or deleting a key may trigger separate macOS prompts. A missing Keychain key never switches to a file or environment key.

**OpenAI key → Advanced key options → Choose key file…** accepts a private regular file containing `OPENAI_KEY=…` (maximum 64 KiB). Press Command+Shift+Period to show hidden files. Existing file selections remain valid. Rust stores a source marker or the file path in a private preference (0600). With no saved selection it can use the native process environment, first `OPENAI_KEY`, then an absolute `MT_LUNA_ENV_FILE`. Keep credentials out of build commands, source control and packaged resources.

**Remove key** deletes a Keychain entry. **Forget file** clears the file reference. Removing a runtime key disables its use in this app. Each action switches to Local and leaves external files and environment unchanged. To switch from Keychain to a file, remove the saved key first. To use an available runtime key after removal, explicitly select **AI-assisted → OpenAI key → Advanced key options → Use runtime key**.

For each eligible final Call or typed question, OpenAI may receive that question and up to ten sources. Each source is a complete question and main answer pair or an eligible background fact. Only enable this with permission to share the contents. Charges apply and the provider may retain data. No audio, Mic text, previews, automatic replay, demo, history, translations, tags, paths or source identifiers are included. A separate local E5 index ranks answered cards in the selected topic by descending title cosine similarity, breaking ties in library order. Request codes 1 through N follow that order. A single Responses request uses `gpt-6-luna`, low reasoning, `store: false`, a strict [answer schema](docs/ai-assisted-v1.md), 1,024 output tokens, a 96 KiB request limit and a 12-second timeout. There are no redirects or automatic retries. The model can select a prepared card, draft up to four sentences citing sources, or abstain. A refusal, invalid response or service failure is separate from **No match**. There is no second request.

Live starts on **Local**. A dot marks a different unseen **Prepared** answer or a **Generated** draft under **AI-assisted**. If Local finishes with no match, the reader can switch once to the assisted answer unless you already chose a source or held the reader. Use Left and Right on the source tabs or click them. Each source remembers its own reading position. One lookup can be in flight and only the newest waiting question is kept. An unavailable service leaves Local usable.

Select a numbered reference to check the original question and main answer or a background fact for that sentence. Press Escape or close the source to return. Numbers refer to this request only. Validation checks the structure and citation positions. It cannot verify factual support. Review the sources before relying on an answer.

Generated text and citation details normally stay in session memory. Optional [session reviews](#local-session-reviews) can retain drafts and source fingerprints on disk. They are never added to All Q&A, preferences, the recording archive or displayed-card hashes. Reading a prepared card retains the existing archive behavior. Call transcripts and audio follow the normal recording policy. OpenAI may retain the submitted data.

### Experimental Knowledge Pack

On Apple silicon with `whisper` or `whisper-cpu`, select **Interview folder** or **Local JSON** first. Starting from Sample? [Try a fictional pack offline](docs/knowledge-pack-authoring.md#attach-and-remove-the-pack-offline). Open **Settings → Suggestions → AI-assisted → Knowledge Pack**.

Switching from **Local** to **AI-assisted** with a supported setup uses `~/MicroTrainer/knowledge` automatically unless you have another source or turned sharing off. After Start, OpenAI may receive up to four facts per eligible question. **All current, new and edited facts qualify across interviews, roles, topics and supported inputs regardless of tags.** Charges and retention may apply. Opening the app alone sends no questions.

- On upgrade, a valid earlier approval still covers only its original interview, cards, topic and input. With no valid approval, facts stay off. If AI-assisted is already selected, expand **Knowledge Pack** and choose **Use facts for all interviews** to allow automatic use. Selecting the active mode again, opening help and saving or recovering a key leave access unchanged.
- Under **Knowledge Pack**, choose **Turn sharing off** to keep your source and use cards alone. **Off by choice** survives restarts and changes between Local and AI-assisted. **Use facts with AI-assisted** restores automatic use. **Local** keeps matching on device. If a preference cannot be saved, check app storage and retry before quitting.
- **Remember folder…** selects a different folder. Keep only approved v1 packs directly inside it, up to 32 visible JSON files, 16 MiB and 500 facts combined, with unique IDs. Avoid links and keep reviews elsewhere. The app checks the folder on setup and again at Start. Each session keeps a fixed snapshot. Missing, invalid or replaced folders leave cards available. Fix the files or use **Reconnect…** to select a replacement. A broken custom folder never switches to the standard one.
- **Attach JSON…** replaces the folder with one [v1 file](docs/knowledge-pack-authoring.md) in memory. Replace it to pick up edits. Cancelling or choosing an invalid replacement keeps the current source. **Remove pack**, **Disconnect folder** or quitting with a temporary file leaves sharing off and preserves the original files.

Local and All Q&A still use cards only. For AI-assisted drafts, E5 ranks facts by title and text separately from card titles. The single request keeps the top six available cards and adds up to four facts, filling unused slots with more cards. Facts can displace cards ranked 7–10. Only fact text and request positions leave the device for pack entries. Check the numbered sources. A fact can support a draft but cannot be selected as a prepared card. [Eight synthetic checks](docs/knowledge-e.md#results) passed. Real interview quality remains unverified.

The [offline quality comparison](docs/luna-quality-d.md) pairs historical outcomes with frozen evidence and saved assessments. See the [testing guide](docs/luna-testing.md) for synthetic checks.

The [historical reader study](docs/luna-replay-c.md) covers six variants of saved Luna responses. Private replay is opt-in and separate from the typed batch.

For Luna changes, start with the [offline fixtures and contributor guide](docs/luna-testing.md). The fixtures check which answer and sources the handler returns without calling a provider.

### Local session reviews

In **Settings → Question input**, turn on **Save session reviews** before Start. It is off by default. With Local JSON or an interview, Stop writes missed or interrupted questions and drafts to `~/MicroTrainer/review/<session-id>/suggestions.jsonl`. A session with nothing to review creates no file. Quitting unexpectedly before Stop can lose the review.

Reviews may contain sensitive typed or final Call text, answers, topics, timing and source fingerprints. Drafts can repeat facts even after a pack is removed. Use **Open review folder** and delete a session directory to discard it. Turning off review affects future sessions. Removing a review leaves the original recording and library intact. Keep this directory private and check your system sync settings. Micro Trainer never promotes drafts to facts or sends these logs for analysis.

### Offline typed comparison

The [evaluation plan](docs/luna-selection.md) separates offline wiring from metered evaluation. On a supported Mac, supply absolute paths for `MT_LUNA_RUNTIME` (trusted pack), `MT_LUNA_INPUT` (JSON) and `MT_LUNA_OUTPUT` (new private JSONL file). Use synthetic data outside Git. Input contains `cards` in [import format](contracts/cards.json), optional `tag` and `queries` with unique string or numeric `id` and trimmed `text` of up to 2,000 characters. Adjacent identical questions would be deduplicated and are rejected.

```sh
MT_LUNA_PAID=NO cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --features whisper-cpu luna_batch -- --ignored --nocapture
```

This runs the typed Hub after E5 warmup. The fake transport returns a strict prepared answer with choice 1. Each row includes the input ID, one-based library indices in `candidates` and `local`, Local status, request-local `choice`, error, usage and paid flag. Check `kind` for card, draft or abstain, since both draft and abstain use choice 0. A technical failure has no kind. The `rule` field identifies the compatibility path, including recovery of a mixed draft as a card. The `citations` field contains only request positions per sentence. `apiMs` measures transport, `selectorMs` includes queueing and ranking, and `appMs` runs from submission to observing both results. The headless test measures no display. In Live, first-line acknowledgements after two frames provide separate Local and assisted timestamps. These are visibility estimates.

Only the coordinator may run the separately authorized metered comparison. It requires `MT_LUNA_PAID=YES`, `MT_LUNA_LIMIT` equal to the exact number of queries and a runtime credential. Cargo's offline flag only controls dependency access. Reserve calls externally before starting, use a single query per process for individual cost control and stop on technical failures or unknown outcomes. Never rerun an uncertain request.

### Recording a Luna experiment

The [offline example](experiments/luna-single-call/README.md) captures synthetic request and response bytes for a [stage E replay](docs/luna-capture-e.md). Experiment scripts opt in explicitly. The desktop app and typed batch keep their existing storage behavior.

## Verify

First install dependencies and the Chromium binary. Default tests use synthetic data, mock IPC and loopback fixtures. No live devices or paid services are required.

```sh
npm ci
npx playwright install chromium
npm run build
npm test
for name in archive audio memora-client transcription translation gpt-fallback; do
  cargo test --locked --manifest-path crates/$name/Cargo.toml
done
cargo test --locked --manifest-path src-tauri/Cargo.toml
git diff --check
```

On Apple silicon the desktop feature `whisper` includes Metal for suggestions during speech. Use `whisper-cpu` alone for a CPU-only speech build or omit both for a build without speech. Ordinary final-only recognition requests CPU. Other targets exclude Metal and the E5 runtime. See [Early verification](docs/early-live.md#offline-verification) for offline tests with both feature sets. Set `MT_BROWSER` to an installed Chrome executable to run the UI suite offline.

For a separate opt-in check of the actual download, native model loading and offline reopen, use a fresh temporary directory. This leaves both public files there for replay. It requires the speech build prerequisites and network access to Hugging Face.

```sh
MT_SPEECH_TEST_DIR="$(mktemp -d)" cargo test --locked --manifest-path src-tauri/Cargo.toml --features whisper real_speech_setup -- --ignored --nocapture
```

For the optional [multilingual retrieval prototype](experiments/semantic-search/README.md), run `bash setup.sh` once from `experiments/semantic-search` to download dependencies and model files. Run `npm test` and `node probe.mjs` there offline. This experiment does not change live search.

With populated caches add --offline to Cargo commands. The [audio](crates/audio/README.md), [speech](experiments/speech/README.md) and [search](experiments/search/README.md) experiments document optional measurements. To test translation using only a synthetic load-balancing question and a trusted local daemon, run the following.

```sh
MT_TEST_TRANSLATOR=qwen2.5:1.5b cargo test --locked --manifest-path src-tauri/Cargo.toml local_russian_loop -- --ignored --nocapture
```

CI builds desktop binaries on three operating systems. Real device, installer, signing and update acceptance are still open.

### Offline interview replay

Use the [Unix interview-eval guide](docs/interview-eval.md) for private local snapshots, Markdown, prepared questions or normalized dual WAV. This diagnostic never opens the app or provisions models. Run synthetic tests with `cargo test --locked --manifest-path crates/interview-eval/Cargo.toml`. Add `--features whisper` for native builds.

For the opt-in [native Live comparison](experiments/context-replay/README.md), use a Whisper-enabled debug build, isolated WAV fixtures and local inference. Run the synthetic checks before evaluating private inputs.

## License

Micro Trainer is free software. You may redistribute and modify the project code under the [GNU General Public License](LICENSE) as published by the Free Software Foundation, either version 3 of the License or, at your option, any later version (`GPL-3.0-or-later`). The software comes without warranty, including any implied warranty of merchantability or fitness for a particular purpose.

Third-party software, fonts and model files retain their respective licenses. This grant does not cover users’ recordings, transcripts or private libraries.
