//! The bot: what it holds, how it is made, set and told what to do, and how time is fed to it.

use super::*;

/// Where the parts of the face end up once they have made room for each other.
/// All values are in the box's own coordinates (origin at the bottom centre).
#[derive(Clone, Copy, Default)]
pub(crate) struct Layout {
    /// How far the hat sits from its rest height, after the eyes have pushed it up.
    pub(crate) ld: f32,
    /// Shift of the whole face.
    pub(crate) fx: f32,
    pub(crate) fy: f32,
    /// Extra shift of the eyes (and cheeks) with the gaze.
    pub(crate) ex: f32,
    pub(crate) ey: f32,
    /// Upper and lower half-heights of each eye (left, right), before the eye scale.
    pub(crate) top: [f32; 2],
    pub(crate) bottom: [f32; 2],
    /// The mouth: centre, how far it opens.
    pub(crate) mouth_y: f32,
    pub(crate) open: f32,
}

pub struct Bot {
    pub(crate) id_seed: u32,
    pub(crate) rng: u32,
    pub(crate) synced: bool,
    pub(crate) sync_ms: f64,
    pub(crate) state_since_ms: f64,
    pub(crate) look: Look,
    pub(crate) shape: u8,
    pub(crate) geom: Geom,
    pub(crate) compact: bool,
    pub(crate) reduced: bool,
    pub(crate) blush: bool,
    pub(crate) tongue: bool,
    pub(crate) level: bool,
    pub(crate) style: [f32; NSTYLE],

    pub(crate) state: u8,
    pub(crate) queued: u8,
    pub(crate) state_time: f32,
    pub(crate) time: f32,
    pub(crate) idle_for: f32,

    pub(crate) x: [f32; NP],
    pub(crate) v: [f32; NP],
    pub(crate) gaze: [f32; 4], // x, vx, y, vy
    pub(crate) attn: [f32; 2],
    pub(crate) pet: [f32; 2],
    pub(crate) pet_energy: f32,
    pub(crate) drowsy: [f32; 2],
    pub(crate) hat: [f32; 2],
    pub(crate) weights: [f32; NS],
    pub(crate) clocks: [f32; NS],
    pub(crate) gestures: [(u8, f32); 12],
    pub(crate) gesture_count: usize,
    pub(crate) p: Pose,
    pub(crate) lay: Layout,

    // jelly: every point of the body's outline has its own little spring
    pub(crate) jx: [f32; RING],
    pub(crate) jy: [f32; RING],
    pub(crate) jvx: [f32; RING],
    pub(crate) jvy: [f32; RING],
    pub(crate) px: [f32; RING],
    pub(crate) py: [f32; RING],
    pub(crate) wt: [f32; RING],
    /// Where each outline point sits on the box at rest, and the box's direction there (its tangent).
    pub(crate) rx: [f32; RING],
    pub(crate) ry: [f32; RING],
    pub(crate) tx: [f32; RING],
    pub(crate) ty: [f32; RING],
    /// How far the wobbling body carries the hat with it.
    pub(crate) cap: (f32, f32),
    pub(crate) prev_x: f32,
    pub(crate) prev_y: f32,
    pub(crate) pvx: f32,
    pub(crate) pvy: f32,
    pub(crate) ax: f32,
    pub(crate) ay: f32,
    pub(crate) sway: f32,

    pub(crate) blink_in: f32,
    pub(crate) blink_t: f32,
    pub(crate) blink_again: bool,
    pub(crate) fidget_in: f32,
    pub(crate) wander: (f32, f32, f32),
    pub(crate) saccade: (f32, f32, f32),
    pub(crate) giggle_in: f32,
    pub(crate) poke_count: u8,
    pub(crate) poke_timer: f32,
    /// Seconds since anyone moved, stroked or poked.
    pub(crate) quiet: f32,
    /// Seconds since the pointer was last close.
    pub(crate) away: f32,
    pub(crate) was_near: bool,
    pub(crate) pointer_still: f32,

    pub(crate) pointer: (f32, f32, bool),
    pub(crate) pointer_prev: (f32, f32),
    pub(crate) look_at: (f32, f32, bool),
    pub(crate) mouth: (f32, f32),

    pub(crate) list: Vec<f32>,
}

impl Bot {
    /// A new bot in a state. The seed makes its idle life its own.
    pub fn new(seed: u32, state: u8) -> Bot {
        let state = if (state as usize) < NS && state != WAKING { state } else { IDLE };
        let mut bot = Bot {
            id_seed: seed,
            rng: seed ^ 0x9e37_79b9,
            synced: false,
            sync_ms: 0.0,
            state_since_ms: 0.0,
            look: look(COLORS[0].1),
            shape: 0,
            geom: geom(&preset(0), true),
            compact: false,
            reduced: true,
            blush: false,
            tongue: false,
            level: true,
            style: preset(0),
            state,
            queued: NONE,
            state_time: 0.0,
            time: 0.0,
            idle_for: 0.0,
            x: [0.0; NP],
            v: [0.0; NP],
            gaze: [0.0; 4],
            attn: [0.0; 2],
            pet: [0.0; 2],
            pet_energy: 0.0,
            drowsy: [0.0; 2],
            hat: [0.0; 2],
            weights: [0.0; NS],
            clocks: [0.0; NS],
            gestures: [(0, 0.0); 12],
            gesture_count: 0,
            p: [0.0; NA],
            lay: Layout::default(),
            jx: [0.0; RING],
            jy: [0.0; RING],
            jvx: [0.0; RING],
            jvy: [0.0; RING],
            px: [0.0; RING],
            py: [0.0; RING],
            wt: [0.0; RING],
            rx: [0.0; RING],
            ry: [0.0; RING],
            tx: [0.0; RING],
            ty: [0.0; RING],
            cap: (0.0, 0.0),
            prev_x: 0.0,
            prev_y: 0.0,
            pvx: 0.0,
            pvy: 0.0,
            ax: 0.0,
            ay: 0.0,
            sway: 0.0,
            blink_in: 0.0,
            blink_t: -1.0,
            blink_again: false,
            fidget_in: 0.0,
            wander: (0.0, 0.0, 0.0),
            saccade: (0.0, 0.0, 0.0),
            giggle_in: -1.0,
            poke_count: 0,
            poke_timer: 0.0,
            quiet: 0.0,
            away: 10.0,
            was_near: false,
            pointer_still: 0.0,
            pointer: (0.0, 0.0, false),
            pointer_prev: (0.0, 0.0),
            look_at: (0.0, 0.0, false),
            mouth: (0.0, -1e9),
            list: Vec::with_capacity(1200),
        };
        for i in 0..NP {
            bot.x[i] = PARAMS[i].0;
        }
        for &(i, value) in STATES[state as usize].pose {
            bot.x[i] = value;
        }
        bot.p[..NP].copy_from_slice(&bot.x);
        bot.prev_x = bot.p[LEAN];
        bot.prev_y = bot.p[Y];
        bot.weights[state as usize] = 1.0;
        bot.time = bot.rand() * 10.0;
        bot.blink_in = 1.5 + bot.rand() * 3.0;
        bot.fidget_in = 2.5 + bot.rand() * 3.0;
        bot.step(1.0 / 60.0);
        bot
    }

    pub(crate) fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_add(0x6d2b_79f5);
        let mut t = self.rng;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) >> 8) as f32 / 16_777_216.0
    }

    pub fn set_color(&mut self, hex: u32) {
        self.look = look(hex & 0x00ff_ffff);
    }

    pub fn set_shape(&mut self, shape: u8) {
        self.shape = (shape as usize).min(SHAPES.len() - 1) as u8;
        self.style = preset(self.shape as usize); // a shape is a preset of the style
        self.geom = geom(&self.style, self.level);
    }

    /// Centred framing for small slots such as a chat list. It hops less there.
    pub fn set_compact(&mut self, on: bool) {
        self.compact = on;
    }

    /// Reduced motion, which is the default: poses and expressions still change, loops are gentle,
    /// hops are small and it does not fidget on its own. Switch it off for the full performance.
    pub fn set_reduced_motion(&mut self, on: bool) {
        self.reduced = on;
    }

    /// Rosy cheeks. Off unless switched on.
    pub fn set_blush(&mut self, on: bool) {
        self.blush = on;
    }

    /// A tongue: inside the open mouth, and poking out while it works. Off unless switched on.
    pub fn set_tongue(&mut self, on: bool) {
        self.tongue = on;
    }

    /// The level hat, which is the default: the hat stays parallel to the ground while the box tilts,
    /// changing only its width to span the box, and the face sits lower and makes room for it.
    /// Off: the hat turns with the box.
    pub fn set_level_hat(&mut self, on: bool) {
        self.level = on;
        self.geom = geom(&self.style, on);
    }

    /// Adjust one part of the look (see `STYLE` for the names and ranges). Values are kept in range.
    /// Choosing a shape replaces the whole style with that shape's preset.
    pub fn set_style(&mut self, key: usize, value: f32) {
        if let Some(&(_, lo, hi)) = STYLE.get(key) {
            if value.is_finite() {
                self.style[key] = clamp(value, lo, hi);
                self.geom = geom(&self.style, self.level);
            }
        }
    }

    pub fn style(&self, key: usize) -> f32 {
        self.style.get(key).copied().unwrap_or(0.0)
    }

    pub fn state(&self) -> u8 {
        self.state
    }

    /// The state it is heading for (differs from `state` only while waking).
    pub fn target(&self) -> u8 {
        if self.queued != NONE {
            self.queued
        } else {
            self.state
        }
    }

    /// Change state. Takes effect at once and blends from wherever the bot is.
    /// A sleeping bot wakes up first (about one second) unless `immediate`.
    pub fn set_state(&mut self, state: u8, immediate: bool) {
        if state as usize >= NS {
            return;
        }
        let state = if state == WAKING { IDLE } else { state };
        let asleep = self.state == ASLEEP || self.state == WAKING;
        if asleep && state != ASLEEP && !immediate {
            self.queued = state;
            if self.state == ASLEEP {
                self.enter(WAKING);
            }
            return;
        }
        self.queued = NONE;
        if state == self.state && STATES[state as usize].once == 0.0 {
            return;
        }
        self.enter(state);
    }

    pub(crate) fn enter(&mut self, state: u8) {
        self.state = state;
        self.state_time = 0.0;
        self.quiet = 0.0;
        let enter = STATES[state as usize].enter;
        if enter != NONE {
            self.play(enter);
        }
    }

    /// Play a one-off gesture on top of the current state.
    pub fn play(&mut self, g: u8) {
        match g {
            G_BLINK => self.blink_now(false),
            G_DBLINK => self.blink_now(true),
            g if (g as usize) < NG => {
                // a gesture already under way is not started again on top of itself, and a full
                // queue turns the new one down: cutting a running gesture off would make it jump
                let busy = self.gestures[..self.gesture_count].iter().any(|&(other, t)| other == g && t < 0.5 * GESTURES[g as usize].1);
                if !busy && self.gesture_count < self.gestures.len() {
                    self.gestures[self.gesture_count] = (g, 0.0);
                    self.gesture_count += 1;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn blink_now(&mut self, twice: bool) {
        self.blink_t = 0.0;
        self.blink_again = twice;
    }

    /// Where the pointer is, relative to the face, in avatar widths. The eyes follow it.
    pub fn set_pointer(&mut self, dx: f32, dy: f32, active: bool) {
        self.pointer = (dx, dy, active);
    }

    /// Something to look at, relative to the face, in avatar widths. Wins over the pointer.
    pub fn set_look(&mut self, dx: f32, dy: f32, active: bool) {
        self.look_at = (dx, dy, active);
    }

    /// Drive the mouth from real audio while talking: level 0..1, send it every frame.
    pub fn set_mouth(&mut self, level: f32) {
        self.mouth = (clamp(level, 0.0, 1.0), self.time);
    }

    /// A stroke across it: distance in avatar widths. Enough of it and it melts and purrs.
    pub fn pet(&mut self, distance: f32) {
        self.pet_energy = (self.pet_energy + distance.abs() * 0.96).min(1.5);
        self.quiet = 0.0;
    }

    /// A poke at a point of the frame (0..1, 0..1): dents the body and startles it.
    /// Three pokes in a row and it cannot stop laughing.
    pub fn poke(&mut self, x: f32, y: f32) {
        let g = self.geom;
        // the point in the box's own coordinates: exactly undoing its tilt, squash and framing
        let (lx, ly) = self.body_xf().inverse().at(x, y);
        for i in 0..RING {
            let dx = self.px[i] - lx;
            let dy = self.py[i] - ly;
            let f = (-(dx * dx + dy * dy) / (34.0 * 34.0)).exp() * 150.0;
            let cx = -self.px[i];
            let cy = -g.bh / 2.0 - self.py[i];
            let d = (cx * cx + cy * cy).sqrt().max(1.0);
            self.jvx[i] += cx / d * f;
            self.jvy[i] += cy / d * f;
        }
        self.quiet = 0.0;
        self.poke_count = if self.poke_timer > 0.0 { self.poke_count.saturating_add(1) } else { 1 };
        self.poke_timer = 1.6;
        if self.state == ASLEEP {
            self.play(G_STIR);
        } else if self.poke_count >= 3 && self.state != STUCK {
            self.poke_count = 0;
            self.giggle_in = -1.0;
            self.play(G_TICKLE);
        } else {
            self.play(G_SURPRISE);
            self.giggle_in = 0.3;
        }
    }

    pub(crate) fn voice(&self, t: f32) -> f32 {
        if self.time - self.mouth.1 < 0.15 {
            return self.mouth.0;
        }
        let syllable = (t * 9.2).sin().abs() * (0.55 + 0.45 * (t * 2.7 + 1.0).sin());
        let phrase = smooth(-0.2, 0.2, (t * 1.1).sin() + 0.55);
        clamp(syllable * phrase, 0.0, 1.0)
    }

    /// Advance time by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        let dt = clamp(dt, 0.0, 0.25);
        let n = (dt * 120.0).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.tick(h);
        }
    }
}
