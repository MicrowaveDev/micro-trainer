# Live B1 · Resolving Memora results

[#30](https://github.com/MicrowaveDev/micro-trainer/issues/30) · Implementation and synthetic verification based on e2f9206. Review was pending when this report was written.

## Decision

We kept the overlap threshold of 36 and the tag preference for relevance ties. Removing the threshold on [fixed responses](../crates/memora-client/src/replay.rs) recovered two paraphrases but added two false suggestions. Questions about queue cost and guaranteed latency need information missing from answers about the purpose of queues and monitoring. The short question about cost still passes the current threshold.

| Method on the same 10 responses | Top 1 | Top 3 | Misses out of 6 | False matches on 4 negatives | Empty results eligible for GPT |
|---|---:|---:|---:|---:|---:|
| Previous selection and B1 | 4/6 | 4/6 | 2 | 1 | 5 |
| Server order without a threshold | 5/6 | 6/6 | 0 | 3 | 1 |

Both methods check the result type, key pair, uniqueness and availability of a complete, nonempty answer in the library. Two cases differed only in the selected tag. Fixed snippets simulated server order. These figures do not measure real embedding quality.

On a separate set of eight responses, the previous algorithm would have allowed six GPT calls. B1 allowed one. Two mixed responses each retained one usable card. Five returned `Unresolved`, including project-only results, an empty answer alone, stale keys and a missing key pair alongside a filtered candidate. The last case, an empty `snippets` array, still counted as a successful search. If every result resolves and no keys are missing, rejection on relevance grounds still permits GPT. These counts assume fallback permission and a current turn. No requests went to GPT.

`Unresolved` reports an error for the current search and allows the next query. A network failure still disables search for the rest of the session. More than three snippets yield `Invalid`. Library availability is determined at load time. An empty library is valid. Without a snapshot version, a text change under unchanged keys goes undetected.

## Enable and roll back

By default the request contains only `query`. For a server with verified support for [Memora #8](https://github.com/MicrowaveDev/memora/pull/8), set `MT_MEMORA_ANSWERED_ORIGIN=https://memora.example` in the app process environment. Substitute the exact HTTPS origin without a path or trailing slash. Restart and reconnect. Only an exact match at sign-in enables `type=questions_answers` and `answeredOnly=true`. Company tag transmission depends separately on B3 support. The client sends no probe and does not retry on rejection. To roll back, remove the variable and restart the app.

## Verification

Run from the Micro Trainer root with the [isolated experiment dependencies](../experiments/search/README.md) and a local Memora Git repository containing all three revisions.

```sh
for manifest in crates/memora-client/Cargo.toml src-tauri/Cargo.toml; do
  cargo fmt --manifest-path "$manifest" -- --check
  cargo test --locked --manifest-path "$manifest"
done
bash experiments/search/run.sh ../microwave-hub/memora
MT_SEARCH_REPLAY=filtered bash experiments/search/run.sh ../microwave-hub/memora
MT_SEARCH_REPLAY=prepared bash experiments/search/run.sh ../microwave-hub/memora
```

All 10 Rust client tests and 16 app tests passed. The separate Ollama experiment was skipped. Formatting passed. The comparison used temporary PostgreSQL, local hash-based embeddings, 52 cards without additional styles and reference text. The proxy checked request bodies and counts on e34f9db with an origin mismatch and on 6847a1d with the filter enabled. Each run made 25 queries, with 20/20 correct at both top 1 and top 3 and 0/5 false matches.

A separate check sent two fixed requests directly to the test server at 6847a1d. Without the filter the top three were two projects and an unanswered question. With the filter the fourth block, which had an answer, came first. Collisions in the local vectorizer could admit other cards.

The experiment used no live deployments, paid services, speech, devices or translations.

## B3 · Company and styles

On successful sign-in, [Memora #10](https://github.com/MicrowaveDev/memora/pull/10) advertises support through `Memora-Search-Features: preferredTags`. In Memora search mode, after the user accepts the Terms of Use and explicitly starts the session, the client adds the selected `company:` tag to search requests. Changing the source or tag alone does not start a search. The client omits the tag for All topics, other topics, browse mode or a missing header.

Three modes used 52 synthetic cards and 25 queries each. Every mode returned the correct first answer in 20/20 cases with 0/5 false matches. Three additional HTTPS requests per mode covered All topics, a company and an ordinary topic. The proxy saw `preferredTags` only on 621604e with a company selected. Reimporting the same library on 621604e preserved the styles without changing the revision. This was a protocol check using a local vectorizer.
