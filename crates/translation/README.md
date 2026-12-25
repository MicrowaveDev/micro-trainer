# Local translation

Use a trusted Ollama process bound to 127.0.0.1:11434 with cloud features disabled and an installed multilingual text model. For a manually managed daemon, start it with the following environment.

```sh
OLLAMA_NO_CLOUD=1 OLLAMA_HOST=127.0.0.1:11434 ollama serve
```

If Ollama already runs as a service, [disable cloud features and restart that service](https://docs.ollama.com/faq#how-do-i-disable-ollamas-cloud-features). Use the exact installed tag, such as `qwen2.5:1.5b`. An untagged name selects `:latest`. The client does not install models.

The blocking Rust function `translate(model, text, target)` accepts `en` or `ru`. Run on a worker and check the session, turn and revision again before displaying results. The caller chooses the language and supplies only the question or answer to translate. Preserve original cards and indicate when a translation is unavailable.

The independent `styles(model, text, target)` function rewrites a selected library answer on explicit request. It returns three distinct nonempty strings in `answer`, `senior` and `example`. The app keeps the original visible on errors or late completion.

Every invocation checks Ollama's [experimental cloud status](https://github.com/ollama/ollama/blob/main/api/client.go), [installed tags](https://docs.ollama.com/api/tags) and model details before submitting any text to [generate](https://docs.ollama.com/api/generate). Missing status support, cloud capability enabled, remote model markers or absent text completion capability block generation. The local process must be trusted. HTTP on loopback cannot authenticate the service or control its own logs. The Rust client has no history, credentials, proxy, redirects, automatic retries or external fallback. It never echoes supplied text or raw provider errors in error messages.

Input limits are 10,000 Unicode characters and 24,000 bytes. Generation is bounded to 2,048 output tokens and 30 seconds. Metadata requests each allow three seconds. The client rejects incomplete generations. Translation quality and input context capacity depend on the chosen model. Check ambiguous or very short questions and technical terms against the original.

## Checks

From this crate, the default tests use synthetic mock servers on ephemeral loopback ports. The optional probe requires an isolated, already running Ollama with the selected model. It prints translations of four fixed fictional examples for human review.

```sh
cargo test --offline
cargo run --offline --example probe -- qwen2.5:1.5b
```
