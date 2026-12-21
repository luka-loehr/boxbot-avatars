//! boxbot: animated box characters. No dependencies.
//!
//! The character is a soft box with a rigid hat: the lid. Nothing is drawn
//! around it: no shadow, no particles. Everything it expresses comes from its
//! body, its hat, its eyes and its mouth.
//!
//! The engine holds no platform code. Feed it time and input, and it returns a
//! display list: a flat `f32` buffer of path and paint commands in a 0..1
//! square. Every platform draws that list with about forty lines of code
//! (Canvas on the web, CoreGraphics or SwiftUI on Apple, `android.graphics`
//! on Android), so the motion is identical everywhere.
//!
//! How it moves: a state is a target pose plus a looping motion. Every pose
//! value sits on its own spring and every loop fades by weight, so any state
//! can interrupt any other at any moment and the change stays continuous.
//! Gestures are short additive layers. The body's outline is a ring of points
//! on springs, so it wobbles like jelly when it moves or is poked. The hat
//! never bends and never changes its height: it rides on top of the body as
//! one piece, level with the ground by default, and the box is drawn only
//! below its bottom edge. Every part of the look is adjustable (`STYLE`); the
//! five shapes are presets of it.
//!
//! Four promises, each checked by a test, for every shape and for styles at
//! the edges of their ranges:
//! - the hat is always a cap of the same height: a straight bottom edge, sides
//!   at a right angle to it, and where the box meets that edge the hat spans it;
//! - the hat always stays above the eyes, and the eyes above the mouth;
//! - nothing ever leaves the frame, whatever it is doing;
//! - no state change, gesture or poke makes anything jump.

// The C interface takes raw bot pointers: each must come from `boxbot_new` and not have
// been freed. A null pointer is ignored. That contract is stated once here.
#![allow(clippy::missing_safety_doc)]
// The rig is indexed by named constants, so plain index loops read best.
#![allow(clippy::needless_range_loop)]

use std::f32::consts::{PI, TAU};

/* ---------- display list ---------- */

/// Start a new path.
pub const OP_BEGIN: f32 = 1.0;
/// `x y`
pub const OP_MOVE: f32 = 2.0;
/// `x y`
pub const OP_LINE: f32 = 3.0;
/// `cx cy x y`
pub const OP_QUAD: f32 = 4.0;
/// `c1x c1y c2x c2y x y`
pub const OP_CUBIC: f32 = 5.0;
/// Close the current sub-path.
pub const OP_CLOSE: f32 = 6.0;
/// `r g b a`: fill the current path. The path stays current.
pub const OP_FILL: f32 = 7.0;
/// `r g b a width`: stroke the current path with round joins and caps.
pub const OP_STROKE: f32 = 8.0;
/// Save the clip.
pub const OP_SAVE: f32 = 9.0;
/// Restore the clip.
pub const OP_RESTORE: f32 = 10.0;
/// Intersect the clip with the current path.
pub const OP_CLIP: f32 = 11.0;

/* ---------- constants ---------- */

const RING: usize = 72; // points on the body's outline
const CORNER_PTS: usize = 7; // of those, on each of its four round corners, whatever their size
const GROUND: f32 = 188.0; // y of the floor in the 200 x 200 drawing space
const LIP: f32 = 2.6; // how far the hat overhangs the body on each side
const TUCK: f32 = 6.0; // how far the body reaches up inside the hat (it is never drawn there)
const LIFT_MAX: f32 = 10.0; // how far the eyes may push the hat up before the face gives way
const KAPPA: f32 = 0.552_284_8;
const OVERLAP: f32 = 1.5; // the box reaches this far up under the hat, so no seam shows between them
const EDGE: f32 = 0.03; // the part of the frame the avatar never enters
const BROW_GAP: f32 = 2.2; // the hat's shadow stays this far above the eyes (turning hat)
const LEVEL_GAP: f32 = 5.0; // with the level hat the face sits lower: this much box shows above the eyes
const GAP_MIN: f32 = 2.2; // when it is tight, that gap may close down to this before the face moves down
const SINK_MAX: f32 = 8.0; // a level hat may lift this much further over a tilted box
const FACE_GAP: f32 = 2.0; // the mouth stays this far below the eyes
const CHIN: f32 = 5.0; // the mouth stays this far above the floor of the box

#[inline]
fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline]
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
#[inline]
fn bell(u: f32) -> f32 {
    if u <= 0.0 || u >= 1.0 {
        0.0
    } else {
        (PI * u).sin()
    }
}
/// Rises over [a, b], holds, falls over [c, d]. Zero outside, so it is safe to add.
#[inline]
fn hold(u: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth(a, b, u) * (1.0 - smooth(c, d, u))
}
/// Follows `x` up to most of `limit`, then eases into it and never passes it.
#[inline]
fn soft_cap(x: f32, limit: f32) -> f32 {
    let limit = limit.max(1.0);
    let knee = 0.7 * limit;
    if x <= knee {
        x
    } else {
        knee + (limit - knee) * ((x - knee) / (limit - knee)).tanh()
    }
}

/* ---------- the rig: every animated value ---------- */

const Y: usize = 0; // body lift (negative is up)
const SQ: usize = 1; // squash (+) and stretch (-)
const TILT: usize = 2; // rotation of the whole box, radians
const LEAN: usize = 3; // sideways shift
const RD: usize = 4; // extra rounding of the bottom corners
const LD: usize = 5; // the hat: + sinks toward the eyes, - lifts
const EO: usize = 6; // upper eyelid: 1 open, below -EB closed
const EB: usize = 7; // lower eyelid: 1 open, negative raises it into a happy arc
const ES: usize = 8; // eye size
const ET: usize = 9; // eye slant: + determined, - sad
const EA: usize = 10; // one eye wider than the other: + the left one
const MC: usize = 11; // mouth curve: + smile, - frown
const MO: usize = 12; // mouth open
const MW: usize = 13; // mouth width
const MX: usize = 14; // mouth shift
const TG: usize = 15; // tongue out (drawn only when the tongue is switched on)
const BLUSH: usize = 16; // cheeks (drawn only when the blush is switched on)
const NP: usize = 17; // values that sit on springs
const EOL: usize = 17; // left eyelid offset
const EOR: usize = 18; // right eyelid offset
const GX: usize = 19; // gaze
const GY: usize = 20;
const NA: usize = 21;

type Pose = [f32; NA];

//                              rest   Hz   damping
const PARAMS: [(f32, f32, f32); NP] = [
    (0.0, 3.4, 0.46), // Y
    (0.0, 3.8, 0.42), // SQ
    (0.0, 2.8, 0.5),  // TILT
    (0.0, 2.8, 0.55), // LEAN
    (0.0, 3.0, 0.7),  // RD
    (0.0, 5.0, 0.5),  // LD
    (1.0, 7.5, 0.78), // EO
    (1.0, 6.5, 0.8),  // EB
    (1.0, 5.0, 0.5),  // ES
    (0.0, 5.0, 0.7),  // ET
    (0.0, 5.0, 0.7),  // EA
    (0.45, 5.5, 0.6), // MC
    (0.0, 6.5, 0.62), // MO
    (1.0, 5.5, 0.6),  // MW
    (0.0, 4.5, 0.7),  // MX
    (0.0, 5.0, 0.6),  // TG
    (0.3, 2.5, 0.9),  // BLUSH
];

#[inline]
fn spring(x: &mut f32, v: &mut f32, target: f32, hz: f32, damping: f32, h: f32) {
    let w = TAU * hz;
    *v += (-w * w * (*x - target) - 2.0 * damping * w * *v) * h;
    *x += *v * h;
}

mod bot;
mod c;
mod gestures;
mod list;
mod look;
mod motion;
mod paint;
#[cfg(test)]
mod probes;
mod shape;
mod states;
mod sync;
#[cfg(test)]
mod tests;

pub use bot::*;
pub use c::*;
pub use gestures::*;
pub(crate) use list::*;
pub use look::*;
pub use states::*;
pub(crate) use sync::*;
