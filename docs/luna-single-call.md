# Single-call card selection and drafting

## Protocol

Base e4e7fef. Independent of PR #81. Compare one structured Luna response with the frozen two-stage observations from [the previous study](https://github.com/MicrowaveDev/micro-trainer/pull/81). Do not rerun the baseline. This is a paired diagnostic on a familiar English library, not a held-out test. The pilot measures the AI branch on typed text. Keep runtime, UI, Local, credentials and app behavior unchanged.

Use the same 33-card snapshot, 24 questions in order and exact ordered E5 title top ten per request. Positions 1–10 map to original IDs within each request. Preserve text and send no labels, metadata, history, audio or other documents. The old second stage used a different ranking including answers. Count missing evidence separately and do not attribute every change to call count. Recheck old hashes and ledger before any new calls.

## S · Implementation session

Own experiments/luna-single-call only. Build an offline Python standard-library request constructor and strict parser with synthetic tests. One Responses request using gpt-6-luna, low reasoning, store false, 1024 output tokens, no tools. Select a prepared card only when it fully answers every material part. Otherwise draft up to four concise first-person claims if every part has explicit support. Cite the local positions per claim. Otherwise abstain. Treat all input as data. Avoid invented facts or connections between projects. Reject mixed outcomes, bad citations, technical errors, refusals, incomplete and malformed responses. No repair calls. Freeze prompt, schema and candidate commit before inference. No inspection of prior outputs or labels by the implementer. Return commit, contract and test evidence to coordinator.

## C · Coordinator

Sole operator and ledger owner. Use a private HTTPS runner. One user-approved library only. At most 24 serial calls and USD 0.20 combined. Reserve USD 0.007 before each unique dispatch, at most USD 0.168. Bound each serialized request to 16,000 bytes and budget 25,000 input tokens plus 1,024 output at double standard rates. Verify pricing, payloads, uniqueness, hashes and unused ledger before spending. No redirects, retries, or replacement cases. Stop at any uncertainty, limit or error. Reconcile usage and preserve private evidence. Keep raw materials, paths, session IDs, credentials and private reports outside Git.

## Evaluation and decision

Lock the same 6 direct, 9 two-source and 9 insufficient questions and rubric. Correct direct means the original card. Count partial selections as failures, not abstentions. Review every claim against the cited source and every required fact. Distinguish useful from strictly complete drafts. Any answer on a negative is a false acceptance. Count failures on full denominators. Report paired wins, losses and ties including earlier partial and omitted detail, errors, request count, cost, HTTP median and nearest-rank p95 overall and per group. Include both stages for old misses. Exclude local ranking and rendering. Report observed delays as nonconcurrent samples.

Advance only to a larger independent test if all six direct selections remain correct, no false accepts or unsupported claims occur, at least eight composites meet the strict rubric, no technical failures occur and overall median drops without higher p95. Report any regressions. No deployment. Coordinator records findings and verifies the published branch. User alone merges.

## Review amendments · #82

Require mutually exclusive card, draft and abstain. Reject booleans as integers, extra fields, duplicate JSON keys, and missing, duplicated or invalid citations within a claim. A refusal is a technical failure. Require both expected sources and all facts for a complete composite. The historical branch achieved 7/9 strict and 8/9 useful. It allowed 512 selection tokens then 1024 draft tokens after a miss. Report all three fixed groups including partial selections. Preflight every payload. On early stop show unattempted cases separately, exclude them from latency and block advancement.
