# Interview window

A first-time user can try a sample answer or prepare a call without opening a device, creating recording files or sending a paid request on launch.

- **Terms of Use** must be accepted before starting, including sample practice. The checkbox disappears after acceptance. Settings offers review and withdrawal between sessions. Escape closes the dialog without changing acceptance. Without storage acceptance lasts only until close.
- **Set up speech** opens Speech recognition. Review the source and size, then choose **Download & set up**. Cancel or retry there. The installer verifies both files and loads them together before reporting success. **Advanced** accepts trusted local files. A verified installation skips this first screen on subsequent launches.
- **Try without recording** starts a temporary English sample session with an editable question. Enter submits it. Stop restores the original setup, language and topic without carrying over permissions.
- **Record without transcription** opens a separate preparation step. Back returns to the first screen. Review topic, language and consent before starting. The microphone and all system sound are recorded even when transcription is off.

Choose **Settings → Question input** independently of **Answer source**. Use **Settings → Answer source** to change it. Labels beside the tabs identify sample data, JSON, Memora access, GPT, recording without answers and test inputs. A local interview shows the selected topic below the tabs. Under Local JSON, **Import cards** opens the file picker. **JSON format example** shows a copyable template. After import, check the card count. **Replace** keeps the current cards and topic until a valid file loads. If the file is unreadable, invalid, empty or has duplicate keys, correct it and try again. You can still start with your previous cards. An import and a loaded Memora library remain available separately until replaced or you close the app. Loading Memora again clears the old account immediately, even if the new login fails. Memora browse provides All Q&A. Starting with Memora search sends questions and the selected company tag to compatible servers. External embeddings may process questions. Other tags stay local. **Ask GPT directly** skips library search and local translation. Enter your own session key and opt in after reviewing the cost and question scope. Changing the source or input clears the key and permissions. Review the destination and sync warning under **Question input → Recording folder**. A missing requirement opens its corresponding control.

| Input | Action | Saved audio |
| --- | --- | --- |
| Type questions | Start typing, or Browse library for browse-only | None |
| Listen to the call | Start without transcription, Start session with models, or Record with Record only | System sound and microphone |
| Demo | Start demo | Synthetic tracks with scripted questions |
| WAV replay | Play replay | Local Call.wav and Mic.wav from the chosen folder |

Demo and replay leave the physical microphone off. With direct GPT, Demo sends only typed questions to OpenAI. Memora search can send scripted questions to the connected server. Live names the service. Open ⓘ for question scope and possible GPT charges before Start. Review the folder and any external processing before starting. After Stop, check the outcome and elapsed session time. An incomplete recording shows a warning and reason. **Open recording folder** opens the archive in the file manager. Expand **Folder path** to select and copy its location. **Back to home** returns to setup without starting capture.

## Settings and contextual help

Open one section at a time. Hover or focus a **?** for a short explanation, or click to pin it. Move onto the explanation to keep reading. Press Escape to dismiss it while keeping Settings open. Tab away, click elsewhere or scroll the control out of view to dismiss it. **Terms of Use** opens at the beginning each time. Scroll the text independently of **Close** and **Withdraw acceptance**.

- In **Speech recognition**, **Files selected** means Start still needs to check a manual pair. **Ready offline** identifies verified setup.
- In **Question input**, review the recording scope and sync warning. Use the folder’s **?** for its full path. In **Answer source**, review the destination before loading Memora or allowing a direct GPT request.
- In **Suggestions**, check the OpenAI disclosure above the key and search rows. The question mark explains selection and drafting. **Local timing** explains when local suggestions can appear. Check Ready for the mode that will actually start.
- In **Answer tools**, expand **Local Ollama** for a copyable launch command and example model. Disable cloud access before using translation or styles. GPT fallback can send unmatched Call and typed questions, including WAV replay, to OpenAI. Charges may apply. Direct and fallback GPT keys last for this session only. The separate key saved in Suggestions can persist in Keychain.

## Find a topic

Before Start, click **All topics** or the current topic in Live or All Q&A. You can browse without speech models. Try a company, date, role or topic. Check the date and role below each interview. When a company is missing, the title comes from the filename.

Selecting a result changes the library and filter together. For an interview, choose its row again to clear a topic filter. Other libraries use **All topics**. Only that library shows verified counts. Choose **Use Sample**, **Use Local JSON** or **Use Memora · browse only** to return to a loaded source. To send questions online again, explicitly select **Memora · search** under **Settings → Answer source**. You may need to load it with a search bearer. Opening the topic menu makes no service request. **Manage answer sources…** closes the menu and focuses **Library source** in Settings. Press Up from the search field to reach this last action, then Enter. Done or Escape returns to the same tab and restores focus to the topic button when available. Direct GPT and Record only have no topic menu.

## Interview folder

Open **All topics** (or the current topic) in **Live** or **All Q&A**. On macOS and Linux the menu checks for `~/MicroTrainer/interviews` when no folder is connected. **Use ~/MicroTrainer/interviews** authorizes local scanning without a file dialog. Selecting an interview there enables **Reopen on launch**. Closing the menu before selecting leaves the current source unchanged and saves no new access. For a custom directory, use **Choose another folder…** or **Connect interview folder**.

Search by company, name, date, role or topic. Each interview has one result. Same-day results include the filename suffix. Choosing one opens its company or the full interview when no company is listed. If a topic matches another interview, select the interview first. Reopen the menu and choose the topic under that interview to filter its cards. Opening the menu also discovers new preparations. Both tabs share the selection. Folder tags stay separate from the topic saved for Sample. Dates never schedule a recording.

Use **Settings → Answer source → Interview folder** to check how many interviews are available, change the folder, reload, manage reopening or disconnect. Before selection, **Find interviews** returns to the shared menu. After selection, use **Done** and open the current topic. If the current metadata changes, use **Reload** before selecting a topic. For older single-interview access, choose the folder again to authorize indexing or disconnect.

Only the chosen folder is listed, without recursion. A [v1 preparation](../contracts/README.md#interview-v1) is one dated JSON file. Choose the folder again to enable JSON on an older metadata-only grant. Discovery reads dated JSON in full locally and returns only names, tags and change tokens. A JSON replacement takes priority over Markdown with the same stem, even if unreadable or invalid. Repair it and reload. Pending answers stay out of practice. The separate Local JSON importer still expects a card array.

A legacy preparation has two adjacent files with the same stem, for example `2026-03-03-practice.md` and `2026-03-03-practice.memora.json`. Discovery reads matching metadata and optional local overrides. Only the selected Markdown body is read. If a selection fails, check the files, reopen the menu and choose again. Use **Reload** in Settings for changes to the active interview. Use regular files without links. The reader limits each file to 1 MiB, each interview to 1,024 questions and each directory to about 4,096 entries and 256 preparations. The index skips invalid metadata and limits each preparation to 512 distinct topic tags of at most 512 bytes each. A scan processes up to 16 MiB of JSON and metadata and returns up to 4,096 tags or about 1 MiB of entries. If the menu reports a limit, choose a smaller folder. Use Local JSON on Windows.

```markdown
## Architecture
### 1. What does a cache do?

It keeps reusable results near readers.

## Questions to ask
- How is performance measured?

## Closing
### 2. How do you handle stale data?

**Simple:** Expire data after a short interval.
**Example:** For example, refresh a listing every minute.
```

```json
{
  "role": "backend_engineer",
  "topics": {
    "What does a cache do?": ["cache"],
    "How do you handle stale data?": ["cache", "consistency"]
  }
}
```

Use consecutive numbered level-three headings starting at 1. Match each title exactly once in `topics`, excluding its number. Plain answers extend to the next heading. For styles, begin with **Simple:** in bold and optionally add **Senior:** and **Example:** in bold on separate lines. Unnumbered sections are skipped. Keep private notes and questions for the interviewer under separate level-two headings. Start a new level-two section before resuming the numbered questions. The reader rejects ambiguous formats such as fenced examples, HTML comments and inline note labels. Review your answers before use. It cannot recognize private information in ordinary prose. Keep company, role and interview namespaces out of topics. Use letters and digits with hyphens or underscores for slugs.

An optional `company` in the metadata sets the company tag. A local `2026-03-03-practice.trainer.json` containing only `{"company":"example"}` overrides it. Each card uses the full stem as document key and a block key such as `q01`. Tags are company if known, role, interview and then the original topics.

Before Start, save your edits and switch back to the Micro Trainer window in **Live** or **All Q&A**. With Interview folder active, the app rereads the selected preparation on return. It keeps your search and any topic that still applies. An expanded question stays open if its title is unchanged and it still matches. Check the topic in Live and answer timing in Suggestions after editing. Reopen the menu to discover new files. Settings offers **Reload** for empty folders, changes and errors.

Start checks the selection again. If cards changed since review, check the updated topic and start again. Cards stay fixed throughout the session. A missing interview never selects a different document.

If you see **Previous cards**, repair the files and switch back or use **Reload**. To use the last good copy instead, choose **Use previous cards once** in Settings. Returning to the window for another automatic refresh clears that choice. On a fresh launch there is no cached copy.

**Reopen on launch** saves the directory path, filesystem identity, indexing grant, selected stem and topic in local app data. The app refreshes metadata and reloads the selection on launch even after switching sources. A missing topic falls back to the company or full interview without carrying over a legacy topic approval. Automatic fact sharing follows the AI-assisted preference. Turn it off to remove the saved choice. **Change folder** replaces the grant and turns off reopening until you enable it again. **Disconnect** also releases the folder in memory. Neither action modifies source documents or deletes recordings. Keep the recording folder separate. Recording archives may retain the tag, document and block keys and hashes. The OS may sync these files. Local search stays on device. Memora, direct GPT, GPT fallback and Ollama are disabled for this source. Enabling [AI-assisted answers](ai-assisted-v1.md) sends the question and up to ten sources including up to four eligible facts to OpenAI.

## Launching demo

From the checkout after `npm ci`, run `npm run demo`. To start a new instance of the packaged macOS build from the checkout, run

```sh
open -n "src-tauri/target/release/bundle/macos/Micro Trainer.app" --args --demo
```

Only the exact argument `--demo` selects demo on startup. It leaves Start demo idle. The debug synthetic replay probe keeps its separate launch path.

## Suggestions

| Surface | Decision and result |
| --- | --- |
| Settings → Suggestions | Choose Local or AI-assisted answers for Interview folder or Local JSON on a supported Mac. Review the OpenAI disclosure before choosing AI-assisted. Only AI-assisted shows key controls. |
| Timing | Choose when to suggest answers for Call or WAV. Changing matching modes preserves the timing choice. Timing stays hidden for typed input or when transcription is off. Local matching of typed questions works without E5. |
| Local card search | Prepare the shared pack for local suggestions during speech and AI-assisted ranking, even before loading cards. Local setup needs no key. |
| OpenAI key | Save a masked value in macOS Keychain. Cancel, Local, switching sections and leaving Settings discard the unsaved value. Use Advanced key options for a private file. |
| Ready | Check which mode will actually start. When recording with suggestions, hover, focus or click ⓘ beside **Get suggestions as you listen or type** for input and permission details. In Local + AI-assisted it also explains what OpenAI receives, charges, possible retention and errors. Escape closes help. For typing and other inputs, use ⓘ beside the heading for external processing details. Select the mode to review selection, drafting and timing in Suggestions. Done returns focus to the mode with the same topic and input. |

**Local** keeps the saved source without opening Keychain. **AI-assisted** can open with no key or pack. OpenAI can select a prepared answer or draft one with references. Both may be wrong. OpenAI receives each eligible question and up to ten sources including up to four eligible facts. Charges apply and the provider may retain data. Press Enter or **Save key** to store a pasted value in Keychain after a local format check. Expand **OpenAI key** to replace or remove a saved key. **Replace key** always starts empty. Opening the search row closes key setup and discards unsaved edits. If access fails, unlock Keychain and retry. Confirm **Remove key** to delete the entry and return to Local. Forgetting a file or disabling a runtime key leaves the original source untouched. Use Advanced key options to reuse a runtime key after removal.

With AI-assisted preferred and a Keychain key saved, the app checks access once on launch, even without cards or E5. Starting in Local defers this until you choose AI-assisted. **Checking Keychain…** appears in Settings. If access fails, **Keychain key unavailable** stays visible there until you choose **Retry**, change the key or restart. You can switch to Local while waiting. A late reply preserves that choice. Stop, focus and subsequent interviews reuse the result without another prompt.

Switching from **Local** to **AI-assisted** with a supported setup includes eligible [Knowledge Pack](../README.md#experimental-knowledge-pack) facts across interviews and topics unless you turned sharing off. Read the scope before switching. The **?** explains which questions and how many sources OpenAI may receive.

If **AI-assisted** is already selected, check **Knowledge Pack**. **Off** means no current grant. **This topic** limits access to the approved interview, cards, topic and input. For either state, expand the row and choose **Use facts for all interviews** to allow current, new and edited facts regardless of tags. Selecting the active mode again leaves access unchanged. Resolve any setup blocker first.

**Turn sharing off** withdraws scoped or automatic access. **Off by choice** survives switching modes and restarting. Choose **Use facts with AI-assisted** to restore automatic use. If saving fails, retry before quitting. An invalid folder at Start leaves card-only answers available. Expand the row to review the error and reconnect.

**Question input → Save session reviews** controls [local reviews](../README.md#local-session-reviews). Check the saved or failed result after Stop separately from recording status. Check folder access with review off, too.

**Local + AI-assisted** means both paths are configured for Start. **Local** alone reflects your Local choice. If you prefer AI-assisted and see a reason next to Local, select it to review setup. **Add key** focuses the empty key field. If Keychain is unavailable, the shortcut focuses **Retry** without checking again. When both prerequisites need attention, start with the key. **Set up search** or **Check search files** opens the pack details when only E5 needs attention. Opening setup leaves your preference unchanged.

**Local card search** finds the relevant cards on this device before OpenAI sees a question, including typed questions. **Download & enable** installs the managed E5 pack that Micro Trainer restores on launch. **Advanced** lets you select a trusted folder for this run. Start validates the files. After quitting, select that folder again or use the managed installation.

If an otherwise eligible session is waiting on pack restoration or key access, Ready shows **Checking…** and pauses Start. The mode still opens Settings so you can switch to Local immediately. When E5 is missing, Local Start stays available during the key check. A missing pack, inaccessible key or incompatible setup leaves Ready on Local. If deletion succeeds but the preference cannot be cleared, the app reports the missing key and lets you retry removal. Compatible starts use the selected mode automatically without another checkbox.

## Live matches

**Preparing…**, **Stopping…** and **Finalizing…** appear beside Stop. A failed start returns to setup with the reason. The timer and meters indicate active recording. **Listening…** applies to Call with speech recognition. **Recording without transcription** captures both tracks. Type a question for manual lookup. Demo and WAV replay identify their own inputs.

A skipped turn stays out of the reader. In a library session, if **Ask** stays enabled with an empty field, use it to submit the latest skipped turn. A search in progress, a failed search and a completed search with no match have distinct results. The question, source labels and match counter help identify the answer. **New question** stays within reach while you scroll.

On each new question, Local appears first. A dot marks an unseen draft or a different prepared answer, even when you explicitly stay on an empty Local tab. When Local has no match and AI-assisted does, the reader switches once unless you chose a tab or held the reader. A refusal, invalid response, unavailable service or **No match** leaves Local usable. Each tab retains its scroll position. Use Left and Right when focused on the tabs.

**Prepared** shows a selected library answer. **Generated** shows plain sentences. Select a numbered reference with Enter or a click to pin the question and inspect the original question and main answer or a Knowledge Pack fact inline. Check that the source actually supports the sentence. Escape or **Close source** restores focus to the reference. Changing the answer, revising the question or leaving Live closes the inspection. Returning to the draft restores its reading position. Drafts have no translation, style or follow-up controls.

**All Q&A** continues to browse the original library. Optional session reviews can save drafts with source fingerprints. Reading a draft records a visibility time in memory without adding a card, hash or draft text to the archive. Inspecting its sources creates no card record either. Prepared answers keep their usual displayed-card evidence. Recording and final transcript rules still apply.

Live shows the interviewer’s question above up to three prepared questions in search order. A single answer opens immediately. The header identifies the library. Ordinary answers have no separate source row. GPT, local rewrites and translation status appear above their text. With multiple results, the first is open and its counter shows the number of choices. A short tag or document and block keys distinguish identical questions. Select another heading with a click, Enter or Space. The current heading stays open if selected again.

Left and Right move one match without wrapping. Switching opens the answer at its heading. A prepared style follows you across matches in the same question revision. Cards without styles temporarily show their plain answer. Local rewrites and their style selection stay with one match. Opening a match uses the existing search results.

Reading pins the question. Use **New question** to catch up or **Follow live** to resume automatic updates. Returning through history or from All Q&A restores your match and reading position. A corrected question starts with its first answer.

### Russian translation

With **Translate answers** enabled and a local model selected, Live translates a Russian question for English library search first. When the target is Russian, the expanded answer appears as **Original** while the local model translates that field. Other matches and prepared styles wait until opened. If **Translation unavailable** appears, the original stays visible and other styles remain available. **Retry** sends just that field to the same local model once. Open the result with **Show translation**. Translation never repeats the search or triggers GPT.

Live switches to **Translated · RU** automatically if you have not started reading or made a selection. Clicking in the reader, changing a match or style, or scrolling pins the text. Use **Show translation** or **Show original** above the style controls to switch versions. Each version remembers its reading position. Page Up, Page Down, Home and End work from the reader and its headings. Space scrolls the focused reader or activates a focused button.

Returning to Live for the first time on a new question starts translation there. Stop ends the wait immediately. See [B2 verification](priority-translation.md) for the mock scenarios and remaining native checks.

## Answer styles

Use **1** for Simple, **2** for Senior and **3** for Example outside text fields. Simple is a short spoken answer. Senior explains reasoning, constraints and trade-offs. Example is an explicitly hypothetical scenario. Selecting a style pins the question and keeps the selected library match. Each formulation has its own reading position.

- A prepared card uses its original `answer` (or `body`) as Simple and two optional string fields `senior` and `example`. See the first eight [sample cards](../contracts/cards.json). The controls appear only for three complete, distinct texts. All Q&A keeps the original. Russian translations use the separate translation setting.
- A plain card appears immediately. For optional local rewriting, enable **Generate answer styles** in **Settings → Answer tools** and enter an installed [cloud-disabled Ollama](../crates/translation/README.md) tag. Press **Generate styles** on the desired card. Only the displayed answer is supplied to that daemon. **Original** stays selected when results arrive. Rewrites remain in memory for that session, question revision and match. They never update the source library.
- Direct GPT or the optional GPT fallback after a successful search miss can return all three formulations in one question-only request. No card, audio, biography or history accompanies the question. A refusal or failure does not trigger a retry. Check generated text before relying on it. Distinct wording does not guarantee factual accuracy.

## Navigation and privacy

- Cmd/Ctrl+1 and 2 switch views outside text fields. Cmd/Ctrl+F searches questions and answers. Use arrows and Enter in pickers, Escape to close.
- Up and Down scroll. Alt/Option+Up and Down navigate question history. Enter or Cmd/Ctrl+Enter submits the typed question.
- Tags such as `company:fern`, `role:backend_engineer` and `topic:cache` are grouped by prefix. Unprefixed tags appear under Topics. Filtering and session requests use the original tag. Each count includes a card at most once.
- During a session Settings exposes only appearance, reading size and always-on-top. Stop stays available.
- The UI writes only the accepted Terms of Use version, theme, reading size, language, the selected Sample topic, card selection preference, local review preference and the recording folder to local storage. The Sample topic applies only to matching Sample cards. The separate native knowledge record stores the folder identity and sharing choice. Older scoped approvals can retain a topic, input mode and approval fingerprint. Credentials, queries and answers stay out of preferences. Only a matching session with a recording path and Recording, Saved or Partial status changes the saved recovery folder. Rejected starts, failed preparation and typed sessions leave it unchanged. The app checks that saved location at launch and checks a different folder only when you choose it.
- JetBrains Mono ships locally with its SIL Open Font License in `public/JetBrainsMono-LICENSE.txt`. Answer text uses the system font.

## Recording and model folders

**Question input → Recording folder** shows the destination. New recordings default to `MicroTrainer/records` under the OS home directory. If home is unavailable, choose a writable folder. **Find older recordings** lists both earlier paths for copying into a file manager. Earlier sessions remain in place. Check `MicroTrainer-recordings` in your home folder, `Micro Trainer/Interviews` under Documents or your previous custom folder. Either older preference can contain the previous home default. The original automatic Documents preference also follows the new default. Explicit Documents choices and other custom paths stay selected. Choose the old folder again and start recording to keep using it.

**Open models folder** in Advanced opens only the managed `MicroTrainer/models` directory. The speech pair and search pack upgrade independently from the previous app-local installations. A conflict or failed check keeps the original files intact. After correcting the problem, recheck local files. Downloads require a separate action. Removing or forgetting a setup leaves legacy copies alone and prevents automatic reuse. To override speech temporarily, select both trusted files. **Use downloaded models** restores the installed pair. See [managed models](../README.md#managed-models-on-upgrade).

## Interface review checklist

Use the [shared design and review guide](https://github.com/MicrowaveDev/microwave-hub/blob/main/docs/agent-playbook/ui-design-review.md) for cross-product examples. The checks below work from this repository alone.

Before drawing a screen, state what the person wants to accomplish, what pressing the primary button will do and what remains stable. Pick the applicable checks and give them to the reviewer with the build or screenshots.

- **First run.** Assume no models, API key or Memora account. Can someone tell what they can try immediately, what they must obtain and how to verify it? Distinguish manual entry, automatic transcription and answer search. Test with sample or local cards and separately with simulated Memora browse and search. Files selected, transcription working and a useful answer are three different outcomes.
- **Before Start.** Identify the mode, missing prerequisites, recording scope and any external processing or cost. Check cancellation, refusal, retry and explicit consent. Opening settings must not start capture or send a question. Keep optional setup off the main reading surface.
- **While reading.** Change the answer style, then the match. Deliver a new question mid-scroll. Check the selected text, reading position and tab geometry until the reader chooses to move. Keep Stop reachable.
- **Settings and completion.** Expand a section, edit a field, switch sections and return. Test file replacement and cancellation, failure to start, recovery after relaunch and the saved path after Stop. Check that credentials and processing permissions do not become preferences. Verify withdrawal, restart and unavailable storage.
- **Visual and keyboard review.** Compare 360 × 460 and 440 × 540 in light and dark themes. Inspect wrapped labels, changing button text, badges, checkmarks and the first and last rows at fractional scale. Tab to a control, hover another, move away, open help and press Escape. Verify focus, menu options and highlights stay visible in the target WebView.

Report the tested state, action, expected and observed result, evidence and any untested platform or native interaction. Add repeatable regressions to [the UI suite](../tests/ui.mjs). Label mock IPC evidence explicitly.

### Shared interview picker and compact Live

- **[Choose once](interview-selector.md#flows).** Live and All Q&A use the same interview and topic so the cards reviewed before Start belong to the interview used for practice. Keep one searchable row per interview. A second selector in Settings would make it unclear which choice applies. Settings manages folder access and recovery.
  - With a connected folder and no selection, open **Find interviews** in Settings. Check that it opens the same picker as **Select interview** on either tab. Press Escape from each tab and check focus returns to its picker button.
  - Choose between two same-day interviews in Live, then narrow the selected interview to a topic in All Q&A. Return to Live and verify the topic. Reopen the picker to check the interview. **Find interviews** should now be absent from Settings.
- **[Keep Live compact](automatic-knowledge.md#live-copy-refinement).** Repeated disclosures compete with Start. Keep recording scope, the effective mode and actionable errors visible. Put routine OpenAI details in ⓘ and Suggestions. Avoid a separate Knowledge Pack status or confirmation on Live.
  - At both sizes and in both themes above, compare AI-assisted typing and call recording before Start. With help closed, check for no audio versus system audio plus microphone. Simulate a missing key and check that Local and the setup action remain visible.
  - With AI-assisted ready, hover, focus and click ⓘ. Check that help covers typed questions in both modes and final Call questions only with transcription. Verify the limits (10 Q&A pairs or 10 sources including up to 4 facts), charges and possible retention. Press Escape and verify the help closes without changing the input or topic.

## Offline verification

Run `npm run build` then `npm test` with Playwright Chromium installed or set `MT_BROWSER` to a Chrome executable. Mock IPC tests save synthetic screenshots under `.local/`. Run `cargo test --locked --manifest-path src-tauri/Cargo.toml` for the startup argument and session tests. Use `npm run tauri -- build --features whisper --bundles app` on macOS with Rust and CMake installed. A bundle build does not verify physical devices or permissions.

For the [folder mock IPC suite](../tests/interview.mjs) alone, run `node tests/interview.mjs` after building. For native offline comparison, set `MT_INTERVIEW_MD` to an absolute Markdown path and `MT_INTERVIEW_JSON` to a matching JSON card array. Run `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml folder::tests::compare_snapshot -- --ignored --exact`. It reads only those inputs and adjacent metadata, saves the selection in a temporary store and reports equality without printing cards.

For a synthetic folder replay, follow [offline verification](early-live.md#offline-verification) with `connection::tests::folder_wav` as the test name. This removes its own temporary Markdown after Start and checks the final match and saved status.

## Answer timing

For Call or WAV, choose **Local JSON** or **Interview folder** under **Settings → Answer source**, load cards and open **Suggestions**. With transcription off, type questions while recording. With recognition on, answers normally appear after a question ends. Open **Local timing** help in Suggestions for the difference between Automatic and After speech. Live keeps runtime warnings about changes to timing and search.

On Apple silicon with Whisper, **Automatic** can suggest one answer during English speech. Choose English or Auto, include at least two answered cards in the topic, set up Whisper and Silero and turn off Answer tools. Auto still needs a matching English word or ASCII term. Choose **After speech** to wait for completed questions. Changing the topic, language or assistance preserves your timing preference. Russian and the separate Answer tools use completed questions. With AI-assisted answers, early suggestions stay local and OpenAI receives only eligible final or typed questions.

**Local card search** offers an optional [download or trusted local folder](early-live.md#offline-pack). Review the sources and size before **Download & enable**. You can cancel or retry. **Advanced** lets you select or change a folder. Cancelling the picker keeps the old selection. **Clear pack** clears the manual override. Only the download persists after close. To remove it, expand **Local card search** and choose **Remove suggestion files**. When Suggestions is hidden, use **Speech recognition** instead. You can do this before importing cards.

Start verifies the pack and builds a temporary index. Stop cancels preparation. If the optional checks fail, answers wait for completed questions. A speech model failure still needs attention. Start and source changes clear GPT access.

During preparation and recording, **Whisper · Auto** means acceleration was requested. Actual device use can vary. **CPU** indicates CPU mode. A reason appears if no device was found, setup failed or decoding switched to CPU. The status survives new matches and does not change the pinned card. Start checks again next time.

Suggestions can be wrong or missing. When the recognizer receives the next stretch of Call speech, the automatic answer disappears, even if the speaker is continuing a thought or there is no replacement. A new independent request can also clear it. Click or scroll to keep reading. New question or Follow live returns to the current suggestion, which can be empty. Alt/Option+Up from an empty reader reopens the most recent suggestion. History holds independent suggestions, including unconfirmed versions. The archive keeps final speech separately from displayed card identifiers and hashes.

## Interview context and completion review · #62

| Surface | User decision | Visible evidence |
| --- | --- | --- |
| Live and All Q&A | Confirm the active topic, read or start | Keep filters and stale-card warnings. A permanent file identifier duplicates the picker and costs a line of reading space. |
| Topic menu and source settings | Distinguish preparations | Show the date, role and any same-day filename suffix in the picker. Settings shows the folder and available interview count. |
| After Stop | Verify the outcome, inspect files or prepare another session | A path alone does not confirm success. An isolated plus has no stated effect. Use a status heading, session elapsed time, an explicit folder action and a labeled return to setup. Expand the selectable path only when needed. |

Keep failures visible independently of folder availability. A partial archive may have gaps. After capture, **Recording failed** shows the reason, session time and any available path for inspection. Only saved and partial recordings support **Open recording folder**. Check the cause before starting again. Elapsed time is session time, not measured audio length. Avoid inferring transcript completeness or a total question count from the live display.

The mocked Chromium suite covered keyboard disclosure, folder opening, return to setup, partial results, stale cards and selection. A separate local check exercised a long path and a failed open at 360 × 460 and 440 × 540 in both themes. The installed macOS build restored the remembered interview and showed the compact header on both tabs. No live recording was made for this review.

### Transcript status after Stop · #76

Read the recording heading first. **Recording incomplete** takes precedence over any text result. **Recording saved** confirms audio even if a separate **Transcript incomplete** warning explains a recognition problem. With transcription off or older snapshots there may be no separate text status.

During automatic restoration, **Open recording folder** and **Folder path** stay available. The session time stays fixed. Leave the app open to finish or choose **Cancel restoration**. Closing also requests cancellation. **Back to home** returns after completion, cancellation or failure. It returns to setup without starting a recording. If a native speech operation is still finishing, typing and demo remain available. Retry recording later or restart the app if it stays blocked.

**Transcript restored** names `transcript-restored.json`. Read the ordered turns there. The live journal and Markdown stay as recorded. Restoration uses only the selected local speech files. It never requests answers. See [eligibility and limits](transcription-queues.md#offline-output).
