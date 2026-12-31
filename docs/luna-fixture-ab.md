# Luna fixture workflow and archive inventory · #120

Base e96d9fe on #121. Decide what can already be verified offline. The coordinator owns this plan, integration and publication. A and B run independently. No provider calls, product changes, archive migration or new replay infrastructure.

## A · Contributor workflow and fixture correctness

The test owner updates AGENTS.md, README.md, docs/luna-testing.md and src-tauri/src/luna/fixtures.rs. Route fixes, handler changes and prompt or retrieval studies to the appropriate existing checks. Freeze expectations before comparing results. Separate operator and blinded evaluation where needed. Define a short report format and keep private materials outside Git. Only advertise working commands.

Identify each selected card and cited source by document and block. Resolve citations by their ordered position and verify the displayed text. Demonstrate a regression with duplicate texts and block keys across documents. Verify the negative control and full offline desktop Rust suite. Keep the existing contract and CI.

## B · Read-only inventory

The archive reviewer inspects local Multivision Luna experiment artifacts. Start with the source-use, paired prompt, typed-source and simplified-format studies. Cover earlier runs where identifiable. Count original attempts once and identify reused baselines. Check for original response envelopes, verifiable request identity, ordered source mapping and independent expectations. Separate exact replay candidates from reader-only, summary-only and unknown cases. Document missing prerequisites and scope limits. Do not infer exact compatibility from a filename or normalized output. Return only aggregate results for publication with private audit notes outside Git.

## Acceptance

The coordinator checks the diff and tests, cross-checks archive counts and sample classifications locally, and records the decision on feasibility of replay. No automated recording, network fallback, new database, dependency or paid run.

## Scope review

For both card and draft, accept the correct position and detect a swapped duplicate against independent expected key pairs. No general scenario engine. For B, require the four recent studies only. Reconcile four mutually exclusive categories per study with unique attempts. Count expectation coverage separately. Distinguish original experimental contracts from verified desktop compatibility. Read only designated artifacts without executing archived scripts or inspecting secrets. No reusable inventory tool yet.

## Results · A

Two parallel Astra Medium sessions started from the reviewed plan f2152c8. A delivered 482e63c. The [contributor workflow](luna-testing.md) routes changes to existing tests. The old check found the first matching text and compared only the block key. Identical copies in two documents could pass. The new check uses the one-based position, verifies the returned text and compares independent document and block keys. Both original selections pass and both substituted copies fail the expectation. The coordinator repeated the offline desktop suite. All five fixture tests passed, with 62 passed, 2 ignored and 0 failed overall. Rust formatting passed for the changed file.

## Results · B

Count one reservation with its settlement per study. All 538 stored provider response IDs are distinct. The four outcome columns are exclusive. Reader means a saved response envelope is available to test a reader, with desktop compatibility unverified. Reference is a separate count of attempts linked to frozen evaluation cases. It does not measure answer quality or distinct questions.

| Study | Attempts | Desktop exact | Reader | Summary only | Unknown | Reference |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Source use | 30 | 0 | 30 | 0 | 0 | 30 |
| Paired prompts | 60 | 0 | 60 | 0 | 0 | 60 |
| Typed sources | 60 | 0 | 60 | 0 | 0 | 60 |
| Simple format | 30 | 0 | 30 | 0 | 0 | 30 |
| **Four required studies** | **180** | **0** | **180** | **0** | **0** | **180** |
| Series of 189 | 189 | 0 | 189 | 0 | 0 | 0 |
| V2 | 24 | 0 | 24 | 0 | 0 | 24 |
| Single call | 20 | 0 | 20 | 0 | 0 | 20 |
| B–D | 53 | 0 | 53 | 0 | 0 | 0 |
| E–H | 72 | 0 | 72 | 0 | 0 | 0 |
| Suggestions | 41 | 0 | 0 | 41 | 0 | 41 |
| **Total** | **579** | **0** | **538** | **41** | **0** | **265** |

- The reviewer reconciled frozen request hashes with all reservations. The coordinator reran the inventory, checked raw envelope counts and verified the four recent manifests. All 305 responses with recorded checksums matched, including the 180 recent ones. The other 233 envelopes lack a settlement checksum. Two strict parse failures and one missing parsed result still have raw responses.
- All 180 recent attempts have ten ordered source IDs. For the last two studies they match the stored ranking. The initial directory-limited review linked 90 recent attempts to reference cases. The coordinator followed the first two manifests to their shared frozen inputs, verified file hashes and matched all 30 reference IDs to both studies, adding 90 attempts. This gives 180 attempts across two sets of 30 questions.
- The simple comparison reused 30 typed baseline outputs. B–D used 53 calls for 72 positions. E–H grouped 72 calls into 48 groups. Exclude reused rows and the 11 unstarted positions across Single and Suggestions.
- V2 and Single link to the Suggestions reference cases. Their exact input order remains unverified. The 189 expected lists lack verified independent provenance here. B–D and E–H references remain unverified. Zero in the reference column means unconfirmed in this audit.

## Decision

Start the next offline study with the 180 checksummed responses and their original contract versions. Keep strict parsing, compatibility handling and reference scores separate. A frozen request hash alone cannot verify the reconstructed bytes. No request has yet been rebuilt and matched with desktop source identities and display text. A different schema or source pool can make a historical run useful only for its experimental reader. Require an exact body and ordered identity match before counting a desktop replay. This inventory ran no reader on private payloads, made no paid calls and changed no archives.
