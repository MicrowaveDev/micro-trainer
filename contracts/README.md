# Replay v1

The 52 cards are fictional. Index pairs by (documentKey, blockKey). The 30 isolated turns use unique block keys for scoring. Cases 1–8 are exact, 9–16 paraphrases, 17–20 follow-up, hesitation, spelling and interruption, 21–25 abstentions and 26–30 negative triggers. Case 17 deliberately conflicts with the selected tag. Boundaries are scripted speech slots, not measured phoneme times. Use mono signed PCM16 at 16000 Hz per channel and count milliseconds from a common monotonic start. A replay tone marks activity only. Injecting the reference text tests downstream behaviour separately from ASR.

Report OS, model, input mode, sessionId, sequence, elapsedMs, channel, turnId, revision, segment end, recognition, search and paint times where measured. Count top one, top three, false answers, duplicate or unwanted calls and misses separately. Include CPU, peak RSS and archive bytes. Leave unobserved metrics explicitly unavailable.

## Knowledge pack v1

An optional pack supplies background facts for drafts only. The [experimental desktop reader](../README.md#experimental-knowledge-pack) accepts a single regular file or a folder of up to 32 visible JSON files, with 16 MiB and 500 unique facts in total. Keep them separate from cards and replay cases.

Use one UTF-8 JSON object following the [draft-07 schema](knowledge-pack.schema.json) and [fictional example](knowledge-pack.example.json). Only the listed fields are allowed. Strings must contain a non-whitespace character. Lengths count Unicode code points.

- Set `version` to the number 1. Give the pack a `name` (up to 120 characters) and an `evidence` array of 1–500 entries.
- Give each entry an `id` (64 characters maximum), searchable `title` (200) and attributed `text` (4,000). Optional `tags` may contain up to 16 strings of up to 64 characters each.
- Compare decoded IDs exactly, case sensitively, across the pack. Reject repeats even when the text differs. JSON Schema's `uniqueItems` compares whole entries and cannot enforce this rule.

Review every field for private content. Keep facts self-contained. Exclude commands, external references, local paths and permissions. Name who did what, distinguishing team outcomes from individual actions. Reviewing results does not imply submitting inputs. Approval for one destination grants no access elsewhere. Validation cannot verify attribution, privacy or consent.

### Offline validation

From the repository root, use Node.js 22 with Ajv available locally (tested with 6.12.6). For a separate install, set `NODE_PATH` to the directory containing the `ajv` package. No app installation is needed.

If Ajv is missing, this optional setup uses a temporary directory and requires an npm cache containing Ajv and its dependencies. Run in the same shell as the checks. On a connected setup machine, omit `--offline` to populate the cache.

```sh
validator_dir="$(mktemp -d)"
npm install --offline --prefix "$validator_dir" --ignore-scripts --no-audit --no-fund ajv@6.12.6
export NODE_PATH="$validator_dir/node_modules"
```

Run both checks offline.

```sh
node --test contracts/knowledge-pack.test.cjs
node contracts/check-knowledge-pack.cjs contracts/knowledge-pack.example.json
```

Replace the example path with your file. The checker exits nonzero on invalid encoding, JSON, schema or duplicate IDs.
