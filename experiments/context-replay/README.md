# Context in native Live replay

This macOS debug experiment implements the [comparison plan](../../docs/contextual-replay.md). It starts a real Tauri window and plays two mono PCM16, 16 kHz WAV files at 1×. Keep Follow live on and leave the reader alone. No device input, translation, server, GPT or network access is needed. Use a disposable environment with trusted local code and weights. Run only on authorized inputs in a private, unsynced folder outside Git. **The window displays answers and the output contains transcripts, answers and audio.** Do not share logs or capture the screen.

## Build and smoke test

From the repository root with populated caches, CMake, Clang and Python 3.11+ available, run

```sh
npm ci --offline
npm run build
cargo build --offline --locked --manifest-path src-tauri/Cargo.toml --features whisper,custom-protocol
cargo test --offline --locked --manifest-path src-tauri/Cargo.toml --features whisper,custom-protocol
APP="${CARGO_TARGET_DIR:-src-tauri/target}/debug/micro-trainer"
EXP=experiments/context-replay
python3 -B "$EXP/test_run.py"
umask 077
offline() {
  sandbox-exec -p '(version 1)(allow default)(deny network*)' "$@"
}
offline python3 -B "$EXP/smoke.py" "$APP" "$WHISPER" "$SILERO"
```

Use absolute paths to local English-capable Whisper and Silero files. The smoke test needs the installed Samantha voice. It scripts the selector only. Whisper, the WAV clock and the WebView are real. It expects one display, a stale reply, a skip, an unanswered request and a late reply. The script removes its temporary synthetic archive.

## Prepare a local selector

Set MEMORA to a disposable copy of the Rust micro-memora crate exporting E5::load, Index::build and Index::search with serde_json as a dev dependency. Use a compatible local ONNX Runtime library at RUNTIME/ort.dylib and multilingual E5 small under RUNTIME/e5 with tokenizer.json and onnx/model_quantized.onnx. The streaming example builds one index per run. It passes the question, a space and the answer as the document and sends raw incoming text as the query. The crate adds the passage and query prefixes exactly once.

```sh
mkdir -p "$MEMORA/examples"
cp "$EXP/stream.rs" "$MEMORA/examples/stream.rs"
cargo build --offline --locked --release --example stream --manifest-path "$MEMORA/Cargo.toml"
STREAM="${CARGO_TARGET_DIR:-$MEMORA/target}/release/examples/stream"
```

Set PY to a Python interpreter with mlx-lm and MODEL to a private directory with a local Qwen2.5 3B Instruct 4-bit MLX model in model/ and a trusted llm.py. The runner imports that module once and warms it before launching Tauri. A minimal adapter follows.

```python
from pathlib import Path
from mlx_lm import load, generate as infer
from mlx_lm.sample_utils import make_sampler

model, tokenizer = load(str(Path(__file__).parent / "model"),
                        tokenizer_config={"trust_remote_code": False})

def generate(prompt, max_tokens=8):
    text = tokenizer.apply_chat_template([dict(role="user", content=prompt)],
                                         tokenize=False, add_generation_prompt=True)
    return infer(model, tokenizer, prompt=text, sampler=make_sampler(temp=0.0),
                 max_tokens=max_tokens, verbose=False).strip()
```

## Run one comparison

Prepare FIXTURE with permissions 0700, replay/Call.wav and replay/Mic.wav cut to the same interval, whisper.bin, silero.bin and cards.json. Use the [local card schema](../../contracts/cards.json) with unique documentKey and blockKey pairs, tags, nonempty questions and answers. For a synthetic comparison use the first eight sample cards and two equal-length speech tracks. Keep references out of the input. The runner assumes English recognition. Set paths in the shell and run under the network restriction above. A fresh folder is required for each comparison.

```sh
export HF_HUB_OFFLINE=1 TRANSFORMERS_OFFLINE=1 HF_HUB_DISABLE_TELEMETRY=1
for mode in A B C; do
  offline "$PY" -B "$EXP/run.py" "$mode" "$APP" "$FIXTURE" "$RUNTIME" "$MODEL" "$STREAM" \
    >"$FIXTURE/$mode.log" 2>&1 || break
done
```

A uses unchanged import routing and local ranking. B and C evaluate every live Call fragment including revisions and requests missed by should_query. Mic never starts a lookup. Each request snapshots available history before queueing. C includes at most six prior, non-overlapping turns of both roles, keeping the latest available revision and excluding the current turn. B uses an empty history. Both pass the same ordered five question/answer pairs to the same greedy selector. No history enters retrieval. Check identical transcripts and candidate order per turn and revision after playback before attributing differences to context.

Only an exact number 1–5 publishes a single result. WAIT, SKIP, malformed decisions and pending work leave the reader unchanged. A new Call supersedes pending work. Stop or a two-second deadline prevents late publication. The one-second selector quality target is separate. A queue of four bounds waiting work. Overload is logged. Startup allows 120 seconds for selector initialization and the native watchdog allows track duration plus 45 seconds. The session thread never waits for inference.

## Evidence

Each mode writes config.json with input hashes (including the Qwen weights, configuration, tokenizer and adapter for B/C), events.jsonl with monotonic milliseconds from playback start, selector.jsonl with model decisions and native.log with accepted displays, final results and the saved archive path under runs/. The runner supplies private stdin/stdout pipes only for the explicit debug modes. Never stream their output to a terminal.

Join by turnId and revision. Keep every shown event at control receipt, including repeats. Compare with the last available revision at that time. The existing native log records the later validated event. The probe activates the replay window. A view event samples the reader on a transition or document visibility change. It can reveal a blank state, but it does not count as a display. For a confirmed display require shown with the current revision, visible, firstLine and following all true. Two animation frames and line geometry estimate visibility. They cannot rule out occlusion or prove what a person read. The runner checks the saved archive paths and PCM of both tracks, rejects missing telemetry, and fails when selector shows receive no display acknowledgement at all. Inspect individual unmatched decisions even on success. Treat expired followed by stale as one failed request. Distinguish invalid output, overload, stop, timeout and supersession from intentional abstention. Inspect late finalization separately. Score only after all decisions, against independently checked question ends and candidate speech starts. Report misses, incorrect or disruptive changes and latency distributions even when the pilot fails.
