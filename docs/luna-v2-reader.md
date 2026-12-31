# Luna V2 · response compatibility

Starting point a911012, PR #83. Keep both frozen constructors and strict parsers as controls. Isolated experiment only. No application, UI, key handling or network changes.

## S · Implementation session

Implement an allowlisted compatibility reader alongside the strict contracts under experiments/luna-single-call. Accept the actual flat V1 and nested V2 shapes, plus unambiguous variations such as absent unused fields or explicit neutral defaults. Normalize to the original internal result. Report which rule applied separately from answer content. Distinguish invalid or ambiguous output from a valid abstention and an API error. No retries or guessing. Keep duplicate key rejection, HTTP envelope validation, integer bounds, nonempty claims, unique citations per claim and strict field checking. Avoid extracting answers from arbitrary prose.

Handle the historical mixed draft with a nonzero choice only when every valid claim cites exactly that same one card. Prefer the prepared card and discard generated text, recording a recovery. Treat this as a fallback policy, not proof the card fully answers the question. Reject disagreement, invalid evidence, contradictory abstentions and hidden extra data. Exercise synthetic good and bad variants including disagreement on a later claim and provider errors. Preserve the frozen V2 wire schema. Return the commit and tests to coordinator. No private inputs.

## C · Verification

Coordinator replays all 20 stored HTTP bodies with no new charges. Compare exact normalized outcomes for the 19 accepted responses, map Q20 back to the original source and manually check its coverage. Keep the historical failure and the new offline result separate. A favorable result requires unchanged prior valid responses, Q20 recovery and no unsafe acceptance in the synthetic tests. Record remaining ambiguity and deployment limits. Any new paid run requires its own authorization, one operator, separate ledger and the fixed snapshot with no retries.

For an authorized fresh V2 run, freeze all 24 same title lists before dispatch. Compare strict V2 and tolerant readers on each identical body. Use the same evidence rubric and budgets as #83. Count a strict rejection that is safely normalized separately. Stop on technical failure, uncertain billing, invalid or ambiguous result. Do not repair by resubmission. Record all 24 denominators, actual usage and HTTP times. No deployment.

## Results · #84

**Keep the compatibility reader experimental. Reject the nested V2 candidate for rollout.** One can recover an unambiguous representation of an existing answer. A valid abstention supplies no evidence from which to recover a missing selection.

### Archived V1 replay

The [reader](../experiments/luna-single-call/compat.py) at 6831c0f returned exactly the prior results for 19/19 previously valid HTTP bodies. In Q20 the mixed draft's two claims each cited only its selected position, 4. That position mapped to the expected source, 8. Manual review confirmed the prepared answer covers the required condition. The reader discarded the draft and recovered that card. Strict V1 remains 19/20 on the original attempted cases. Retrospective scoring with the new rule gives 20/20 on that same prefix. This is a known-case fix, not evidence on the four unsent cases or a fresh validation set.

Nineteen offline tests passed, including 80 mixed draft variants. Five additional mutations of Q20 were rejected for a conflicting second citation, contradictory abstention, boolean choice, duplicate citation or unknown field. Keep a separate outcome for provider failure. Agreement of citations alone cannot ensure that a prepared answer addresses every part of a question.

### Fresh V2 calls

The coordinator reproduced all 24 frozen V1 request hashes offline and checked identical serialized input for V2. The largest V2 request was 7,992 bytes. Only the output contract and its instructions changed relative to V1. Every required source appeared in the candidate lists. The provider returned 24 distinct response IDs with the requested model, schema and instructions. The raw output text was exactly `{"result":{"kind":"abstain"}}` in every case. Both the strict and compatible readers agreed on all 24. No recovery rule ran. There were no technical errors or provider refusals.

| Fixed cases | Historical two-stage correct | Fresh V2 correct | V2 outcome |
| --- | ---: | ---: | --- |
| Direct | 6/6 | 0/6 | Six missed cards |
| Composite, strict | 7/9 | 0/9 | Nine missed drafts |
| Insufficient | 9/9 | 9/9 | Nine correct abstentions |
| Overall | 22/24 | 9/24 | Zero answers on 15 supported questions |

On the 20 cases shared with the single-call V1 run, strict V1 scored 19/20, compatible V1 replay 20/20 and V2 7/20. The full 24-case V2 comparison with the historical two-stage run has 13 regressions, 11 ties and no wins. Zero false acceptances do not offset zero coverage.

| V2 group | HTTP median ms | Nearest-rank p95 ms |
| --- | ---: | ---: |
| Direct | 804.5 | 1298 |
| Composite | 847 | 2817 |
| Insufficient | 666 | 2636 |
| All | 759 | 2636 |

The [standard Luna rates](https://developers.openai.com/api/docs/models/gpt-6-luna) imply USD 0.0040128 for 34,623 uncached input tokens and 1,101 output tokens. All 24 reservations settled without retries and the authorization is closed. No invoice check. Time and cost describe abstentions only. These numbers cannot predict the cost or speed of useful answers.

This study cannot isolate the effect of the nested schema from the instructions or model behavior. Keep the flat contract as the next experimental baseline. On a new independently labeled set compare it with the same reader and separately vary one schema or instruction change at a time. Include partial evidence, conflicting evidence and an early stop for repeated false abstentions on known positives. There is no runtime change or new automatic API access.
