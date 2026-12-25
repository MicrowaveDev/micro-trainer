# Offline search probe (#23, S2)

Run from this directory with Node 22, npm, stable Cargo, curl and shasum.
Use synthetic questions only. The first setup needs public npm, Cargo and
Hugging Face downloads. The pinned CPU build was tested on macOS arm64 with
Node 22.21.1. Use the default local Cargo target directory.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
bash setup.sh
```

Weights and tokenizer stay under ignored `.local/e5/` (~129 MiB total).
The probe checks SHA-256 for the model files and synthetic corpus and disables
remote model loading. After setup the following work offline in the same tree.

```sh
cargo build --release --offline --locked
npm test
node probe.mjs
node probe.mjs "How do you handle retries?"
node probe.mjs "Для чего нужна очередь сообщений между отправителем и обработчиком?"
```

The CLI prints up to three complete accepted cards per method. On refusal
it shows the nearest vector and hybrid questions and scores separately for
debugging. They are **not answers**. Each invocation rebuilds the in-memory
index and calibrates on dev. Manual mode skips test.

## Protocol

- Use all 52 cards from ../../contracts/cards.json. The Rust executable
  embeds the fixture at compile time and calls mt_memora_client::local_search
  with an empty tag. All methods exclude the blank answer practice/x0.
  Every returned card is checked against the fixture by document and block
  key with deep equality including answer, senior and example where present.
  Duplicate results, blank answers and more than three hits fail the run.
- Xenova/multilingual-e5-small q8 ONNX via Transformers.js, mean pooling,
  L2 normalization, 384 dimensions. Encode each card separately as
  `passage: <question> <answer>` and input as `query: <text>` in both languages.
  Exhaustive cosine search over 51 nonempty cards. Hybrid adds a fixed
  0.015 / one-based Rust rank to lexical hits, retaining every other score.
- Independent handwritten TSV rows contain group, expected document/block
  or '-' for refusal, and query. EN and RU paraphrases and simulated ASR
  errors cover four dev and eight disjoint test targets. Negatives include
  related questions requiring facts absent from the answers. No audio replay.
- Separately for vector and hybrid, scan 0.700 through 1.020 by 0.001 on dev
  only. Maximize top-1 rate on positives minus false-hit rate on negatives,
  breaking ties toward the highest cutoff. Apply the cutoff per candidate.
  Both chose 0.872. Rust keeps its native rules. Test is read after calibration.
- Top-1/3 count positives containing the gold key at rank one/within three.
  Misses include empty results and wrong lists. False hits count negative
  queries returning anything. Raw ranking before cutoff always returns three
  candidates, including on every negative. Use it for diagnosis only.
- Times are nearest-rank percentiles across 36 warm test queries, one pass,
  Apple M3 Max, two ONNX intra-op threads. Rust measures the release function
  only. Vector measures encoding, scoring and ranking. Hybrid sums shared
  encoding/scoring, Rust time and hybrid ranking. Excludes IPC, cutoff,
  validation, startup and printing. Model load plus indexing took 944 ms.

## Observed test results

[Full output](results.txt) includes dev, group counts, all failures, accepted
keys, highest scores and unfiltered candidates. Scores can vary by runtime.

| Method | Top-1 /24 | Top-3 /24 | Misses (empty) | False hits /12 | p50 / p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust | 8 | 8 | 16 (15) | 5 | 0.016 / 0.022 |
| Vector | 3 | 3 | 21 (21) | 2 | 2.947 / 4.832 |
| Hybrid | 6 | 6 | 18 (18) | 3 | 2.959 / 4.846 |
| Vector before cutoff | 19 | 21 | 3 (0) | 12 | same ranking |
| Hybrid before cutoff | 20 | 21 | 3 (0) | 12 | same ranking |

Warm search met 150 ms p95. Even unfiltered top-3 reached only 87.5%,
below 90%. Both raw rankings found 5/8 RU first and 6/8 within three.
The cutoff rejected every RU positive. Accepted EN top-3 was 1/8 for each
method and simulated ASR was 7/8 Rust, 2/8 vector and 5/8 hybrid.
All three returned a monitoring guideline for yesterday's actual Orbit p99.
Hybrid promoted compression on a compaction question whose card was blank.

This sample does not support automatic answering. Similarity alone often
misses whether the requested fact is present. The small dev set, repeated
practice templates and synthetic errors limit generalization. A future
calibration study needs more diverse negatives and fresh held-out questions.
No live Memora comparison, application integration or end-to-end timing.
