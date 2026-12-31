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
