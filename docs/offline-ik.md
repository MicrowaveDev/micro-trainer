# Offline trials I–K

## Plan

Start at main 3da9c73. Reuse the [frozen retrieval study](knowledge-ad.md), [historical mapping](luna-bcd.md) and [E–H results](https://github.com/MicrowaveDev/micro-trainer/pull/105). No calls to external models, secrets, audio, production code, infrastructure or UI. Keep private data and scripts outside Git.

1. Coordinator freezes the plan after independent simplicity review. One Astra Medium session owns private execution and reports. Coordinator checks results independently and publishes aggregate documentation only.
2. **I · Display policy.** Replay saved Draft-only outcomes. Replace a draft with the original prepared interview answer only when every claim cites the same single interview ID. Keep all other outputs. Review completeness, false promotions, exact cards /6, ready /18 and valid refusals /6. Stress-test on the older 189 cases only where recorded drafts and exact original cards are recoverable. Keep historical joint outputs separate. No inferred Draft-only outcomes.
3. **J · Split retrieval.** Reproduce the 24-case C full ranking. Split the six known composite questions manually into two standalone questions using only their wording. Freeze before scoring. Take three hits per part, deduplicate and fill to ten from C. Leave all other rankings untouched. Measure paired complete sets /6 and /18, control losses and extra query latency. Manual splitting measures potential only.
4. **K · Report representation.** Reuse the seven existing D summaries as alternate index text for C report fragments. Score D rankings by original C IDs with original C answers for display. Compare C, K, J and J+K at ten unique IDs. Audit report identity and explain misses. Keep all other rows fixed. Never count retrieved facts as generated answers.
5. Freeze inputs, record checks and paired gains/losses. Distinguish changed negative neighbors from actual false answers. Prefer a single change that improves coverage without losing existing successes or exact controls. Reject automatic promotion on any observed harmful substitution. No rollout on known cases alone.

### Frozen review decisions · #106

K interleaves C1, D1, C2, D2 and so on, keeping the first occurrence of each ID until ten. D alone is a historical reference. Use the same interleave on each subquery and on the unsplit fill list for J+K. Take the first three per part before deduplication, without replenishment. Keep C on ties. Freeze splits before opening gold, rankings or answers. Reject empty, invalid or mixed citations for promotion and report the historical eligible denominator even if zero. No parameter tuning.

## Results · #106

### I · Returning the original answer

In the 24 saved Draft-only outcomes, five of eleven drafts cited one interview card. All five replacements matched the expected control and answered the question. The six other drafts used either a report or multiple sources. Thirteen abstentions stayed unchanged. This recovered original wording on 5/6 controls while retaining 11/18 complete answers and 6/6 valid refusals. The remaining control was a false refusal. The prior M1 attribution caveat still applies, giving 10/18 under stricter review. Presentation alone recovered zero additional answers.

The separate historical joint run contained 105 cards, 76 refusals and eight drafts. Each draft cited two distinct sources. Zero eligible substitutions means this larger sample provides no additional safety evidence. The five successful replacements are insufficient to enable automatic substitution.

### J and K · Retrieval only

Both isolated desktop E5 runs reproduced all 24 original ordered rankings in each pool. The six manual splits were frozen before scoring. Each run scored those 12 additional queries. The other 113 entries and all source identities stayed fixed. C contains reviewed report excerpts. D indexes concise versions of those seven excerpts. K merges their rankings with C first and resolves hits back to C.

| Strategy | All facts in first 3 /18 | All facts in first 10 /18 | Composite /6 at 10 | Controls /6 at 10 | Changed top-ten sets /24 vs C |
| --- | ---: | ---: | ---: | ---: | ---: |
| C original | 13 | 14 | 3 | 6 | 0 |
| J split | 12 | 14 | 3 | 6 | 5 |
| K dual representation | 13 | 14 | 3 | 6 | 0 |
| J + K | 12 | 14 | 3 | 6 | 5 |

All three alternatives gained zero cases and lost zero at ten. R4, M2, M5 and M6 remained incomplete. J moved one M1 source out of the first three. J preserves simple questions by construction. K changed order on two lists but preserved membership everywhere. K reordered one negative list without changing its first hit. No negative changed membership. J and J+K recovered one of the two missing M5 facts, increasing individual facts from 19/24 to 20/24. No generation was run against these new rankings.

Median full-text query time over 24 original cases was 3.98 ms for C and 4.19 ms for D. Two extra sequential queries per composite added a median 7.05 ms for C and 6.68 ms for D across six pairs. These isolated timings exclude loading, indexing, manual splitting, merging, generation and display.

### Diagnostic and decision

After scoring, an uncapped union of the original C list and both split lists held 17–20 distinct items per composite. It contained both required sources on 5/6 composites. This is a diagnostic upper bound outside the ten-item budget. On M2 and M6 the missing source appeared at rank six and five respectively on the first subquery, outside the three reserved positions. On M5 the second subquery recovered one source but the other remained absent. R4 never reached the required report in either original list.

Keep C as the experimental reference. Do not ship splitting, dual indexing or automatic replacement from these results. A future offline test could rerank the wider candidate pool back to ten on independent questions. Treat source absence separately from ordering losses. The coordinator independently reproduced all 96 ordered lists across the four strategies. No external inference, spend or application changes.
