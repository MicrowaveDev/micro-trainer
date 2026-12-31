# Paired Luna instruction comparison

## Protocol

Base main 3da9c73. Use [the previous study](https://github.com/MicrowaveDev/micro-trainer/pull/113) for inputs and grading only. Compare the exact ten-card [desktop instructions](../src-tauri/src/luna/contract.rs) with the same string plus the following suffix, joined by two line feeds.

```text
Check each requested part against the answers separately. Different answers can support different parts of a comparison. If all parts are explicit, combine them in a draft when no single card covers them. A paraphrase alone is no reason to abstain. A missing required part still requires abstention.
For each sentence keep the source's actor, action, scope and qualifications. Do not turn a requirement into an action someone performed. Keep numerical units, baselines, direction and measured quantities unchanged. Remove unsupported extras. If a necessary claim cannot be supported, abstain.
```

1. Coordinator freezes a reviewed protocol, hashes and projections. Reuse 30 typed questions and the same ordered original C full top tens. Preserve the desktop schema and input with no source-type fields. Only instructions may differ. The experimental pool includes report excerpts. A selected report is evidence only and cannot count as a displayable card. Apply that rule equally and separately report those selections. This is a prompt replay, not an installed app test.
2. Coordinator alone runs up to 60 distinct calls and USD 0.10 total under specific approval. Alternate which version goes first by case. One serial request per arm per question, no retries, redirects, tools, audio or other documents. Reserve before dispatch. Stop on uncertainty. Use gpt-6-luna, low reasoning, 1024 output tokens, store false. Reconcile usage, errors, timing and costs. No private material in Git.
3. New Astra Medium session owns offline review. Give it masked outputs with randomized arm labels per case and no time or token metadata. Freeze grades before unmasking. Review original cards and every cited assertion, including omissions, additions, personal actions and numerical meaning. Count each supported fact once. No unsupported additions for readiness. Coordinator verifies paired changes independently.
4. Primary outcome is ready /22 sufficient contexts. Report /24 positives, facts /32 in sufficient contexts, exact controls /6, false abstentions, wrong selections, unsafe additions, refusals on two incomplete and six unsupported questions separately, paired gains and losses and technical failures. Keep unattempted cases separate.
5. Advance to fresh testing only for a net readiness gain, all six exact controls, eight valid refusals, no new unsupported output and no technical failures. One sample per known question cannot establish generalization. No deployment.

### Review decisions · #114

Keep the numerical rule general and omit examples from the test set. Report selections earn zero readiness, with fact credit scored separately. They do not violate the instruction because the wire format lacks type labels. Identify transitions between ready answers and refusals, and inspect every newly unsupported assertion by case even if totals improve.

## Results · #114

### Execution

The original 30 C lists and question texts were unchanged. The ten-card baseline instructions matched the Rust constant exactly. The request builder reproduced the desktop input fields and schema. Removing the instruction field made the two bodies identical for every pair. Each version went first 15 times. The desktop format differs from the earlier typed-source study, so its prior score is not a baseline for this comparison.

| Version | Calls | Strict parses | HTTP median / p95 ms | Estimated USD |
| --- | ---: | ---: | ---: | ---: |
| Desktop | 30 | 29 | 975.5 / 2653 | 0.00740725 |
| Revised | 30 | 30 | 976.5 / 2307 | 0.00769150 |

All 60 unique requests completed once. The desktop Q29 response selected the correct card but included a nonempty claims array. The desktop contract rejects this combination. It counted as a technical failure, with no retry or semantic credit. Latency excludes retrieval and rendering. At [published rates](https://developers.openai.com/api/docs/models/gpt-6-luna), 93,762 input tokens including 93,582 cache writes, zero cached reads and 6,766 output tokens cost an estimated USD 0.01509875. Authorization closed.

### Masked results

The reviewer graded 60 outputs without the arm key. Labels were randomized separately within each question. We verified the frozen grade digest before decoding. Independent review agreed on all readiness decisions.

| Measure | Desktop | Revised |
| --- | ---: | ---: |
| Ready with sufficient evidence | 14/22 | 19/22 |
| Ready among all supported questions | 14/24 | 19/24 |
| Required facts credited in sufficient contexts | 24/32 | 29/32 |
| Exact original interview controls | 5/6 | 4/6 |
| False abstentions | 3 | 2 |
| Valid abstentions on incomplete contexts | 2/2 | 2/2 |
| Valid abstentions on unsupported questions | 6/6 | 6/6 |
| Answers with unsupported claims | 2 | 0 |
| Report selected as a card | 1 | 1 |
| Technical failures | 1 | 0 |

Five pairs became ready and none lost readiness. Four gains concerned content and one concerned format. Q09 kept the actor correct. Q19 recovered from a false refusal. Q23 made both stages of the check explicit. Q28 preserved the measured quantity. Q29 returned a valid card. For Q09 the masked review credited the original mechanism while rejecting the extra attribution. Withholding that fact as well would yield 23/32 for the desktop wording without changing readiness.

Both declined Q25 and Q30 despite sufficient sources. Both chose the same relevant report on Q01. Its fact counts but the report itself cannot be displayed as a prepared card. No other incorrect card selection occurred. Neither version changed a ready answer to a refusal.

### Decision

The revision failed the exact-card gate. On Q16 it gave a correct draft citing the target instead of returning the original card. Both declined the Q30 control. Keep production unchanged. Investigate preserving an original answer when a draft rests on a single complete interview card and examine the shared refusals separately. No additional inference was performed. These exploratory results reflect one draw per arm on familiar synthetic questions. The earlier study used different source typing and selection constraints.
