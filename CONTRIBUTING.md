# Contributing to Boxbot Avatars

Thanks for your interest in contributing. Keep changes focused, dependency-free in `engine/`, and verified against the test suite.

## Prerequisites

- Rust (stable) with `rustfmt`, `clippy`, and the WebAssembly target:
  ```sh
  rustup target add wasm32-unknown-unknown
  ```
- Node.js 20+ (for running `tests/security.test.mjs`)
- Python 3 (for serving the local demo)

## Development workflow

Run the Rust checks inside `engine/`:

```sh
cd engine
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Build the WebAssembly binary and native release library from the repository root:

```sh
./build.sh
```

Run the web security and wrapper tests:

```sh
node --test tests/security.test.mjs
```

Preview the demo locally:

```sh
python3 -m http.server 4747 --bind 127.0.0.1 --directory .
```

Then open <http://127.0.0.1:4747/web/>.

## Pull requests

- Keep `engine/` zero-dependency.
- Ensure `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, the `wasm32-unknown-unknown` build, and `node --test tests/security.test.mjs` all pass.
- If you modify `engine/`, rebuild `web/boxbot.wasm` with `./build.sh` so the committed binary stays in sync.
