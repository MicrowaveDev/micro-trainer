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

## Interview v1

Use one [UTF-8 JSON object](interviews/2024-02-29-demo.json) per preparation,
at most 1 MiB. No extra or repeated keys. The required integer version is 1.
The permanent document id matches the filename without .json and consists of
a calendar date YYYY-MM-DD, a hyphen and a slug. Use preparation date, or
document a review date privately when unknown. Slugs are 1–160 ASCII letters,
digits, underscores or hyphens starting with a letter or digit. Company, role
and language are required slugs or explicit null when unknown (use en, ru,
or mul for mixed content). Keep the bank in a separate folder.

Keep 1–1024 ordered questions. Each has a permanent slug id unique within
the document (never renumber on reorder), question text, answer text or
explicit null, and tags (0–5 distinct topic slugs, excluding company, role
and interview prefixes followed by a hyphen or underscore, case insensitive).
At most 512 distinct topics. Text is nonblank, trimmed, without NUL. Only
answered items may include optional senior and example text. For an ordinary
or Simple answer use answer. Do not embed private notes, research, prompts
for the interviewer, provenance or approvals. These stay in original sources.

Map ids to document_key and block_key. Preserve text and variant fields.
Prepend known company: and role: tags then interview:id to each card's topics.
Language is for authoring/search. Pending questions remain searchable in the
CLI but produce no cards or discovery topics. A completely pending document
cannot be selected. See [rejected objects](interviews/invalid.json).
