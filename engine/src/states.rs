//! The states: each is a target pose plus a looping motion.

use super::*;

pub const ASLEEP: u8 = 0;
pub const WAKING: u8 = 1;
pub const IDLE: u8 = 2;
pub const LISTENING: u8 = 3;
pub const THINKING: u8 = 4;
pub const WORKING: u8 = 5;
pub const TALKING: u8 = 6;
pub const DELIVERING: u8 = 7;
pub const DONE: u8 = 8;
pub const STUCK: u8 = 9;
pub const ASKING: u8 = 10;
pub(crate) const NS: usize = 11;

#[derive(Clone, Copy)]
pub(crate) enum Gaze {
    /// Follows the pointer, a look target, or wanders.
    Free,
    /// Looks at the look target, or down at where someone is typing.
    Attention,
    Fixed(f32, f32),
}

pub(crate) struct StateDef {
    pub(crate) name: &'static [u8],
    pub(crate) pose: &'static [(usize, f32)],
    pub(crate) speed: f32,
    pub(crate) fade: f32,
    pub(crate) gaze: Gaze,
    pub(crate) blink: f32,
    pub(crate) social: bool,
    pub(crate) fidget: bool,
    pub(crate) enter: u8,
    /// Seconds after which the state hands over to `next`. Zero: it stays.
    pub(crate) once: f32,
    pub(crate) next: u8,
}

pub(crate) const NONE: u8 = 255;

pub(crate) const fn st(name: &'static [u8], pose: &'static [(usize, f32)], gaze: Gaze, blink: f32) -> StateDef {
    StateDef { name, pose, speed: 1.0, fade: 0.16, gaze, blink, social: false, fidget: false, enter: NONE, once: 0.0, next: IDLE }
}

pub(crate) const P_ASLEEP: &[(usize, f32)] =
    &[(SQ, 0.1), (RD, 10.0), (LD, 9.0), (EO, -0.28), (EB, 0.28), (ES, 0.96), (MC, 0.2), (MW, 0.55), (BLUSH, 0.42), (TILT, 0.045), (LEAN, 1.5)];
pub(crate) const P_WAKING: &[(usize, f32)] = &[(SQ, -0.1), (LD, -6.0), (EO, 1.15), (MC, 0.1), (Y, -3.0)];
pub(crate) const P_LISTENING: &[(usize, f32)] =
    &[(SQ, -0.05), (LD, -5.5), (EO, 1.18), (EB, 1.05), (ES, 1.07), (MC, 0.2), (MW, 0.6), (Y, -2.0), (TILT, -0.015)];
pub(crate) const P_THINKING: &[(usize, f32)] =
    &[(TILT, 0.085), (LEAN, 3.0), (LD, -3.0), (EA, 0.2), (EO, 0.92), (MC, -0.05), (MW, 0.46), (MX, 6.0), (BLUSH, 0.2)];
pub(crate) const P_WORKING: &[(usize, f32)] =
    &[(LD, 6.0), (EO, 0.74), (EB, 0.86), (ET, 0.12), (MC, 0.15), (MW, 0.58), (TG, 1.0), (SQ, 0.03), (BLUSH, 0.38)];
pub(crate) const P_TALKING: &[(usize, f32)] = &[(LD, -1.0), (EO, 1.02), (EB, 0.86), (MC, 0.5), (BLUSH, 0.36)];
pub(crate) const P_DELIVERING: &[(usize, f32)] =
    &[(SQ, -0.09), (LD, -7.0), (EO, 1.05), (EB, 0.2), (MC, 0.95), (MO, 0.5), (MW, 1.05), (BLUSH, 0.78), (Y, -3.0)];
pub(crate) const P_DONE: &[(usize, f32)] = &[(LD, -5.0), (EO, 0.78), (EB, -0.6), (MC, 1.0), (MO, 0.62), (MW, 1.1), (BLUSH, 0.88)];
pub(crate) const P_STUCK: &[(usize, f32)] =
    &[(SQ, 0.12), (RD, 6.0), (LD, 3.0), (EO, 0.86), (EB, 0.92), (ET, -0.14), (ES, 0.96), (MC, -0.8), (MW, 0.76), (BLUSH, 0.0), (TILT, -0.035)];
pub(crate) const P_ASKING: &[(usize, f32)] =
    &[(TILT, 0.1), (LEAN, 2.0), (LD, -4.0), (EA, -0.16), (EO, 1.12), (ES, 1.04), (MC, 0.38), (MO, 0.26), (MW, 0.62), (Y, -2.0), (BLUSH, 0.42)];

pub(crate) static STATES: [StateDef; NS] = [
    // curled up: low, round, hat pulled down to the closed eyes
    StateDef { speed: 0.5, fade: 0.45, enter: G_YAWN, ..st(b"asleep\0", P_ASLEEP, Gaze::Fixed(0.0, 0.25), 0.0) },
    StateDef { speed: 1.15, enter: G_YAWN, once: 0.95, ..st(b"waking\0", P_WAKING, Gaze::Fixed(0.0, -0.1), 0.0) },
    StateDef { social: true, fidget: true, ..st(b"idle\0", &[], Gaze::Free, 1.0) },
    // ears up: taller, hat lifted, big eyes on whoever is typing
    StateDef { social: true, enter: G_PERK, ..st(b"listening\0", P_LISTENING, Gaze::Attention, 0.6) },
    // head to one side, one eye wider than the other, looking up and away
    st(b"thinking\0", P_THINKING, Gaze::Fixed(-0.62, -0.75), 0.7),
    // head down: hat low, eyes narrowed on the work, a steady beat
    StateDef { enter: G_READY, ..st(b"working\0", P_WORKING, Gaze::Fixed(0.0, 0.7), 0.35) },
    StateDef { social: true, ..st(b"talking\0", P_TALKING, Gaze::Free, 0.9) },
    // proud: tall, hat high, smiling eyes
    StateDef { enter: G_PRESENT, ..st(b"delivering\0", P_DELIVERING, Gaze::Fixed(0.0, -0.2), 0.5) },
    StateDef { enter: G_CHEER, once: 1.55, ..st(b"done\0", P_DONE, Gaze::Fixed(0.0, 0.0), 0.0) },
    // slumped: low and soft, sad eyes
    StateDef { speed: 0.8, enter: G_SHAKE, ..st(b"stuck\0", P_STUCK, Gaze::Fixed(0.12, 0.5), 0.6) },
    // head tilted, looking right at you
    StateDef { social: true, enter: G_PERK, ..st(b"asking\0", P_ASKING, Gaze::Free, 0.9) },
];

pub(crate) const BEAT: f32 = TAU * 3.0; // working rhythm, radians per second

/// The looping motion of a state, added on top of its pose.
pub(crate) fn state_loop(s: u8, t: f32, o: &mut Pose, voice: f32) {
    match s {
        ASLEEP => {
            let b = (t * 1.4).sin();
            o[SQ] -= 0.035 * b;
            o[LD] -= 1.6 * b.max(0.0);
            o[MO] += 0.13 * (-b).max(0.0);
            o[MW] -= 0.12 * (-b).max(0.0);
            o[TILT] += 0.006 * (t * 0.6).sin();
        }
        IDLE => {
            o[SQ] += 0.012 * (t * 2.1).sin();
            o[LD] -= 0.6 * (t * 2.1 + 0.5).sin();
        }
        LISTENING => {
            o[Y] -= (t * 3.0).sin();
            o[TILT] += 0.015 * (t * 1.6).sin();
            o[LD] += 0.5 * (t * 2.3).sin();
        }
        THINKING => {
            let s = (t * 1.7).sin();
            o[TILT] += 0.025 * s;
            o[LEAN] += 2.0 * s;
            o[EA] += 0.04 * (t * 1.1).sin();
            o[GX] += 0.14 * (t * 1.25).cos();
            o[GY] += 0.1 * (t * 1.25).sin();
            o[MX] += 1.2 * (t * 0.8).sin();
        }
        WORKING => {
            let p = t * BEAT;
            o[Y] -= 4.0 * (0.5 - 0.5 * p.cos());
            o[SQ] += 0.04 * p.cos();
            o[TILT] += 0.03 * (p / 2.0).sin();
            o[LEAN] += 2.2 * (p / 2.0).sin();
            o[GX] += 0.3 * (p / 4.0).sin();
            o[LD] += 0.8 * p.sin();
        }
        TALKING => {
            let e = voice;
            o[MO] += 0.62 * e;
            o[MW] += -0.16 * e + 0.08 * (t * 5.3).sin();
            o[MC] -= 0.2 * e;
            o[Y] -= 1.6 * e;
            o[LD] -= 2.2 * e;
            o[SQ] -= 0.02 * e;
            o[TILT] += 0.02 * (t * 1.6).sin();
        }
        DELIVERING => {
            o[Y] -= 2.2 * (t * 2.6).sin();
            o[SQ] += 0.014 * (t * 2.6 + 1.0).sin();
            o[TILT] += 0.025 * (t * 1.3).sin();
        }
        DONE => {
            o[TILT] += 0.04 * (t * 9.0).sin();
        }
        STUCK => {
            let s = (t * 2.1).sin();
            o[LEAN] += 2.0 * s;
            o[TILT] += 0.02 * s;
            o[MC] += 0.06 * (t * 5.0).sin();
            let sigh = (t * TAU / 3.6).sin().max(0.0).powi(8);
            o[SQ] += 0.05 * sigh;
            o[MO] += 0.2 * sigh;
        }
        ASKING => {
            let u = (t * 0.87) % 1.0; // a small "hey" hop now and then
            let up = bell(u / 0.42);
            o[Y] -= 6.0 * up;
            o[SQ] += 0.05 * hold(u, 0.42, 0.47, 0.47, 0.6) - 0.035 * up;
            o[TILT] += 0.012 * (t * 2.0).sin();
        }
        _ => {}
    }
}
