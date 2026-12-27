# Automatic Metal selection for Early

Standard remains the default. To opt into Early, install a [local E5 pack](early-live.md). Check Early availability separately from Whisper acceleration. Processor model and memory size alone cannot establish that a machine will keep up.

## Device selection

On macOS arm64, the `whisper` feature lets Early request Metal. The `whisper-cpu` variant and Standard use CPU. Auto requests acceleration, but Whisper may choose CPU internally. Check where each context places its weights in diagnostic logs.

If initialization returns an error on the accelerated path, the app prepares both recognizers again on CPU. If decoding returns an error, the recognizer retries the same buffer once on CPU before recording the result in history. Early stays enabled. This decision applies for the rest of the session. A new Start allows acceleration again. The retry cannot recover from a native crash or hang.

## Evidence and limits

Tests covered three Tauri configurations, CPU and Auto on synthetic WAV input, reopening, E5 and the Chrome reader with mocked IPC. A separate diagnostic build confirmed Metal placement for both Whisper contexts and a switch to CPU for both after injected initialization and decoding errors. These tests did not simulate process termination.

### Before changing the default

Keep mode eligibility separate from device selection. Open issues include shipping a verified E5 pack beyond macOS arm64, language support and preserving GPT and translation settings across mode changes. Never enable Early automatically when required components are missing.

After the [background replay](plan.md#early-release-preparation), repeat checks on less powerful Macs and independent interviews, under load and with late final transcripts at Stop. Verify reading in a native window. Check dependencies and actual behavior on each additional OS. A dependency graph alone cannot establish runtime support.
