# Memora transport and retrieval experiment

Run from the product root. Use Node 22, pnpm 10.14 with the Memora dependencies and Prisma engine already cached, Git, Rust, OpenSSL 3, PostgreSQL 17 tools and pgvector. Use a short checkout path so the private Unix socket fits the OS limit.

```sh
cargo test --manifest-path crates/memora-client/Cargo.toml
bash experiments/search/run.sh /path/to/memora
# Optional synthetic ASR replay from the speech experiment
bash experiments/search/run.sh /path/to/memora contracts experiments/speech/.local/both.jsonl
```

To compare server versions, use a checkout containing all three commits.
Run from the product root after caching build dependencies.

```sh
for mode in legacy filtered prepared; do
  MT_SEARCH_REPLAY="$mode" bash experiments/search/run.sh /path/to/memora
done
```

The prepared replay pins [Memora #10](https://github.com/MicrowaveDev/memora/pull/10) at 621604e.
It imports variants twice, checks the second PUT is unchanged and compares all fields
after reading the library. Three extra HTTPS requests per mode test All topics, a company and a regular topic
before timing the reference set. The proxy checks that only the second request on
the supporting revision carries preferredTags.

The runner exports tracked files from Memora e34f9db by default (6847a1d for filtered, 621604e for prepared) into a temporary directory under .local, installs its dependencies offline and generates the Prisma client. It creates a private PostgreSQL cluster without TCP, checks the data directory before seeding and removes the temporary tree at exit. No existing server, database, environment file or credential is needed. The experiment issues a temporary CA and leaf certificate without changing system trust. A local Node HTTP/HTTPS bridge forwards requests into the real Memora Fastify routes. Only the server fixture gets the ephemeral management credential.

The injected embedding provider counts four-character word prefixes in 1,536 hashed bins. The experiment uses a 0.12 similarity cutoff. It exercises the real index, retrieval, login, two library pages, query-only requests and separate credentials. These numbers characterize this fixture and provider only. The reader keeps complete cached answers, rejects absent keys, projects and unanswered cards, and prefers a matching tag on ties among relevant hits. Filtered and prepared modes also verify server eligibility before the three-hit limit. The library has no snapshot revision. The reader retries a changed total or duplicate key once but cannot detect every concurrent edit.

Reference text uses the expected request flags. ASR replay assigns one event per six-second slot by startMs and only submits Call events with query set. Missing expected questions count as misses. Timings cover retrieval and client filtering, excluding recognition and rendering. The simple English baseline is for explicit synthetic comparison. The production client never falls back to it on network failure.

## Connect a separate local installation over HTTPS

For a Memora instance you administer that listens only at `127.0.0.1:3327`, configure a separate loopback TLS listener, for example `https://127.0.0.1:43327`. Configure Memora's `MATERIALS_ORIGIN` to that exact HTTPS origin without a trailing slash and restart that service. Keep viewer authentication and separate management and search credentials enabled. Changing this value affects any other viewer using the old origin. Use another instance if the current origin must stay unchanged.

Use a leaf certificate with IP SAN `127.0.0.1` from a local CA already trusted by the operating system. For example, with an existing trusted mkcert CA, run `mkcert -cert-file trainer.pem -key-file trainer-key.pem 127.0.0.1` in a private directory outside the repository. Keep the CA private key off the proxy. The desktop reader uses native trust roots. Do not disable certificate checks or remove Secure from the cookie.

Example nginx server block inside the HTTP configuration, with absolute certificate paths adjusted locally.

```nginx
server {
    listen 127.0.0.1:43327 ssl;
    server_name 127.0.0.1;
    ssl_certificate /private/path/trainer.pem;
    ssl_certificate_key /private/path/trainer-key.pem;
    access_log off;
    location ~ ^/(login|api/library|v1/materials/search)$ {
        proxy_set_header Host $http_host;
        proxy_set_header Origin $http_origin;
        proxy_set_header X-Forwarded-Proto https;
        proxy_pass http://127.0.0.1:3327;
        proxy_redirect off;
        proxy_next_upstream off;
    }
    location / { return 404; }
}
```

Validate nginx configuration before loading. Enter the same HTTPS origin in Micro Trainer. The viewer login sends that Origin, expects a 303 to / and keeps the Secure, HttpOnly viewer cookie in Rust memory for at most eight hours. A 403 can indicate an Origin mismatch. Never forge a replacement Origin in the proxy. Plain HTTP is refused before sending credentials. A search-only bearer is optional for viewing the library. Enable question processing only with consent and knowledge of the server's embedding provider, which may forward text externally even on loopback. This proxy example is an operator procedure, separate from the isolated experiment.

## Desktop measurement on macOS

Use the English synthetic replay and model paths from the [speech experiment](../speech/README.md). Run from the repository root with a local graphical session. Use only synthetic fixtures. This option starts the debug desktop binary in replay mode and keeps its window above other windows during the measurement. It exits after the replay and leaves an archive under the supplied fixture directory. No microphone or system capture is opened. Avoid running other builds during the benchmark.

```sh
unset CARGO_TARGET_DIR MT_TEST_LANGUAGE MT_TEST_TRANSLATOR
D="$PWD/experiments/speech/.local"
npm run build
cargo build --locked --manifest-path src-tauri/Cargo.toml --features custom-protocol,whisper
bash experiments/search/run.sh /path/to/memora contracts "$D/base-both.jsonl" "$D" base.bin > "$D/desktop.log" 2>&1
python3 experiments/search/paint.py "$D/replay/labels.json" "$D/desktop.log"
```

The wrapper compares text and precomputed ASR first. Then the desktop process authenticates independently using ephemeral credentials on stdin, the isolated CA and the existing synthetic server. Desktop search uses the all-topics setting. The separate comparison uses each case's tag. The measurement starts from the reference sound end in labels.json, with speech sampled in 40 ms blocks. Rust records the final text, completed lookup and acknowledgement after two animation frames in React. This last timestamp includes polling and IPC, and approximates paint. It does not measure physical display latency. Only correct first responses contribute to latency. The script reports missing and wrong answers separately and compares all samples in both WAVs. A partial result causes a nonzero wrapper exit. Keep the log for diagnosis.

For a separate local bilingual run, prepare a directory containing `replay/Call.wav` and `replay/Mic.wav` from the bilingual experiment, multilingual `base.bin` and `silero.bin`. With a trusted cloud-disabled local translator already running, use this command. Omitting the server argument selects only the built-in sample library.

```sh
MT_TEST_LANGUAGE=auto MT_TEST_TRANSLATOR=qwen2.5:1.5b \
  src-tauri/target/debug/micro-trainer --synthetic-replay /absolute/path/to/bilingual-fixtures base.bin
```
