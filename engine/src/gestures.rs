//! Gestures: short additive layers. Each starts and ends at zero.

use super::*;

pub const G_HOP: u8 = 0;
pub const G_CHEER: u8 = 1;
pub const G_NOD: u8 = 2;
pub const G_SHAKE: u8 = 3;
pub const G_WIGGLE: u8 = 4;
pub const G_BROW: u8 = 5;
pub const G_TILT: u8 = 6;
pub const G_PEEK: u8 = 7;
pub const G_STRETCH: u8 = 8;
pub const G_SURPRISE: u8 = 9;
pub const G_GIGGLE: u8 = 10;
pub const G_YAWN: u8 = 11;
pub const G_WINK: u8 = 12;
pub const G_SNEEZE: u8 = 13;
pub const G_SIGH: u8 = 14;
pub const G_SLOWBLINK: u8 = 15;
pub const G_BLINK: u8 = 16;
pub const G_DBLINK: u8 = 17;
// the ones below are the engine's own reactions
pub const G_PERK: u8 = 18;
pub const G_READY: u8 = 19;
pub const G_PRESENT: u8 = 20;
pub const G_STIR: u8 = 21;
pub const G_TICKLE: u8 = 22;
pub(crate) const NG: usize = 23;

pub(crate) static GESTURES: [(&[u8], f32); NG] = [
    (b"hop\0", 0.72),
    (b"cheer\0", 1.3),
    (b"nod\0", 0.62),
    (b"shake\0", 0.78),
    (b"wiggle\0", 0.8),
    (b"brow\0", 0.5),
    (b"tilt\0", 1.0),
    (b"peek\0", 1.2),
    (b"stretch\0", 1.6),
    (b"surprise\0", 0.62),
    (b"giggle\0", 0.95),
    (b"yawn\0", 1.25),
    (b"wink\0", 0.46),
    (b"sneeze\0", 0.95),
    (b"sigh\0", 1.2),
    (b"slowblink\0", 0.95),
    (b"blink\0", 0.0),
    (b"dblink\0", 0.0),
    (b"perk\0", 0.55),
    (b"ready\0", 0.44),
    (b"present\0", 0.62),
    (b"stir\0", 1.15),
    (b"tickle\0", 1.5),
];

pub(crate) fn gesture(g: u8, u: f32, o: &mut Pose) {
    match g {
        G_HOP => {
            let v = clamp((u - 0.2) / 0.5, 0.0, 1.0);
            o[Y] -= 34.0 * (PI * v).sin();
            o[SQ] += 0.16 * hold(u, 0.0, 0.14, 0.14, 0.24) - 0.09 * bell(v) + 0.17 * hold(u, 0.7, 0.76, 0.76, 1.0);
        }
        G_CHEER => {
            let v1 = clamp((u - 0.1) / 0.36, 0.0, 1.0);
            let v2 = clamp((u - 0.52) / 0.3, 0.0, 1.0);
            o[Y] -= 38.0 * (PI * v1).sin() + 20.0 * (PI * v2).sin();
            o[SQ] += 0.15 * hold(u, 0.0, 0.07, 0.07, 0.14) - 0.09 * bell(v1) + 0.16 * hold(u, 0.46, 0.5, 0.5, 0.6) - 0.06 * bell(v2)
                + 0.13 * hold(u, 0.82, 0.86, 0.86, 1.0);
            o[TILT] += 0.07 * (u * TAU * 2.0).sin() * bell(u);
        }
        G_NOD => {
            let d = (u * TAU).sin().abs() * bell(u).sqrt();
            o[Y] += 3.5 * d;
            o[SQ] += 0.05 * d;
            o[GY] += 0.45 * d;
            o[LD] += 2.0 * d;
        }
        G_SHAKE => {
            let s = (u * TAU * 3.0).sin() * bell(u).powf(0.6);
            o[LEAN] += 6.0 * s;
            o[TILT] -= 0.05 * s;
            o[GX] -= 0.3 * s;
        }
        G_WIGGLE => {
            let s = (u * TAU * 2.0).sin() * bell(u);
            o[TILT] += 0.09 * s;
            o[LEAN] += 3.0 * s;
        }
        // the hat hops up for a moment, like raised brows
        G_BROW => {
            let b = bell(u);
            o[LD] -= 6.0 * b;
            o[ES] += 0.05 * b;
        }
        // the head tilt of a curious animal
        G_TILT => {
            let e = hold(u, 0.0, 0.22, 0.62, 1.0);
            o[TILT] += 0.13 * e;
            o[LEAN] += 2.0 * e;
            o[EA] -= 0.12 * e;
            o[LD] -= 2.0 * e;
            o[ES] += 0.04 * e;
        }
        // a look to one side and then the other
        G_PEEK => {
            let s = (u * TAU).sin() * bell(u).sqrt();
            o[GX] += 0.95 * s;
            o[LEAN] += 4.0 * s;
            o[TILT] += 0.03 * s;
            o[LD] -= 2.0 * bell(u);
        }
        // long and low first, then tall, eyes squeezed shut
        G_STRETCH => {
            let low = hold(u, 0.0, 0.18, 0.3, 0.45);
            let tall = hold(u, 0.38, 0.55, 0.75, 1.0);
            o[SQ] += 0.15 * low - 0.17 * tall;
            o[Y] -= 3.0 * tall;
            o[EO] -= 1.6 * hold(u, 0.2, 0.42, 0.78, 0.94);
            o[MO] += 0.3 * tall;
            o[MC] -= 0.2 * tall;
            o[LD] -= 4.0 * tall;
        }
        G_SURPRISE => {
            let e = hold(u, 0.0, 0.08, 0.25, 1.0);
            o[SQ] -= 0.13 * e;
            o[Y] -= 7.0 * e;
            o[LD] -= 8.0 * e;
            o[EO] += 0.4 * e;
            o[EB] += 0.15 * e;
            o[ES] += 0.14 * e;
            o[MO] += 0.55 * e;
            o[MW] -= 0.45 * e;
            o[MC] -= 0.3 * e;
        }
        G_GIGGLE => {
            let e = hold(u, 0.0, 0.12, 0.7, 1.0);
            let j = (u * TAU * 4.5).sin().abs();
            o[Y] -= 3.5 * j * e;
            o[SQ] += 0.03 * j * e;
            o[LD] -= (2.0 + 2.0 * j) * e;
            o[EB] -= 1.5 * e;
            o[MC] += 0.5 * e;
            o[MO] += 0.35 * e;
            o[BLUSH] += 0.5 * e;
        }
        G_YAWN => {
            let b = bell(u);
            let b2 = b * b;
            o[MO] += 0.95 * b2;
            o[MW] -= 0.2 * b2;
            o[MC] -= 0.45 * b2;
            o[EO] -= 1.5 * b2;
            o[LD] -= 4.0 * b;
            o[SQ] -= 0.07 * b;
            o[Y] -= 2.0 * b;
        }
        G_WINK => {
            let b = bell(u);
            o[EOR] -= 2.2 * b;
            o[MC] += 0.25 * b;
            o[TILT] += 0.04 * b;
        }
        // a breath in, eyes narrowing, then a snap forward
        G_SNEEZE => {
            let inhale = hold(u, 0.0, 0.3, 0.42, 0.5);
            let snap = hold(u, 0.46, 0.5, 0.52, 0.8);
            let shut = hold(u, 0.44, 0.5, 0.62, 0.82);
            o[SQ] += -0.08 * inhale + 0.2 * snap;
            o[Y] += -3.0 * inhale + 2.0 * snap;
            o[LD] += -4.0 * inhale + 3.0 * snap;
            o[EO] -= 0.5 * inhale;
            o[EOL] -= 2.3 * shut;
            o[EOR] -= 2.3 * shut;
            o[MO] += 0.25 * inhale + 0.4 * hold(u, 0.46, 0.5, 0.52, 0.64);
            o[MW] -= 0.3 * inhale;
            o[TILT] += 0.03 * (u * TAU * 4.0).sin() * hold(u, 0.5, 0.56, 0.7, 1.0);
        }
        G_SIGH => {
            let b = bell(u);
            o[SQ] += 0.07 * b;
            o[MO] += 0.22 * b;
            o[MW] -= 0.2 * b;
            o[EO] -= 0.3 * b;
            o[LD] += 1.5 * b;
        }
        // the slow blink a cat gives someone it trusts
        G_SLOWBLINK => {
            let c = hold(u, 0.0, 0.38, 0.52, 1.0);
            o[EOL] -= 2.3 * c;
            o[EOR] -= 2.3 * c;
            o[MC] += 0.18 * c;
            o[LD] += 1.2 * c;
        }
        // noticing someone: the hat lifts and it gives a little bounce
        G_PERK => {
            let b = bell(u);
            o[LD] -= 5.0 * b;
            o[Y] -= 5.0 * bell(u / 0.7);
            o[SQ] -= 0.05 * b;
            o[ES] += 0.06 * b;
            o[MC] += 0.2 * b;
        }
        G_READY => {
            o[SQ] += 0.11 * bell(u / 0.5) - 0.06 * bell((u - 0.4) / 0.6);
            o[LD] += 3.0 * bell(u);
        }
        G_PRESENT => {
            o[SQ] += 0.12 * bell(u / 0.35) - 0.1 * bell((u - 0.3) / 0.7);
        }
        // poked in its sleep: the hat lifts a little and one eye opens
        G_STIR => {
            let e = hold(u, 0.0, 0.18, 0.6, 1.0);
            o[EOL] += 0.95 * e;
            o[LD] -= 4.5 * e;
            o[MC] -= 0.1 * e;
        }
        // poked three times in a row: it cannot stop laughing
        G_TICKLE => {
            let e = hold(u, 0.0, 0.08, 0.8, 1.0);
            let j = (u * TAU * 6.0).sin().abs();
            let s = (u * TAU * 5.0).sin();
            o[Y] -= 4.0 * j * e;
            o[TILT] += 0.07 * s * e;
            o[LEAN] += 3.0 * s * e;
            o[LD] -= 3.0 * e;
            o[EB] -= 1.5 * e;
            o[MC] += 0.55 * e;
            o[MO] += 0.45 * e;
            o[BLUSH] += 0.5 * e;
        }
        _ => {}
    }
}
