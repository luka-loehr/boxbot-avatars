# Boxbot: the avatar engine

The avatar of a bot: a soft box with a rigid hat, its lid. Nothing around it: no shadow, no particles. It shows what the bot is doing through its body, its hat, its eyes, and its mouth.

One engine draws it everywhere. The engine is a small Rust library with no dependencies. It holds no platform code: it takes time and input and returns a display list, and each platform replays that list with a few dozen lines.

| Part | What it is |
| --- | --- |
| `engine/` | The engine (Rust). States, springs, the jelly body, the rigid hat, the face layout, the display list, and the C interface (`include/boxbot.h`). |
| `web/` | `boxbot.js` (loader and Canvas renderer), `boxbot.wasm` (the engine, about 74 KB), and the demo page. |
| `swift/` | `BoxBot.swift` (CoreGraphics renderer for iOS and macOS) and `render-check.swift`. |
| `tools/` | `art.mjs` renders the OG image, banner, and favicon from the engine; `check.mjs` drives the demo page in Chrome. |

## Try it

The live demo runs at <https://boxbot-avatars.lukaloehr.com>. To run it locally:

```sh
python3 -m http.server 4747 --bind 127.0.0.1 --directory .
```

Open <http://127.0.0.1:4747/web/>. Every state and gesture has a button. The page starts with reduced motion enabled; untick it for the full performance. "Interrupt 40x" changes state every 150 ms to show that nothing jumps. The checker background shows that only the avatar is drawn.

`web/sheet.html` renders stills for checking a change by eye: `?mode=states`, `big`, `wake`, `gestures`, `family` (every shape in every state), `chain`; add `&style=hatFoot:0.5,eyes:1.2` or `&hat=turn`.

## Use it on the web

```js
import { BoxBot } from './boxbot.js';

const bot = new BoxBot(element, { size: 160 });                 // an orange cube
const own = new BoxBot(element, { color: '#2f9cf0', shape: 'soft' });
const same = new BoxBot(element, { id: 'kiste' });              // color and shape come from the id

bot.setState('working');
bot.play('nod');
bot.lookAt(x, y);        // or let the eyes follow the pointer
bot.setMouth(level);     // lip sync from audio, 0..1, every frame
bot.set({ blush: true, tongue: true });   // both are off by default
bot.set({ motion: 'full' });               // reduced motion is the default
bot.set({ levelHat: false });              // the hat turns with the box; level is the default
bot.set({ style: { hatRound: 1, hatFoot: 0.4, shadow: false, eyes: 1.2 } });
bot.style;                                 // { width, height, corner, hat, hatRound, ... } as it is now
bot.on('state', ({ state, previous }) => {});
```

Or as an element: `<box-bot bot-id="kiste" state="working" size="96"></box-bot>`.

**States:** `asleep`, `idle`, `listening`, `thinking`, `working`, `talking`, `delivering`, `done`, `stuck`, `asking`. A sleeping bot passes through `waking` (about a second) before any other state. `done` returns to `idle` by itself.

**Gestures:** `hop`, `cheer`, `nod`, `shake`, `wiggle`, `brow`, `tilt`, `peek`, `stretch`, `surprise`, `giggle`, `yawn`, `wink`, `sneeze`, `sigh`, `slowblink`, `blink`, `dblink`. The engine has five reactions of its own besides (`perk`, `ready`, `present`, `stir`, `tickle`); they are not in the list an app may play.

**Look:** twelve named colors (`BoxBot.COLORS`, orange first) or any hex value; dark boxes get light eyes. Five shapes: `cube`, `tall`, `wide`, `soft`, `crate`. `compact: true` centers it for small slots such as a chat list, where it also hops less. `blush` and `tongue` are optional details.

**Style:** every part of the look can be adjusted. A shape is a preset of all of these, so choose the shape first and adjust from there. Values are kept in range (`BoxBot.STYLE` lists them with their ranges):

| Name | Range | What it is |
| --- | --- | --- |
| `width`, `height` | 80..150, 70..130 | the box, hat included |
| `corner` | 0..1 | the box's bottom corners, as a share of half its width |
| `hat` | 0.12..0.4 | the hat's height, as a share of the box's |
| `hatRound` | 0..1 | the hat's top corners, as a share of its height |
| `hatFoot` | 0..1 | the hat's bottom corners, as a share of its height (what the top corners leave) |
| `overhang` | 0..8 | how far the hat reaches past the box on each side; never less than its bottom corners' radius, so the box never shows in the notch under them |
| `shadow` | 0 or 1 | the shadow line under the hat; off by default |
| `eyes`, `eyeGap` | 0.6..1.5, 0.6..1.4 | eye size, and how far apart the eyes are |
| `mouth` | 0.5..1.6 | mouth size |
| `line` | 0.5..1.6 | the weight of the lines of the eyes and the mouth |

Whatever the style, nothing of the box ever shows beside or above the hat (the box is drawn only below the hat's bottom edge), the eyes stay apart and inside the box, and if a big face does not fit a flat box, the eyes, the mouth, and their lines shrink together until it does. In Swift: `setStyle("hat_round", 1)`; in C: `boxbot_set_style(bot, index, value)` with the names from `boxbot_style_name`.

**Hat:** the level hat is the default. The hat stays parallel to the ground while the box tilts and grows just enough to cover both top corners, and the face sits lower, in the middle of the box below the hat. `levelHat: false` (`setLevelHat(false)`, `boxbot_set_level_hat(bot, 0)`) gives the turning hat: it tilts with the box and the face sits a little higher.

**Motion:** reduced motion is the default, in the engine and in every wrapper. Poses and expressions change as usual and it still blinks, follows the pointer, and reacts to a poke or a stroke, but loops are gentle, hops are small, and it does not fidget on its own. `motion: 'full'` switches the whole performance on; `motion: 'auto'` gives full motion unless the system asks for less. In Swift and C that is `setReducedMotion(false)` / `boxbot_set_reduced_motion(bot, 0)`.

**Server-clock sync:** `boxbot_sync(bot, server_ms, state, state_since_ms)` (Web: `bot.sync(serverMs, state, stateSinceMs)`; Swift: `bot.sync(serverMs:state:stateSinceMs:)`) computes breathing, state loops, blinks, micro-saccades, and idle fidgets deterministically from `(seed, server_ms, state_since_ms)`, so multiple devices render the exact same frame without streaming animation data.

**What it does by itself** (the idle fidgets need full motion):

- It blinks (the right eye a hair late), and its eyes are never perfectly still.
- Idle, it glances around, lifts its lid, tilts its head, peeks to both sides, stretches, sneezes now and then, and yawns after a while.
- It watches a moving pointer and loses interest when the pointer rests. When someone comes close after a while away, it perks up.
- Left alone for 40 seconds, it gets heavy-eyed.
- Poked, it dents, startles, and giggles. Poked three times in a row, it cannot stop laughing. Asleep, it only opens one eye.
- Stroked, it melts, closes its eyes, and purrs.

## Use it in Swift

Link `libboxbot.a` (build it for the platform with `cargo build --release --target <target>`), add `engine/include/boxbot.h` as the bridging header, and add `swift/BoxBot.swift`.

```swift
let bot = BoxBot(id: "kiste")
bot.setState("working")
// every frame:
bot.step(dt)
bot.draw(in: context, size: 160)   // origin at the top left
```

`swift/render-check.swift` renders every state to a PNG through CoreGraphics; its header says how to build it.

## Any other platform

The C interface in `engine/include/boxbot.h` is all there is. A renderer walks the display list, a flat `float` buffer in a `0..1` square:

| Command | Arguments | Meaning |
| --- | --- | --- |
| 1 | | start a new path (`BOXBOT_BEGIN`) |
| 2 | `x y` | move to (`BOXBOT_MOVE`) |
| 3 | `x y` | line to (`BOXBOT_LINE`, not emitted, see below) |
| 4 | `cx cy x y` | quadratic curve (`BOXBOT_QUAD`, not emitted, see below) |
| 5 | `c1x c1y c2x c2y x y` | cubic curve (`BOXBOT_CUBIC`) |
| 6 | | close the sub-path (`BOXBOT_CLOSE`) |
| 7 | `r g b a` | fill the current path, keeping it current (`BOXBOT_FILL`) |
| 8 | `r g b a width` | stroke it with round joins and caps (`BOXBOT_STROKE`) |
| 9 | | save the clip (`BOXBOT_SAVE`) |
| 10 | | restore the clip (`BOXBOT_RESTORE`) |
| 11 | | intersect the clip with the current path (`BOXBOT_CLIP`) |

Positions and line widths are fractions of the frame, so multiply by the size in pixels.

**Every coordinate stays close to the frame.** Nothing in the list reaches more than three frame widths out of the `0..1` square, not even the clip under the hat, which is never seen. A renderer that works in 32-bit floats (SwiftUI's canvas is one) keeps its sub-pixel precision only near the frame: given a path that reaches far outside, it puts that path's edges a pixel or two off, and a thin light line shows between the hat and the box. A test checks every frame of every look.

**Everything is a cubic Bezier curve.** Every segment the engine emits is command 5: the box, the hat, the eyes, the mouth, the cheeks, the tongue, the highlights, even the straight edges of the hat and the clip under it. A straight edge is a cubic with its handles a third and two thirds along it; the mouth's curves are quadratics raised to the cubic that traces exactly the same curve. So every renderer draws one curve type, smoothed the same way along every edge. Commands 3 and 4 stay in the format for other producers; a renderer should still handle them. A test checks every frame of every look. Android has no wrapper yet: the engine compiles for `aarch64-linux-android`, and a wrapper is a JNI shim plus this loop on `android.graphics.Canvas`.

## How it moves

- **A state is a target pose plus a looping motion.** Every pose value sits on its own spring, and every loop fades in and out by weight. Any state can interrupt any other at any moment and the change stays continuous.
- **Gestures are additive.** Each starts and ends at zero, so they layer on any state. A gesture already under way is not started again on top of itself.
- **The body is jelly.** Its outline is a ring of 72 points on springs. When the body speeds up, lands, or is poked, the outline lags and wobbles.
- **The body is drawn as smooth curves.** Each round corner gets 7 of those points whatever its size, so a small corner is as round as a big one; the rest are spread along the straight parts. Between each pair of points the engine draws one cubic Bezier curve. Each handle points along the box's true direction at its point (straight along a side, along the circle on a corner), turned by however much the wobble has turned the outline there, and reaches a third of the way to the next point. At rest that is exact: sides stay straight and corners are circles. A test samples the drawn curves of every shape, including the sharpest and roundest corners, and checks they never stray more than 0.05 units (of a box about 110 wide) from the exact rounded box.
- **The hat is rigid.** It is a cap drawn over the body: a straight bottom edge, sides at a right angle to it, its own round corners at the top and slightly rounded ones at the bottom, a small overhang. It never bends. It rides on the wobbling body as one piece and moves up and down: it lifts like raised brows and sinks toward the eyes. It has weight: it presses down on take-off and floats at the top of a jump.
- **The level hat stays level.** By default the hat does not turn with the box. Its bottom edge sits at the lower of the box's two top corners. Only its width changes: it is as wide as the box where the box's sides meet that edge, plus its overhang. Its height never changes. With the turning hat it turns with the box instead and keeps its size.
- **Above the hat's bottom edge there is only the hat.** The box is drawn below that edge only, so however the box tilts or wobbles and however round the hat is, nothing of the box shows beside or above it. It reaches 1.5 units up under the hat, so the two overlap and no seam shows where they meet.
- **The box does not shear.** It leans by turning and shifting, never by skewing, so the head keeps its form in every pose.
- **The face makes room for itself.** At rest, the gap from the hat to the top of the eyes equals the gap from the bottom of the mouth to the bottom of the box. Every frame the engine checks the whole top edge of both eyes, slant and size included, against where the hat really is on screen. The eyes push the hat up; when it is tight, the gap under the hat closes to a minimum first, and only when the hat has gone as far as it goes does the face give way. The mouth stays below the eyes and above the chin; if even a closed mouth would reach the chin, the whole face moves up.

## Four promises, each with a test

`cargo test` runs every state, gesture, shape, and framing, with both hats and eight styles at the edges of their ranges, for several minutes of simulated time and checks that:

1. the hat that reaches the screen is always a cap of the same height: its bottom edge is straight (and level, with the level hat), its sides stand at a right angle to it, the box is clipped along that edge, and where the box meets it the hat spans it;
2. the hat always stays above the eyes, and the eyes above the mouth, measured on screen along the whole outline of the eyes and the mouth;
3. nothing it draws ever leaves the frame: the top of a jump eases off under the ceiling, and the drawing shrinks before it would clip;
4. nothing jumps: stepped in 1/480 s, no point moves further than smooth motion allows.

## Build and test

```sh
./build.sh                 # tests, web/boxbot.wasm, and the native library
node --test tests/security.test.mjs
node tools/art.mjs         # OG image, banner, and favicon (needs the local server and playwright-core)
node tools/check.mjs       # clicks through the demo page in Chrome (same needs)
```

Requires Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`). GitHub Actions runs formatting, clippy, unit tests, the WebAssembly release build, and the security test suite on every push and pull request.

`cargo run --release --example bench` (in `engine/`) prints the cost of a frame; it takes a few microseconds for the step and the display list.

The demo at <https://boxbot-avatars.lukaloehr.com> ships `web/` (without `sheet.html`) via Cloudflare Workers (`wrangler.jsonc`). It makes no third-party requests: the Geist fonts are served from `web/fonts/` under their own license.
