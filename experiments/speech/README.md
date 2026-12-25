# 0B · Synthetic English speech on macOS

This benchmark runs local Silero VAD and whisper.cpp on two generated PCM tracks.
It opens no devices. The benchmark executable **prints transcripts** so only use
the synthetic input here. The application library never prints them.

## Reproduce

From the repository root, use Rust 1.88+, CMake, Clang and Python 3. Use a Mac
with Samantha installed for the synthesis step. The first Cargo build downloads
dependencies. Model acquisition is separate from tests and the application.
Obtain trusted GGML files and verify their hashes. The files used here were

| File in ignored `.local/` | Source | SHA-256 |
| --- | --- | --- |
| tiny.bin | [tiny.en](https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin) | `921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f` |
| base.bin | [base.en](https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en.bin) | `a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002` |
| silero.bin | [Silero v6.2.0](https://huggingface.co/ggml-org/whisper-vad/resolve/main/ggml-silero-v6.2.0.bin) | `2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987` |

```sh
D="$PWD/experiments/speech/.local"
mkdir -p "$D"
shasum -a 256 "$D"/*.bin
python3 experiments/speech/synthesize.py contracts/cases.json "$D/replay"
export MT_SYNTHETIC="$D/replay" MT_WHISPER="$D/tiny.bin" MT_SILERO="$D/silero.bin"
export CARGO_TARGET_DIR="$D/target"
cargo test --manifest-path crates/transcription/Cargo.toml --locked
cargo test --manifest-path crates/transcription/Cargo.toml --locked --release --features whisper --lib --test synthetic -- --include-ignored
cargo build --manifest-path crates/transcription/Cargo.toml --locked --release --features whisper --example speech-replay
for model in tiny base; do
  for mode in call both; do
    /usr/bin/time -l "$CARGO_TARGET_DIR/release/examples/speech-replay" \
      "$D/$model.bin" "$MT_SILERO" "$MT_SYNTHETIC" "$mode" > "$D/$model-$mode.jsonl"
    python3 experiments/speech/evaluate.py "$MT_SYNTHETIC/labels.json" \
      "$D/$model-$mode.jsonl" "$mode" > "$D/$model-$mode.json"
  done
done
```

With a warm Cargo cache, add `--offline` to Cargo commands. The generated
`replay` folder contains `Call.wav`, `Mic.wav` and labels refined using the
first and last PCM sample exceeding 160 in absolute magnitude. These boundaries
are amplitude estimates. Each result includes estimated leading silence,
onset/end errors, decoded text and trigger counts. Exact matching ignores
punctuation and case. A separate opt-in test echoes the first synthetic
question on Mic 120 ms late, interrupts Call with a missing block, repeats the
question and flushes on Stop. This checks channel isolation and distinct IDs.
It does not demonstrate acoustic echo cancellation.

## Measurements

Apple M3 Max, macOS 15.7.7, Rust 1.100.1, CMake 3.31.10, whisper-rs 0.16.0
(whisper.cpp 1.8.3), CPU only, four decoding threads and one VAD thread.
Samantha at 170 words/min, 179.5 s per track, 5,744,044 bytes each. The two
Mic turns are at the end of the fixture. The benchmark submits 32 ms blocks
to a serial worker, Call first. It measures CPU time and RSS for the whole
process including model loading and both WAVs in memory. Replay time excludes
loading. The final latency is **simulated** from the measured work per packet
and the sound clock, including queued work, a 704 ms quiet gate and up to
96 ms of VAD batching. It covers all 28 Call finals. Search, rendering, real
device latency and application queue drops are outside this metric.

| Model | Input | Exact | Desired triggers | False | Call final median / p95 ms | Replay s | User + sys CPU s | Max RSS bytes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tiny.en | Call | 23/28 | 24/25 | 0 | 1142 / 1397 | 13.53 | 26.74 + 1.24 | 282591232 |
| tiny.en | Both | 24/30 | 24/25 | 0 | 1215 / 1426 | 27.63 | 33.38 + 2.09 | 280084480 |
| base.en | Call | 25/28 | 25/25 | 0 | 2411 / 7121 | 71.42 | 66.55 + 4.66 | 358694912 |
| base.en | Both | 27/30 | 25/25 | 0 | 2373 / 5648 | 74.33 | 72.81 + 5.42 | 330858496 |

All runs returned one event per included utterance. Absolute start/end errors
were 13/49 ms at the median and 40/70 ms at p95. Tiny misheard “Why use”
as “Y. Use”, missing the trigger in t14. Both models misheard “safe deploy”.
Base improved recognition but exceeded two seconds before search. CPU
contention varied substantially during these runs, especially the base
runs (one-minute system load above 60). These single measurements cannot
isolate the effect of model size. One tiny Mic decode took 3.53 s. Keep
the Stop deadline independent of the worker and test again on an idle Mac.

## Integration limits

Use one `Speech` per session on a worker thread. Supply consecutive mono
16 kHz i16 blocks and the timestamp of their first sample. Offsets up to
64 ms from the expected next block use sample time. Larger forward gaps
flush the old fragment and reset channel history. A sustained 25 s utterance
is forcibly split to bound memory. Drop the worker after a recognition
error. The session owns queue limits, cancellation, manual deduplication
and rejection of late responses. No-feature builds return an explicit
error at model load. Models are local trusted inputs, and the header check
only catches common configuration mistakes.


## English and Russian replay

Use the English tiny.en and Silero files above, plus
[multilingual tiny](https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin)
saved separately as `$D/multilingual.bin`. The multilingual model tested has
SHA-256 `be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21`.
Run the following after the setup and build above with both Samantha and
Milena installed.

```sh
export MT_MULTILINGUAL="$D/multilingual.bin" MT_BILINGUAL="$D/bilingual"
python3 experiments/speech/synthesize.py experiments/speech/bilingual.json "$MT_BILINGUAL"
cargo test --manifest-path crates/transcription/Cargo.toml --locked --release --features whisper --test bilingual -- --ignored
"$CARGO_TARGET_DIR/release/examples/speech-replay" "$MT_MULTILINGUAL" "$MT_SILERO" "$MT_BILINGUAL" both auto > "$D/auto.jsonl"
python3 experiments/speech/evaluate.py "$MT_BILINGUAL/labels.json" "$D/auto.jsonl" both
```

`Speech::load_language` accepts `en`, `ru`, or `auto`. The original
`Speech::load` still uses English. Both Auto and Russian check the model's
multilingual capability even when the file has been renamed. Auto runs
Whisper language detection on each utterance without translating the text.
A short or mixed utterance can be misclassified. Select a language manually
when reliable transcription of one language matters most.

One 17.5 s replay on the same Mac used Milena at 150 words/min on Call
and Mic and Samantha at 170 words/min on Call. Both multilingual models
emitted three finals in the expected scripts, two Call triggers and no Mic
trigger. Tiny correctly switched scripts but had zero exact transcripts. It
heard “нагрузки” as “на грустке” and “load” as “low”. Multilingual
[base](https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin)
(`60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe`)
matched English exactly but split “нагрузки” into “на грузки” both times.
The two estimated Call final delays were 1.63 and 2.04 s with tiny, 3.65
and 5.13 s with base under CPU contention. These three clips test switching
and query routing only. Evaluate transcription accuracy and latency separately
on a larger corpus before choosing a default model.
