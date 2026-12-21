//! Deterministic server-clock avatar synchronization.
//!
//! Instead of streaming animation frames from the server, a server sends only:
//! 1. One clock-offset handshake on WebSocket connect (~90 bytes), and
//! 2. `state_at` (server Unix ms when the current state began) on state changes (~22 bytes).
//!
//! Every device (iPhone, iPad, Mac, Watch, Web) feeds `(server_ms, state, state_since_ms)` into
//! `Bot::sync()`. All procedural life (breathing, state loops, blinks, micro-saccades, gaze wander,
//! idle fidgets) is computed purely from `(id_seed, server_ms, state_since_ms)` using stateless
//! integer hashing, so every device renders the exact same frame at every millisecond with zero
//! continuous network traffic.

use std::f64::consts::TAU as TAU_F64;

use super::*;

pub(crate) const SYNC_HZ: f64 = 60.0;
pub(crate) const SYNC_STEP_S: f32 = 1.0 / 60.0;
pub(crate) const SYNC_STEP_MS: f64 = 1000.0 / SYNC_HZ;
const BLINK_PERIOD_S: f64 = 4.2;

/// Cross-platform deterministic stateless hash in `[0.0, 1.0)` (identical on ARM64, x86_64, WASM32).
#[inline]
pub(crate) fn det_hash(seed: u32, channel: u32, slot: i64) -> f32 {
    let mut x = (seed as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (channel as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9)
        ^ (slot as u64).wrapping_mul(0x94d0_49bb_1331_11eb);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    ((x >> 40) as u32) as f32 / 16_777_216.0
}

/// Stable per-bot phase offset in seconds so different bots never blink or fidget in unison.
#[inline]
pub(crate) fn seed_phase_s(seed: u32) -> f64 {
    det_hash(seed, 0, 0) as f64 * 100.0
}

/// Deterministic awake breathing phase in `[0, 2π)` without f32 precision loss over years of uptime.
#[inline]
pub(crate) fn sync_awake_phase(seed: u32, server_ms: f64) -> f32 {
    (((server_ms / 1000.0) + seed_phase_s(seed)) * 1.9).rem_euclid(TAU_F64) as f32
}

/// Deterministic eye-open offsets `(left, right)` for blinking at `server_ms`.
/// Uses a strictly fixed `BLINK_PERIOD_S` so `slot = floor(t / period)` is always monotonic
/// and NEVER jumps when `blink_rate` or `drowsy` changes (which caused 1-frame eye flickers
/// at Unix timestamps ~1.8e9 s). Rate/drowsiness instead gates per-slot blink probability.
pub(crate) fn sync_blink(seed: u32, server_ms: f64, blink_rate: f32, drowsy: f32) -> (f32, f32) {
    if blink_rate <= 0.0 {
        return (0.0, 0.0);
    }
    let period = BLINK_PERIOD_S;
    let t = server_ms / 1000.0 + seed_phase_s(seed);
    let slot = (t / period).floor() as i64;
    let prob = (blink_rate * (1.0 - 0.5 * drowsy.clamp(0.0, 1.0))).clamp(0.0, 1.0);
    if det_hash(seed, 10, slot) >= prob {
        return (0.0, 0.0);
    }
    let local = (t - (slot as f64) * period) as f32;
    let span = (period as f32 - 0.95).max(0.2);
    let start = 0.35 + det_hash(seed, 1, slot) * span;
    let twice = det_hash(seed, 2, slot) < 0.18;
    let bt = local - start;
    if (0.0..0.19).contains(&bt) {
        (-2.3 * bell(bt / 0.17), -2.3 * bell((bt - 0.016) / 0.17))
    } else if twice {
        let bt2 = bt - 0.28;
        if (0.0..0.19).contains(&bt2) {
            (-2.3 * bell(bt2 / 0.17), -2.3 * bell((bt2 - 0.016) / 0.17))
        } else {
            (0.0, 0.0)
        }
    } else {
        (0.0, 0.0)
    }
}

/// Deterministic micro eye saccade at `server_ms`.
pub(crate) fn sync_saccade(seed: u32, server_ms: f64) -> (f32, f32) {
    let t = server_ms / 1000.0 + seed_phase_s(seed);
    let slot = (t / 1.15).floor() as i64;
    ((det_hash(seed, 3, slot) - 0.5) * 0.09, (det_hash(seed, 4, slot) - 0.5) * 0.06)
}

pub(crate) type SyncFidget = (Option<(f32, f32)>, Option<(u8, f32)>);

/// Deterministic idle life at `server_ms`: optional gaze wander `(x, y)` and/or active gesture `(id, u)`.
pub(crate) fn sync_fidget(seed: u32, server_ms: f64, compact: bool, idle_for: f32) -> SyncFidget {
    let period = 4.8f64;
    let t = server_ms / 1000.0 + seed_phase_s(seed);
    let slot = (t / period).floor() as i64;
    let local = (t - (slot as f64) * period) as f32;
    let start = 0.25 + det_hash(seed, 5, slot) * 2.1;
    let dt = local - start;
    if dt < 0.0 {
        return (None, None);
    }
    let r = det_hash(seed, 6, slot);
    if r < 0.32 {
        let dur = 0.9 + det_hash(seed, 9, slot) * 0.9;
        if dt < dur {
            let x = (det_hash(seed, 7, slot) * 2.0 - 1.0) * 0.8;
            let y = det_hash(seed, 8, slot) * 0.9 - 0.4;
            return (Some((x, y)), None);
        }
        return (None, None);
    }
    let g = if r < 0.44 {
        G_BROW
    } else if r < 0.54 {
        G_TILT
    } else if r < 0.62 {
        G_PEEK
    } else if r < 0.70 {
        G_WIGGLE
    } else if r < 0.78 {
        G_SLOWBLINK
    } else if r < 0.84 {
        G_NOD
    } else if r < 0.89 && !compact {
        G_HOP
    } else if r < 0.94 && idle_for > 10.0 {
        G_STRETCH
    } else if r < 0.955 {
        G_SNEEZE
    } else if idle_for > 18.0 {
        G_YAWN
    } else {
        NONE
    };
    if g != NONE && (g as usize) < NG {
        let dur = GESTURES[g as usize].1;
        if dur > 0.0 && dt < dur {
            return (None, Some((g, dt / dur)));
        }
    }
    (None, None)
}

impl Bot {
    /// Synchronize this avatar to a server's authoritative clock and state timestamp.
    ///
    /// Calling this on every frame with `(server_ms, state, state_since_ms)` guarantees that every
    /// device renders the exact same pose, loop phase, blink, saccade, and idle fidget at the
    /// exact same millisecond, regardless of when each view mounted or its screen refresh rate.
    pub fn sync(&mut self, server_ms: f64, state: u8, state_since_ms: f64) {
        if !server_ms.is_finite() {
            return;
        }
        let mut state = if (state as usize) < NS && state != WAKING { state } else { IDLE };
        let mut since = if state_since_ms.is_finite() && state_since_ms > 0.0 { state_since_ms.min(server_ms) } else { server_ms };
        // Resolve one-pass states (e.g. `done`, `once: 1.55s`) deterministically against server time
        // so expired one-pass states settle straight into their `next` state instead of re-entering
        // and re-triggering their entry gesture (like `G_CHEER`) on every frame.
        let def = &STATES[state as usize];
        if def.once > 0.0 {
            let once_ms = (def.once as f64) * 1000.0;
            if server_ms - since >= once_ms {
                state = def.next;
                since += once_ms;
            }
        }
        // Quantize target onto the global 60Hz tick grid so 30Hz, 60Hz, and 120Hz screens
        // integrate identical discrete spring steps at half the compute of 120Hz.
        let grid_ms = (server_ms / SYNC_STEP_MS).floor() * SYNC_STEP_MS;
        // Small backwards clock-offset jitter (<= 500ms) from NTP/RTT refinement simply holds
        // without resetting springs or flickering the face; only large discontinuities jump.
        if self.synced && grid_ms < self.sync_ms && (self.sync_ms - grid_ms) <= 500.0 {
            if state != self.target() {
                self.state_since_ms = since;
                self.set_state(state, false);
            }
            return;
        }
        let jump = !self.synced || grid_ms < self.sync_ms || (grid_ms - self.sync_ms) > 1000.0;

        if jump {
            self.synced = true;
            self.state = state;
            self.queued = NONE;
            self.state_since_ms = since;
            for i in 0..NP {
                self.x[i] = PARAMS[i].0;
                self.v[i] = 0.0;
            }
            for &(i, value) in STATES[state as usize].pose {
                self.x[i] = value;
            }
            self.p[..NP].copy_from_slice(&self.x);
            self.prev_x = self.p[LEAN];
            self.prev_y = self.p[Y];
            self.pvx = 0.0;
            self.pvy = 0.0;
            self.ax = 0.0;
            self.ay = 0.0;
            self.weights = [0.0; NS];
            self.weights[state as usize] = 1.0;
            self.clocks = [0.0; NS];
            self.gaze = [0.0; 4];
            self.hat = [0.0; 2];
            self.drowsy = [0.0; 2];
            self.jx = [0.0; RING];
            self.jy = [0.0; RING];
            self.jvx = [0.0; RING];
            self.jvy = [0.0; RING];
            self.gesture_count = 0;
            self.blink_t = -1.0;
            self.blink_again = false;
            // Settle 15 fixed 60Hz steps (0.25s) ending exactly on `grid_ms` so springs,
            // gaze, and jelly match an already-running device at the same millisecond.
            let settle_steps = 15usize;
            self.sync_ms = grid_ms - (settle_steps as f64) * SYNC_STEP_MS;
            for _ in 0..settle_steps {
                self.tick(SYNC_STEP_S);
            }
            self.sync_ms = grid_ms;
            return;
        }

        if state != self.target() {
            self.state_since_ms = since;
            self.set_state(state, false);
        } else if (since - self.state_since_ms).abs() > 50.0 {
            self.state_since_ms = since;
        }

        let steps = ((grid_ms - self.sync_ms) / SYNC_STEP_MS).round().clamp(0.0, 48.0) as usize;
        for _ in 0..steps {
            self.tick(SYNC_STEP_S);
        }
        self.sync_ms = grid_ms;
    }
}
