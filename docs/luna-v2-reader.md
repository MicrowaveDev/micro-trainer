# Luna V2 · response compatibility

Starting point a911012, PR #83. Keep both frozen constructors and strict parsers as controls. Isolated experiment only. No application, UI, key handling or network changes.

## S · Implementation session

Implement an allowlisted compatibility reader alongside the strict contracts under experiments/luna-single-call. Accept the actual flat V1 and nested V2 shapes, plus unambiguous variations such as absent unused fields or explicit neutral defaults. Normalize to the original internal result. Report which rule applied separately from answer content. Distinguish invalid or ambiguous output from a valid abstention and an API error. No retries or guessing. Keep duplicate key rejection, HTTP envelope validation, integer bounds, nonempty claims, unique citations per claim and strict field checking. Avoid extracting answers from arbitrary prose.

Handle the historical mixed draft with a nonzero choice only when every valid claim cites exactly that same one card. Prefer the prepared card and discard generated text, recording a recovery. Treat this as a fallback policy, not proof the card fully answers the question. Reject disagreement, invalid evidence, contradictory abstentions and hidden extra data. Exercise synthetic good and bad variants including disagreement on a later claim and provider errors. Preserve the frozen V2 wire schema. Return the commit and tests to coordinator. No private inputs.

## C · Verification

Coordinator replays all 20 stored HTTP bodies with no new charges. Compare exact normalized outcomes for the 19 accepted responses, map Q20 back to the original source and manually check its coverage. Keep the historical failure and the new offline result separate. A favorable result requires unchanged prior valid responses, Q20 recovery and no unsafe acceptance in the synthetic tests. Record remaining ambiguity and deployment limits. Any new paid run requires its own authorization, one operator, separate ledger and the fixed snapshot with no retries.

For an authorized fresh V2 run, freeze all 24 same title lists before dispatch. Compare strict V2 and tolerant readers on each identical body. Use the same evidence rubric and budgets as #83. Count a strict rejection that is safely normalized separately. Stop on technical failure, uncertain billing, invalid or ambiguous result. Do not repair by resubmission. Record all 24 denominators, actual usage and HTTP times. No deployment.
