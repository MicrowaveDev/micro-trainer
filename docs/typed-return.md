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
