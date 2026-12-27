# Answer retrieval in Micro Trainer and running Memora locally

December 25, 2026 · Research for [issue #1](https://github.com/MicrowaveDev/micro-trainer/issues/1) · Micro Trainer `2fd1981`, Memora `e34f9db` (included in `8d2a7cf`).

**Recommendation.** Keep Memora as an optional knowledge source and evaluate embedded hybrid retrieval in Micro Trainer. Start with the second filtering step on the client. It can discard even a correct server result before the reader sees it. Quality parity between local and server search remains unproven.

## How a question reaches the reader

1. In Sample library or Local JSON mode the [client](../crates/memora-client/src/lib.rs#L289-L377) compares the query with question titles. It discards common English words, takes the first four characters of each remaining word and compares the sets of prefixes. An answered card passes on an exact match or an overlap coefficient of at least 36%. The tag breaks ties after text scoring. Search returns at most three cards.
2. In Memora Search mode the [server combines vector and text candidates](https://github.com/MicrowaveDev/memora/blob/e34f9db/src/modules/memories/memory-search.service.ts), ranks them, [applies a similarity threshold and returns up to three snippets](https://github.com/MicrowaveDev/memora/blob/e34f9db/src/modules/materials/materials.service.ts#L139-L162). The client resolves document and block keys against the loaded library, drops unsuitable types and reapplies the same lexical threshold. Browse only allows browsing without automatic search.
3. A question can therefore pass semantic retrieval and still produce an empty result. If GPT fallback is enabled, this can trigger an unnecessary paid request. Direct GPT in [PR #21](https://github.com/MicrowaveDev/micro-trainer/pull/21) bypasses retrieval and falls outside this comparison.

## Controlled experiment

We used [52 synthetic cards](../contracts/cards.json). For eight cards, b0–b7, we tried the original title and two new formulations without a company filter. We also passed `resolve` a simulated Memora response containing only the known correct card. This isolated client-side losses. The run used no live server, personal data or paid API.

| Queries | Correct first | Correct in top three | Empty local results | Correct simulated answer retained by client |
|---|---:|---:|---:|---:|
| Original titles | 8/8 | 8/8 | 0/8 | 8/8 |
| Close variants | 8/8 | 8/8 | 0/8 | 8/8 |
| Paraphrases using different terms | 0/8 | 0/8 | 8/8 | 0/8 |

For the card *What is a cache?*, the query *What is caching?* worked. *Why keep frequently used results in memory?* produced an empty result even with the correct candidate supplied. We chose the hard cases to expose this weakness. Some have several plausible answers. These 24 queries cannot establish average interview accuracy or the false-answer rate on unknown questions.

## Earlier measurements

| Separate experiment | Target source in top three | False matches | Median | p95 |
|---|---:|---:|---:|---:|
| [Memora with external embeddings](https://github.com/MicrowaveDev/memora/blob/e34f9db/docs/materials-library-progress.md#L68-L74) via SSH tunnel | 10/12 | 0/8 | 453 ms | 690 ms |
| Local HTTP prototype for Pika, PostgreSQL and lexical search, 98 blocks | 10/12 | 0/8 | 6.69 ms | 9.39 ms |

The second row comes from `docs/materials-library-progress.md` on the local experimental Memora branch `codex/local-materials-search`, commit `f0fbc84`. It used a separate algorithm. The queries, routes and measurement conditions differed, so the matching hit rates cannot establish equal quality. Retrieval latency excludes other stages between audio and answer. The [Micro Trainer experiment](../experiments/search/README.md) simulated embeddings with word prefixes. It checked integration and provides no evidence about the quality of a real semantic model.

## Should the app bundle Memora?

| Option | Benefit | Limitation |
|---|---|---|
| SQLite FTS5 lexical index | Offline exact-term search and simple import | No guarantee of a semantic match |
| Local Memora server | Reuse the API and server ranking | Separate process, PostgreSQL with pgvector, Prisma, migrations, HTTPS and credentials |
| Embedded hybrid search | Lexical and semantic retrieval without a server after indexing | Need to measure quality, memory use and local model startup time |

At the time of this review, [GitHub Releases](https://github.com/MicrowaveDev/memora/releases) offered no prebuilt package. [Compose](https://github.com/MicrowaveDev/memora/blob/e34f9db/compose.materials.yml) builds the service locally. The [default provider](https://github.com/MicrowaveDev/memora/blob/e34f9db/src/modules/embeddings/openai-embedding.provider.ts) sends text to OpenAI for embedding. Running the server locally alone does not provide offline operation. Replacing the model requires a compatible vector schema, reindexing and threshold calibration.

## Proposed sequence

1. **Separate server results from local ranking.** Check type, both keys, duplicates and the presence of an answer. Compare preserving the order of relevant server results with the current second cutoff. Count false answers and unnecessary GPT calls separately.
2. **Sync Memora → Micro Trainer.** Store Memora and imported data as separate sources in SQLite. Check for updates at startup and on demand. Publish a completely downloaded version in a single transaction. Retain the last working snapshot on failure and pin a version for the interview. Reliable deletion requires a consistent snapshot or library revision. Card counts alone are insufficient. Allow users to delete the local copy.
3. **Compare local models.** Start with multilingual-e5-small and paraphrase-multilingual-MiniLM-L12-v2. Add BGE-M3 if resources allow. Check licenses and target OS availability before distribution. Index only changed cards, store the model version and rebuild when it changes. Queries and cards must use compatible embeddings. Test Russian questions against an English library separately.
4. **Use one evaluation set.** Prepare at least 100 queries with acceptable answers and abstentions labeled in advance. Include paraphrases, recognition errors, similar questions from different companies and questions without answers. Keep threshold tuning separate from final evaluation. Compare current local search, raw Memora results, client-processed results and hybrid search on a single library snapshot.
5. **Decide from measurements.** Track top-1 and top-3 hits, false-answer and abstention rates, and median and p95 latency for both cold and warm search. Preliminary warm local targets are ≥90% top-3 hits on relevant queries and p95 ≤150 ms with no increase in false answers relative to the server. These targets await verification. Keep server search available until the comparison is complete.

## Reproduction

Run this block in Bash from the Micro Trainer root with Rust and cached Cargo dependencies. It adds a diagnostic test only to a temporary copy. To check a different revision, replace `2fd1981` while keeping the original card set and compatible interfaces. The test prints measurements so better results will not fail the check.

```bash
set -euo pipefail
tmp=$(mktemp -d)
git archive 2fd1981 crates/memora-client contracts/cards.json | tar -xf - -C "$tmp"
cd "$tmp/crates/memora-client"
cat >> src/lib.rs <<'RUST'

#[test]
fn probe_retrieval() {
    let cards: Vec<Card> = serde_json::from_str(include_str!("../../../contracts/cards.json")).unwrap();
    assert_eq!(cards.len(), 52);
    let cases = [
        ["What is caching?", "Why keep frequently used results in memory?"],
        ["How do you retry failed requests?", "What would you do if a temporary failure interrupted a payment request?"],
        ["What does an index do in a database?", "How could we speed up SQL lookups without scanning every row?"],
        ["What is a load balancer?", "How would you distribute traffic across multiple servers?"],
        ["How can you make deployments safer?", "How would you roll out a release with minimal risk?"],
        ["What does a message queue do?", "How can producers and consumers exchange work asynchronously?"],
        ["How do you measure latency?", "How would you track slow response times?"],
        ["Explain race conditions.", "What happens when two threads update the same value concurrently?"],
    ];
    for group in 0..3 {
        let mut counts = [0usize; 4];
        for (i, variants) in cases.iter().enumerate() {
            let card = &cards[i];
            assert_eq!(card.block_key, format!("b{i}"));
            let q = if group == 0 { card.question.as_str() } else { variants[group - 1] };
            let local = local_search(q, "", &cards);
            let reply = serde_json::from_value(serde_json::json!({"snippets": [{
                "type": "questions_answers", "documentKey": card.document_key, "blockKey": card.block_key
            }]})).unwrap();
            let kept = resolve(q, "", &cards, reply).unwrap();
            let correct = |c: &Card| c.document_key == card.document_key && c.block_key == card.block_key;
            counts[0] += local.first().is_some_and(correct) as usize;
            counts[1] += local.iter().any(correct) as usize;
            counts[2] += local.is_empty() as usize;
            counts[3] += kept.iter().any(correct) as usize;
        }
        println!("group {group} top1/top3/empty/kept {counts:?}");
    }
}
RUST
cargo test --offline --locked --lib probe_retrieval -- --nocapture
```
