#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
npm ci --ignore-scripts --no-audit --no-fund
cargo build --locked --release
mkdir -p .local/e5/onnx
for f in config.json tokenizer_config.json tokenizer.json onnx/model_quantized.onnx; do
  curl -fsSL --retry 2 "https://huggingface.co/Xenova/multilingual-e5-small/resolve/761b726dd34fb83930e26aab4e9ac3899aa1fa78/$f" -o ".local/e5/$f"
done
shasum -a 256 -c checksums
