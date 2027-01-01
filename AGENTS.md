# Micro Trainer

Before designing, changing or reviewing UI, use the [interface review checklist](docs/ui.md#interface-review-checklist). For Live, All Q&A or interview setup, check the [shared picker and Live decisions](docs/ui.md#shared-interview-picker-and-compact-live). Include the affected flows and expected behavior in reviewer handoffs. Check the actual transitions before sign-off.

Read [docs/plan.md](docs/plan.md) for milestones, ownership, privacy boundaries and acceptance tests. Keep progress and remaining verification there. The product name is Micro Trainer. Use the OS home directory for `MicroTrainer/records` and managed `MicroTrainer/models/{speech,e5}`. Test upgrades only with synthetic home and app-local directories. Keep original packs for rollback and manual overrides temporary. Never move archives or use an experiment directory for automatic setup. Memora is a separate knowledge service.

Use feature branches and pull requests against main. Track work in GitHub issues. Never merge a PR on behalf of the owner. Never commit credentials, private corpora, personal interviews, build products or model weights. Use synthetic fixtures, temporary stores and an isolated test server. Keep tests offline by default. No live microphone, meeting capture, paid calls or publication of releases as part of unattended tests.

Run the checks documented in README.md for changed components. Update this guide and README.md as commands become available. Clearly separate mocked, replay and hardware evidence.

Use the verification commands in README.md. For UI work run npm run build before npm test. The browser test uses mocked IPC. Test Rust with each affected crate manifest plus src-tauri/Cargo.toml. Enable whisper explicitly for native replay. The isolated Memora comparison and local translation probe are separate opt-in experiments. Keep OpenAI tests offline. Never supply a real key for automated checks.

For [automatic draft evidence](docs/automatic-knowledge.md), keep explicit AI-assisted selection separate from credential changes and startup. Preserve old scopes and durable opt-outs. Test isolated standard and custom folders, card-only fallback and Stop cleanup. Check typed and recording Live help in both themes and compact sizes. Test the native boundary and mixed sources with `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --features whisper-cpu knowledge` on macOS arm64. Use the [optional offline ranking check](docs/luna-testing.md#knowledge-pack-ranking) only with a trusted local E5 pack in a fresh process.

For [knowledge pack contract changes](contracts/README.md#offline-validation), run the offline schema and ID checks with synthetic data.

For [offline quality comparisons](docs/luna-quality-d.md), keep frozen references separate from saved assessments. Reuse semantic grades only for the same response and evidence. Report excluded cases and paired losses.

For the [private Luna replay](docs/luna-replay-c.md), use only explicitly selected offline archives. Report reader compatibility separately from exact request replay and answer quality.

For Luna changes, follow the [testing guide](docs/luna-testing.md). Freeze expected effects before comparing replies. Run the synthetic fixtures and full desktop Rust suite offline.

For new Luna experiments use the [capture procedure](experiments/luna-single-call/README.md) with a fresh private run outside Git. Freeze references and ordered source identities before dispatch. Stop on unresolved attempts. Recording never authorizes payment or retries.

The [real speech setup check](README.md#verify) is an ignored, network-dependent test. Run only on request with a fresh empty MT_SPEECH_TEST_DIR. Keep downloaded weights out of the repository.

For the opt-in retrieval experiment in experiments/semantic-search, follow its README. After setup run npm test and node probe.mjs offline from that directory. Keep model files out of Git and report candidate ranking separately from accepted answers.

For the Unix [offline evaluation CLI](docs/interview-eval.md), run `cargo test --locked --manifest-path crates/interview-eval/Cargo.toml`. Keep cases, outputs and model weights outside Git. Use only synthetic inputs in development and CI.

For [contextual Live replay](experiments/context-replay/README.md), run the offline Python and native synthetic checks first. Keep debug pipe logs, model files, private recordings and evaluation results outside Git. Separate WebView display acknowledgements from actual on-screen visibility.

For [Early](docs/early-live.md), test transcription and Tauri with and without Whisper. On macOS arm64 test the desktop features `whisper` and `whisper-cpu` separately. Run optional synthetic WAV and E5 tests in fresh processes with trusted local models. Check exit status after teardown. Keep recordings, packs and outputs outside Git.

For [local review and remembered knowledge folders](docs/knowledge-g.md), use synthetic data and private temporary directories. Check Stop with and without review, skipped and late turns, review write failure, restart with the same and changed scope, invalid folders, withdrawal and disconnect. Never copy review logs into a knowledge folder or use saved drafts as verified facts.
