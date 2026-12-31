# Source types and original interview cards

## Protocol

Base main c0b7bfb. Follow [the revised instructions](luna-prompt-pair.md). Use one independent writer restricted to the same 120 C sources. Freeze 30 synthetic English questions and fact IDs before ranking. Expect ten interview controls, six report questions, eight composites and six unsupported challenges. Check wording against previous questions and source titles. Disclose reused targets. No audio, production changes, downloads or personal material in Git.

1. Coordinator owns inputs, E5 full original top tens, order, digests and execution. A is the revised prompt from #115 and desktop schema. B adds one source label per item, a choice enum limited to zero and prepared positions, and the following suffix after two line feeds. IDs 1–34 are prepared interview cards, 35–113 approved prepared bank cards, 114–120 evidence excerpts.

```text
Each item has a type. Only a prepared item may be selected as a card. An evidence item may support a draft, including when it alone answers the question. Use the answer text of either type for cited facts. Never select an evidence item as a card.
```

2. Conditional on fresh approval, send one serial A and B request per question, alternating first arm. Limit to 60 calls and USD 0.10 total, gpt-6-luna, low reasoning, 1024 output tokens, no tools, store false. Reserve before dispatch, stop on uncertainty, no retries. Exclude labels and metadata except source types in B.
3. An Astra Medium session independently grades all outputs with randomized arm names per case before decoding. Reuse #112 rules. Require complete, supported, correctly attributed answers and no unsupported extras. Report choices have zero readiness and separate fact credit. Count refusals on incomplete and unsupported contexts separately. Record false abstentions, unsafe assertions and technical failures. Coordinator verifies the grades.
4. Replay A+ and B+ locally. Only promote a valid nonempty draft if every claim cites the same single interview ID. Keep all other responses unchanged. Never use gold to choose. Independently grade the entire original answer for every eligible substitution, including irrelevant additions, missing details, personal disclosures, factual safety and whether the short draft was preferable. Count exact control selections, eligible substitutions, rescues and losses. If none qualify, label the rule untested.
5. Compare paired readiness at fixed retrieval, fact credit, report misuse, exact controls, cost and timing. Require a net readiness gain over A, no lost cases, no new unsafe answers, all expected refusals and no invalid responses for further testing of B. For promotion require at least one additional exact control and no harmful swaps. Report typing and promotion separately. Single draws on a familiar pool cannot justify deployment.

### Review decisions · #116

B versus A measures the combined effect of type labels, schema and instructions. Track each A report selection through B. Freeze initial grades before grading substitutions. B+ versus B is the primary promotion test. A+ versus A is diagnostic. Count shared substitutions once when discussing independent cases. Exact controls require the first gold ID. Harm means lost readiness, incorrect content, unnecessary personal disclosure or substantial digression. Record preference for brevity separately.

## Results · #116

### Holdout and execution

A separate writer saw only the existing 120 sources. None of the 30 normalized questions matched the 375 prior question, part and title entries checked. Three control targets overlapped the most recent 30-question set, and Q22 reused an earlier composite pair. The source pool and facts are familiar. This is a new wording test on synthetic questions.

The desktop E5 replay supplied all evidence for 21/24 positives (26 required facts in those 21 contexts). It found 28/32 facts overall. Both versions declined the three incomplete contexts and six unsupported challenges. No false refusals occurred among the valid responses.

| Arm | Calls | Strict parses | Median / p95 HTTP ms | Estimated USD |
| --- | ---: | ---: | ---: | ---: |
| A revised, untyped | 30 | 30 | 865.5 / 1855 | 0.00760825 |
| B revised, typed | 30 | 29 | 801.5 / 1502 | 0.008008125 |

All 60 calls completed once. At [published rates](https://developers.openai.com/api/docs/models/gpt-6-luna), usage of 102,599 input tokens including 102,419 cache writes, zero cached reads and 5,592 output tokens cost an estimated USD 0.015616375. Authorization closed. Times exclude retrieval and rendering.

### Substitution

Both versions selected all ten exact interview controls directly. None of the five A drafts or nine B drafts qualified for replacement. Local replay therefore left every response unchanged. Synthetic checks covered eligibility and harm handling. There were zero real substitutions to assess for completeness, distraction or disclosure. The rule remains untested on this holdout.

### Paired results

The reviewer froze masked grades before evaluating substitutions. The coordinator independently matched readiness and fact counts across all 60 outcomes.

| Metric | A untyped | B typed |
| --- | ---: | ---: |
| Ready among sufficient contexts | 13/21 | 18/21 |
| Ready among positives | 13/24 | 18/24 |
| Exact interview controls | 10/10 | 10/10 |
| Ready on report questions | 0/6 | 4/6 |
| Ready on complete composites | 3/5 | 4/5 |
| Credited facts in sufficient contexts | 25/26 | 24/26 |
| Correct refusals | 9/9 | 9/9 |
| Unsupported personal actions | 1 | 1 |

A selected the relevant excerpt on all six report questions. Those facts earned credit, but a raw excerpt was ineligible for display as a prepared card. This accounts for most of the readiness difference. B converted four to supported drafts. On Q03 it returned an abstention with a nonzero choice, rejected by the reader. On Q13 it chose an unrelated prepared card despite the needed excerpt ranking first. Both failures occurred with the relevant report in first place.

B also completed the missing check on Q06 and avoided an unsupported personal action on Q26. On Q01 it attributed a finding to the speaker personally when the source credited agents. Across 21 sufficient contexts, six became ready, one lost readiness, twelve stayed ready and two remained unsuitable. Changes cannot be attributed separately to labels, schema, wording or sampling variation.

### Decision

Keep production unchanged. B failed the no-loss, no-new-unsafe-output and technical gates. The net gain in displayable responses does not imply better fact use. Investigate the wrong-card fallback and contradictory abstention before retesting. Use separate targeted cases with genuine single-interview-source drafts to assess substitution. Do not infer safety from zero eligible cases.
