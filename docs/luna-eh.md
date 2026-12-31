# Match and Draft strategies

## T1 · Coordinator and plan review

Base main 3da9c73 after [B–D](luna-bcd.md). Keep the 24 known typed cases, fixed gold and ranking snapshots. No new retrieval, live devices, historical calls, production integration, registry or UI. Determine whether splitting selection and drafting adds useful complete answers, or just cost and conflicting suggestions. Freeze before spending.

- E Joint uses C full-text top ten. One typed request can choose a prepared answer, draft from explicit evidence or abstain. Mark each item prepared or evidence. Never allow report IDs as prepared selections.
- Match only selects one complete interview card or abstains. Use the existing interview title top ten, with no bank or reports. Draft only composes from C full-text top ten or abstains. Same typed items, grounding rules and budget as E. Keep every claim tied to actual request positions. Do not feed one result to another.
- G sends Match and Draft concurrently. Measure actual wall time to both. Keep Match as default if valid, otherwise Draft. Report additional useful alternatives, disagreement and incomplete or wrong suggestions on either path. No oracle selection for primary metrics.
- F replays Match followed by Draft only on explicit abstention. H replays Match with optional Draft. Model no clicks, clicks only on abstention and all clicks. Delay from user action is unknown. Show per-strategy cost and estimated latency, separating simulated and measured results. Never auto-fallback from a technical failure. Alternate E first and G first by question.

## T2 · Coordinator only

One operator, one exclusive ledger. Owner approved these 24 questions with up to ten selected interview, approved bank or reviewed C fragments per request. At most 72 unique calls and USD 0.20, no retries, redirects, audio, other interviews or full documents. Verify hashes, eligibility, wire scope and distinctness. gpt-6-luna, low reasoning, no tools, store false, 1024 output tokens. Reserve both before dispatch of a pair, include cache writes, reconcile both before next group. Stop on transport, usage, budget or ambiguous delivery errors. Do not publish private assets.

## T3 · New Astra Medium session

Private offline evaluation only. Check frozen inputs and rankings, build one small replay scorer using the existing evidence mappings. No credentials, ledger writes, external calls or changes to product repositories. Inspect each returned answer, claim and citation against the actual supplied fragments. Reuse earlier check conventions and synthetic tests. Return a per-case private assessment, disagreements, marginal value, timing assumptions and aggregate findings. Coordinator independently verifies T3.

## T4 · Decision and handoff

For each strategy report complete supported and displayable answers /18, exact control selections /6 and explicit valid abstentions /6. Require the frozen facts, including the mechanism in M1 and both checks in M3. Do not credit partial claims, fabricated ownership, unsupported assertions, invalid citations or raw report choices. Track source presence, false abstention, incomplete answers and technical failure separately. Distinguish correction of a false premise from inventing facts. Compare with B–D as historical observations only. Prefer the least complex approach that preserves all six controls and six abstentions and improves ready answers. If none meets both gates, do not recommend rollout. Coordinator documents aggregate results here and links docs/plan.md, keeps private logs locally and opens a documentation PR only.

### Review decisions before execution

Compare whole strategies. Match has a different pool and ranking. Break out paired gains and losses where both inputs contain all required facts. For F and G a structurally valid Match selection stays primary even if wrong. Only explicit Match abstention allows Draft to take over. Measure G to primary and to both, counting unsafe alternatives even behind correct cards. H availability says nothing about actual user choices. Enforce source type and permitted positions after parsing. A mode violation is technical. Model F/H waits using the observed concurrent call durations.
