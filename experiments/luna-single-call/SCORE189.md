# Paired offline scoring for [the 189-case diagnostic](../../docs/luna-v1-189.md)

From this directory use Python 3 and the standard library. Keep input and
results outside Git. Run the synthetic tests before scoring.

```sh
python3 -B -m unittest -v
python3 -B score189.py /absolute/private/path/cases.json
```

Supply one UTF-8 JSON array with all 189 rows in frozen order. Each row has
exactly these fields, illustrated with a synthetic unsent case.

```json
{"id":"q001","group":"direct","candidates":[9,3,7,10,2,4,8,1,6,5],"expected":[7],"raw":null}
```

- Use sequential IDs q001 through q189. Preserve the pilot's first 24
  cases (6 direct, 9 composite, 9 negative), then 33 each of near, distant,
  conversational, hard and unrelated in historical order. Each paraphrase
  style covers each original target once.
- Use ten distinct original integer IDs between 1 and 33 in request order.
  Position 3 in the example maps to card 7. Expected IDs use the same
  original numbering, with one for direct and paraphrase cases, two distinct
  IDs for composites and none for negatives including hard and unrelated.
  A target absent from the ten remains in the denominator.
- Store the original HTTP response body as a string. Only null means unsent.
  Check HTTP success, case identity, frozen ordering and hashes separately.
  The scorer cannot infer transport status or verify the historical mapping.
  Invalid input exits nonzero. Parser failures appear in a successful report.

The JSON report gives counts for both readers overall, by group and by pooled
category (105 direct, 9 composite, 75 negative). Attempted equals valid plus
technical_invalid. Valid partitions into exact_card, wrong_card (including
any single card for a composite), draft, correct_abstention, false_abstention,
false_card and false_draft. The last two sum to false_accept. Direct drafts
miss the routing target. composite_both_cited counts drafts citing both
expected cards across claims, including drafts with extra sources.

Paired counts partition attempts into agree_valid, both_invalid, rescued,
lost_valid and changed_valid. Equality includes claim text and order.
unsafe_changes sums lost and changed valid results. unsafe_rescues flags
recovered wrong cards and negative false accepts. These flags cannot establish
semantic safety. compat_rules includes both error classes.

The review list identifies every exception to shared exact cards and shared
correct abstentions among attempted cases. Citations retain claim order and
original IDs. Review every draft, alternate card and rescue against private
materials, including the original claims for mixed drafts converted to cards.
Verify support, completeness and all expected facts manually before crediting
any composite. The report excludes private text. Timing, cost, stop rules,
historical comparisons and final quality decisions remain with the coordinator.
