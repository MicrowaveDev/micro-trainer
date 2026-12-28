# Automatic suggestions during speech

## Offline pack

On macOS arm64 with Whisper enabled, choose Call or WAV and English or Auto. In **Settings → Answer source → Local JSON**, import at least two answered cards for the selected topic. Set up Whisper and Silero separately and disable AI assistance. Keep **Settings → Live suggestions → Automatic** and open **During speech setup**.

- **Download & enable** requests 215,410,370 bytes over HTTPS. The app checks the 80,019,455-byte npm archive for `onnxruntime-node` 1.21.0 against the [lockfile SHA-512](../experiments/semantic-search/package-lock.json). It reads only the pinned Apple silicon library at its fixed location in the compressed package. It runs no scripts or native code from the package during installation. The tokenizer and quantized model come from Hugging Face, `Xenova/multilingual-e5-small` revision `761b726dd34fb83930e26aab4e9ac3899aa1fa78`.
- The app verifies all three files in a private staging directory, then atomically switches the active reference in local app data under `suggestions`. Cancel or retry there in Settings. A failed transfer preserves the previous selection. Reopening checks installed files offline. Downloads only start on request.
- **Advanced** accepts a trusted local folder containing the files below. This overrides the installation until **Clear pack** or restart. Choosing or clearing a manual folder never deletes its contents.
- **Remove suggestion files** removes the managed files. When Live suggestions is hidden, open **Speech recognition** to manage an existing download. If removal is incomplete, check permissions and retry. If ownership cannot be verified, **Forget suggestion setup** discards the reference and leaves the target untouched. An abrupt exit or damaged reference can leave unreferenced files on disk.

Choose **After speech** to use the usual completed-question lookup. Other platforms, Russian, other sources and enabled assistance keep their existing behavior. Changing timing preserves the pack selection and assistance settings. Start verifies the pack. If verification or indexing fails, local text search still runs on completed questions. Check the selected folder before restarting. Required speech models, recording permissions and consent remain mandatory for the operations that need them.

| Relative path | Contents |
|---|---|
| `ort.dylib` | ONNX Runtime for Apple silicon |
| `e5/tokenizer.json` | Multilingual E5 small tokenizer |
| `e5/onnx/model_quantized.onnx` | Quantized E5 weights |

The app supports one verified pack. From the pack directory, compare `shasum -a 256 ort.dylib e5/tokenizer.json e5/onnx/model_quantized.onnx` with the digests in [suggestions.rs](../src-tauri/src/suggestions.rs). Cards cannot specify executable paths. The app loads a separate temporary copy of the verified library and reads weights and tokenizer from memory. All sessions share a process-wide ORT environment with telemetry disabled. The index is rebuilt each session, so preparation time depends on library size and hardware.

E5 receives `passage: ` followed by the question and answer separated by a space, or `query: ` followed by the incoming utterance. Input is capped at 512 tokens. The app sums non-padding vectors and normalizes the result. It returns up to five nearest cosine matches with nonempty answers in the selected topic, preserving original indices. Selection requires a distinct runner-up and at least one shared ASCII term. Auto detects the language in Whisper. A fully Russian question may lack a shared ASCII term. Select Russian for completed-question lookup.

## When an answer appears or clears

Automatic suggestions during speech use policy P, called Early in the experiments. After each successful search over a partial Call utterance, the leader must score at least 0.78 and beat the runner-up by at least 0.010. The margin drops to 0.004 with question overlap and two shared terms. The check runs even before the app detects a request. Two adjacent prefixes of the same physical speech segment must yield the same eligible card index. The revision must increase by exactly one and the end time must advance. An ineligible leader breaks the chain.

Only the current prefix must contain a question or request. A neutral opening can establish stability for the next revision without triggering a card. A final utterance uses its own request flag and leader eligibility. It neither consumes nor replaces the stored prefix.

[CallFeed](../src-tauri/src/call_feed.rs) passes ordered Call audio to a replaceable preliminary source. A streaming source must report gaps, overflow or disconnection and stop receiving samples after failure. The default source uses a second Whisper context without a backlog. It can skip a busy snapshot because the primary recognizer already received the audio. The [TinyASR comparison](early-tinyasr.md) remains an offline experiment. No alternative runtime or model ships with this feature.

E5 allows one active search and one queued search. While busy, the scheduler can skip snapshots and defer the newest final until space opens. New text cancels the pending decision. A final utterance closes the segment to late prefixes.

If the current search fails, disconnects, times out or makes no progress for two seconds, the app clears the automatic selection and uses local text search for completed questions. It retries only the current eligible final once. New input cannot extend the stall deadline. Completion of a superseded request counts as progress without publishing it. The change never enables a service or sends a question elsewhere. A failed prefix recognizer alone leaves E5 available for finals. Neither optional failure makes a complete recording partial.

A newer revision can correct the automatic answer until the app acknowledges its display. After acknowledgement the app skips searches for that segment. The WebView checks the first line, follow mode, revision and card identity after two frames. This does not establish that the user read the answer.

The first submitted prefix or final from a later Call segment clears the automatic selection, even for a neutral opening or a continuation with no replacement. Older segments and prefixes from a closed segment are ignored. An independent request can also clear the selection. Typed questions do not advance the Call timeline. Manual selection or scrolling preserves the text and reading position. **Follow live** returns to the current automatic answer or an empty Live view.

Stop completes the archive independently of search. After the archive closes or preparation is canceled, the process waits for auxiliary models to release resources before another Start. Native calls run to completion. A non-returning foreign call can still block shutdown and restart indefinitely. See [settings and transitions](ui.md#answer-timing).

## Whisper and CPU fallback

Before preparing two recognizers on macOS arm64, the `whisper` build checks the same ggml device registry Whisper uses and attempts device initialization. Auto requests Metal acceleration. Whisper and the driver choose placement for operations and weights. Ordinary final-only recognition and Silero use the CPU. The `whisper-cpu` build supports suggestions during speech with the same E5 pack on Apple silicon without acceleration.

If no device is available, both recognizers start on CPU. If either Auto context returns an initialization error, the app releases the pair and prepares both on CPU once before recording. If the pair fails, the app checks the required models and tries a single CPU recognizer. Failure of that recognizer ends preparation. File, language, VAD and E5 checks are separate. A native Whisper initialization failure after header validation can also indicate corrupt weights.

If `full` returns an error on Auto, the recognizer retries the same audio once on CPU with fresh parameters. The other recognizer finishes its current call and switches before its next call. The decision lasts until the next Start. CPU contexts load serially. The app revalidates the active pair and checksums before reopening managed models. VAD state, audio and history survive the retry. An empty transcript does not trigger a retry.

If the primary recognizer fails, recording continues with an incomplete transcript. A prefix failure during recording disables further snapshots and leaves final utterances enabled. Unresolved final decode errors produce Partial. Stop ignores late prefix failures but still accounts for final transcription errors. The stop timeout for transcription remains three seconds. A native hang, crash or process termination under memory pressure can prevent recovery.

## Offline verification

For an offline installer check on Apple silicon, set `MT_ORT_ARCHIVE` to the cached raw npm tarball and `MT_E5_PACK` to the trusted pack containing the `e5` folder. Run `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --features whisper-cpu suggestions::tests::cached_install -- --ignored --exact`. It tests rejection of a modified archive, extraction, publication, offline verification and deletion in a fresh temporary store.

Build the frontend first. Use populated caches, CMake and local models. Set absolute paths for MT_E5_PACK and MT_SPEECH_PACK (containing ggml-base.bin and ggml-silero-v6.2.0.bin). The example creates synthetic 16 kHz mono PCM16 Call.wav and Mic.wav in MT_SYNTH. The early_wav test expects an English cache question long enough for two matching prefixes, trailing silence and a silent Mic track of equal length. The expected card is b0 from the built-in library. Check each process exit code. Avoid concurrent builds during WAV tests.

```sh
set -e
# macOS with the Samantha voice installed. Synthesize to files only.
export MT_SYNTH="$(mktemp -d)"
cat >"$MT_SYNTH/input.json" <<'JSON'
[{"startMs":500,"endMs":10000,"channel":"Call","text":"Could you please explain what is a cache, how a cache stores reusable results close to readers and how an expiry policy can control stale reads?"}]
JSON
sandbox-exec -p '(version 1)(allow default)(deny network*)' python3 -B experiments/speech/synthesize.py "$MT_SYNTH/input.json" "$MT_SYNTH"
cargo test --locked --offline --manifest-path crates/transcription/Cargo.toml --features whisper
for feature in whisper-cpu whisper; do
  cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --features "$feature"
  cargo build --locked --offline --release --manifest-path src-tauri/Cargo.toml --features "$feature,custom-protocol"
  for test in session::tests::early_wav session::tests::automatic_wav_downgrade session::tests::continuous_overload_leaves_both_whisper_tracks_running e5::offline_rank; do
    cargo test --locked --offline --release --manifest-path src-tauri/Cargo.toml --features "$feature,custom-protocol" "$test" -- --ignored --exact --nocapture
  done
done
```

The overload test sends the same synthetic speech to Call and Mic, stalls a bounded preliminary queue and checks that both Whisper finals survive. The downgrade test uses the full synthetic question on the first card and checks missing-pack recovery and simulated prefix loss with real recognition and byte-identical tracks. The original synthetic test checks prefix delivery, a simulated display acknowledgement, saved WAV and final text, canceled preparation and restart. GPU weight placement and native window visibility require separate checks.
