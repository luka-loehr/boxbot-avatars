#!/usr/bin/env bash
# Test the engine and build it for WebAssembly (web/boxbot.wasm) and this host.
set -euo pipefail
cd "$(dirname "$0")/engine"
cargo test --quiet
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/boxbot.wasm ../web/boxbot.wasm
cargo build --release
if stat -c %s ../web/boxbot.wasm >/dev/null 2>&1; then
  size="$(stat -c %s ../web/boxbot.wasm)"
else
  size="$(stat -f %z ../web/boxbot.wasm)"
fi
echo "web/boxbot.wasm: ${size} bytes"
