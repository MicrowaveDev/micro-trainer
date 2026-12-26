# Offline interview evaluation (Unix)

Build from the repository root with a populated Cargo cache and native whisper.cpp prerequisites (including CMake).

```sh
cargo build --offline --locked --manifest-path crates/interview-eval/Cargo.toml --features whisper
EVAL="$PWD/crates/interview-eval/target/debug/interview-eval"
```

Only process authorized inputs. Use an isolated, unsynced case directory outside Git with outbound traffic blocked. Run from inside it. Use mode 0700 on the directory and 0600 on regular files. No symlinks or hard links. Do not copy reports into support requests.

```sh
"$EVAL" run --case . --input transcript --engine local
"$EVAL" run --case . --input questions --engine local
"$EVAL" run --case . --input audio --engine local
```

Use case.json with explicit role mapping. Omit labels if unavailable. Only audio needs the last four fields. Use verified absolute local model paths without symlinks. All data names are single filenames inside the case.

```json
{"authorized":true,"roles":{"Host":"Call","Guest":"Mic"},"language":"auto","tag":"","library":"library.json","transcript":"interview.md","labels":"labels.jsonl","call":"Call.wav","mic":"Mic.wav","whisper":"/models/whisper.bin","silero":"/models/silero.bin"}
```

Language is auto, en or ru. Empty tag selects all topics. Library is a JSON array of Card with documentKey, blockKey, question, answer (Simple), tags and optional senior and example. Markdown dialogue lines look like **00:15 · Host** — What is a cache? Use elapsed minutes (two or more digits) and two-digit seconds. Number accepted dialogue turns from 1, including Mic.

Optional labels.jsonl has one object per line. Only id, text and startMs are mandatory. channel defaults to Call. Set turn (one-based dialogue ordinal) for transcript alignment and verified endMs for audio alignment. Additional fields are preserved for review.

```json
{"id":"q1","text":"What is a cache?","startMs":15000,"endMs":18000,"channel":"Call","turn":1,"class":"full","acceptable":[{"documentKey":"d","blockKey":"b"}]}
```

## Results and limitations

Run one mode at a time. Use equal-length, time-aligned mono PCM16 tracks at 16 kHz, preserving silence. Check roles, permission, offsets, gaps, bleed and exclusions independently. Audio streams Call then Mic in 40 ms frames, flushes the last partial frame and drains Speech synchronously. It runs accelerated and retrieves after decoding. There is no 1× simulation, hardware, concurrent queue or UI latency measurement. Native output is suppressed once model loading starts. Check the process exit code. Use an external runtime limit for unattended native runs.

Each successful run atomically renames a fresh runs/<id>.partial directory. Disregard partial directories. The owner controls retention. Keep the case exclusively owned, static during processing, outside version control and cloud sync. Model files also need to be outside Git. The tool checks permissions and paths. It cannot verify consent, sync settings, model provenance or firewall policy. Record snapshot date, provenance and exclusions privately with the case. Use OS isolation to deny network and restrict writes.

- manifest.json stores mode, settings, counts, input and model SHA-256 fingerprints and audio timings.
- events.jsonl preserves every turn and revision. Inspect status, superseded, language, searchText, searchUs, coreUs, first, simulated shown selection and top3. A later revision supersedes an earlier decision without claiming to have cancelled a completed search. Internal candidate scores are unavailable. The original answer is the first Simple text. Optional styles remain on the card.
- questions.jsonl preserves labels and pairs each with at most one final event. Prepared questions bypass automatic detection on Call only. Supply only prepared requests in that mode. Transcript alignment uses channel and turn ordinal. Audio requires matching channel, overlapping intervals and the closest verified end within 2 seconds. approxEndMs is ignored. Review competing or shared turns manually. Missing labels leave the file empty.
- report.md summarizes decisions and shows both reference rows and all events. Inspect JSON for full details. No semantic, correctness or timely-answer verdict is inferred from keys. Markdown start times never imply end times.

The CLI shares should_query, language routing and local_search with Live. Cyrillic queries produce translation_error before search because no translator is enabled. Connected Memora, GPT, downloads, devices and archival are outside this baseline. The Unix tests use invented data only. The macOS sandbox test denies network and writes outside the temporary case.

```sh
cargo test --locked --offline --manifest-path crates/interview-eval/Cargo.toml --features whisper
```
