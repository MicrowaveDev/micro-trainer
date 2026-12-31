# A simpler response with typed sources

## Protocol

Base main c0b7bfb. Compare the saved B arm in [the source-type study](https://github.com/MicrowaveDev/micro-trainer/pull/117) with a new response shape. Preserve original questions, ordered E5 inputs, source labels, revised policy, model, reasoning effort and output limit. Keep the 21 sufficient contexts, three incomplete and six unsupported challenges. No retrieval rerun, substitution, product changes or private data in Git.

1. Coordinator verifies the prior ledger, inputs, contract and source identities. Reuse [the offline V2 contract](../experiments/luna-single-call/contract_v2.py). Keep the existing source policy and revision suffixes. Only replace format-specific instructions and schema. In the result object accept card with a prepared position, draft with one to four cited claims, or abstain with no other fields. Preserve source numbering. Reject selecting evidence, malformed combinations and invalid citations. Record strict and compatibility results separately.
2. Subject to specific approval, coordinator alone runs 30 serial gpt-6-luna calls at most, capped at USD 0.10 total. One attempt per case, no retries, redirects, tools, audio or other documents. Low reasoning, store false, 1024 output tokens. Reserve before dispatch, reconcile usage, stop on ambiguous delivery.
3. New Astra Medium session independently grades both arms with random labels per pair, normalized output shapes and no metadata. Freeze grades before decoding. Reuse the fact rubric. Credit each fact once with explicit support. Require all facts, accurate attribution and units, and no unsupported additions for readiness. Check saved-arm grades against the previous review and disclose disagreements.
4. Primary comparison is ready /21. Also compare ready /24, facts /26, controls /10, report questions /6, complete composites /5, refusals /3 and /6, unsupported claims, wrong cards, format failures, latency and cost. Track every gain and loss, especially the previous technical failure and wrong selection. Count unattempted cases separately. Coordinator independently verifies and publishes aggregates.
5. Advance to fresh testing only with no invalid outputs, all ten exact controls, nine correct abstentions, net improvement, no lost ready cases and no new unsupported claims. These known cases and nonconcurrent single samples cannot isolate model variation. No rollout.

### Review decisions · #118

Use each arm's strict reader for primary outcomes. Run the compatibility reader on both sets as a separate diagnostic. Never promote a recovered parse into the strict gate. Restrict card positions in the schema and after either reader while allowing all ten draft citation positions. Check typed input bytes for equality. Grade identical normalized answers once per question. Distinguish technical recovery from a supported answer on Q03 and Q13.
