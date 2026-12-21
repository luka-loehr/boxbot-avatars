![Boxbot](docs/assets/banner.png)

# Boxbot Avatars

[![CI](https://github.com/luka-loehr/boxbot-avatars/actions/workflows/ci.yml/badge.svg)](https://github.com/luka-loehr/boxbot-avatars/actions/workflows/ci.yml)
[![Engine](https://img.shields.io/badge/engine-Rust-b7410e?style=flat)](engine)
[![Web](https://img.shields.io/badge/web-WebAssembly-654ff0?style=flat)](web)
[![Apple](https://img.shields.io/badge/apple-Swift-f05138?style=flat)](swift)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat)](LICENSE)

Zero-dependency animated box avatars for AI assistants, agents, and bots. One Rust engine computes the physics, expressions, and geometry, compiling to a 74 KB WebAssembly module, a Swift/CoreGraphics wrapper, and a C FFI static library.

**Live demo:** [boxbot-avatars.lukaloehr.com](https://boxbot-avatars.lukaloehr.com)

## Highlights

- **Readable states without text:** `asleep`, `idle`, `listening`, `thinking`, `working`, `talking`, `delivering`, `done`, `stuck`, and `asking`, plus 18 additive gestures.
- **Zero dependencies:** pure Rust (`engine/`) with no external crates, compiling to a ~74 KB `.wasm` binary and a native static library (`libboxbot.a`).
- **One engine, any renderer:** emits a flat `f32` display list of cubic Bezier paths and paint commands in a `0..1` square. Replaying it takes ~40 lines in Canvas 2D, CoreGraphics, or any other 2D graphics API.
- **Deterministic identity and sync:** an FNV-1a hash of a bot ID assigns consistent color, shape, and idle personality across devices, and `sync()` locks procedural motion to a server clock.
- **Quiet by default:** reduced motion is enabled out of the box; full motion is opt-in.

## Quickstart

### Web (ESM + WebAssembly)

Copy `web/boxbot.js` and `web/boxbot.wasm` into your project:

```js
import { BoxBot } from './boxbot.js';

const bot = new BoxBot(document.querySelector('#avatar'), {
  id: 'kiste',
  size: 160,
  state: 'idle',
  motion: 'auto',
});

bot.setState('working');
bot.play('nod');
bot.setMouth(0.6); // 0..1 audio level while talking
```

Or use the custom element directly in HTML:

```html
<box-bot bot-id="kiste" state="working" size="96"></box-bot>
```

### Swift (iOS and macOS)

Build the native static library, include `engine/include/boxbot.h` as your bridging header, and add `swift/BoxBot.swift`:

```sh
cargo build --release --manifest-path engine/Cargo.toml
```

```swift
let bot = BoxBot(id: "kiste", state: "idle")
bot.setState("working")

// Every frame:
bot.step(dt)
bot.draw(in: cgContext, size: 160)
```

### Rust / C FFI

Link `libboxbot.a` (or use the `boxbot` crate directly from `engine/`) with `engine/include/boxbot.h`:

```c
#include "boxbot.h"

boxbot_t *bot = boxbot_new(42, 2); // seed, state index
boxbot_use_identity(bot, 42);
boxbot_step(bot, 1.0f / 60.0f);

const float *ops = boxbot_draw(bot);
uint32_t len = boxbot_draw_len(bot);
// Replay ops[0..len] with your 2D renderer
boxbot_free(bot);
```

## Architecture

```
engine/ (Rust, zero deps)
  |-- states, springs, 72-point jelly body, rigid hat, face layout
  |-- emits flat f32 display list in 0..1 coordinates
  |
  +--> wasm32-unknown-unknown --> web/boxbot.wasm (~74 KB) + web/boxbot.js (Canvas 2D)
  +--> libboxbot.a + boxbot.h --> swift/BoxBot.swift (CoreGraphics)
  +--> C FFI (boxbot.h)       --> any native platform (Android, desktop, embedded)
```

| Directory | Contents |
| --- | --- |
| [`engine/`](engine) | Zero-dependency Rust engine, C FFI (`include/boxbot.h`), tests, and frame benchmark. |
| [`web/`](web) | `boxbot.js` loader/renderer, compiled `boxbot.wasm`, and the interactive demo site. |
| [`swift/`](swift) | `BoxBot.swift` CoreGraphics wrapper and `render-check.swift` PNG verification tool. |
| [`docs/boxbot.md`](docs/boxbot.md) | Full reference for states, gestures, styles, display list opcodes, and invariants. |
| [`tests/`](tests) | Automated security header and web wrapper checks. |

## Building locally

Requires Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`):

```sh
./build.sh                                                 # runs tests, builds web/boxbot.wasm and native release
python3 -m http.server 4747 --bind 127.0.0.1 --directory . # open http://127.0.0.1:4747/web/
node --test tests/security.test.mjs                        # verify web wrapper and security headers
```

See [docs/boxbot.md](docs/boxbot.md) for the full engine and API reference, and [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines.

## License

MIT License. Copyright (c) 2026 [Luka Löhr](https://github.com/luka-loehr). See [LICENSE](LICENSE).
