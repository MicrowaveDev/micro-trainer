# Grounded drafts · offline retrieval

Run from the product root. The synthetic checks need only Python 3.

```sh
python3 -B experiments/grounded-drafts/test_study.py
```

For local inference use macOS arm64 with the desktop Rust dependencies already cached, CMake, Git, tar and the trusted local E5 pack. Use a fresh private directory (mode 700) outside Git for each run. Prepare two UTF-8 JSON arrays there.

- `cards.json` contains 33 approved cards in snapshot order with integer `id` 1 through 33, `question` and `answer`.
- `cases.json` contains 24 unique string IDs (`id`), new questions (`question`), `kind`, original IDs (`sources`) and expected statements (`facts`). Use six direct cases with one source each, nine composite cases with two each and nine negative cases with both lists empty. Reserve distinct sources across supported cases. Review evidence and missing details before running.

```sh
python3 -B experiments/grounded-drafts/study.py "$STUDY" --rank "$PACK"
python3 -B experiments/grounded-drafts/study.py "$STUDY"
```

The first command freezes input hashes, exports committed desktop sources from HEAD to a private build directory and appends an ignored test there. Record HEAD and the harness revision with the run. The test uses the app's pack verification, tokenizer and E5 index in a single offline Cargo test process. It saves rankings and timings, then the runner records output hashes after successful teardown. The second command checks hashes and recomputes aggregate metrics without inference. Keep the whole directory private.

For each query, `ranks.json` gives the original IDs in descending similarity order, ties in snapshot order. Request position 1 maps to element 0. Use `title` for selection and a fresh mapping from `full` for drafting. Each list has ten distinct IDs. Both rankings run for every case for paired measurement. Neither ranking authorizes a request.

Complete recall requires every expected source in the ten. Negative cases only contribute timing. Load includes pack verification. Index builds and individual query embedding plus search are measured separately in microseconds, title first then full, without an extra warm-up. Report the sample median and nearest-rank p95. These desktop test timings exclude transport, generation and display. See the [study protocol](../../docs/suggestions-rag.md) for the separate review of answers and abstentions.
