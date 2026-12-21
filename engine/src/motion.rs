//! One step of time: states hand over, springs move, the face makes room, the body wobbles.

use super::*;

impl Bot {
    pub(crate) fn tick(&mut self, h: f32) {
        // one-pass states hand over to the next one, and this step goes on in that one
        let once = &STATES[self.state as usize];
        if once.once > 0.0 && self.state_time + h >= once.once {
            let next = if self.queued != NONE { self.queued } else { once.next };
            self.queued = NONE;
            self.enter(next);
        }
        let def = &STATES[self.state as usize];
        let reduced = self.reduced;
        let m = if reduced { 0.3 } else { 1.0 };
        self.time += h;
        if self.synced {
            self.sync_ms += (h as f64) * 1000.0;
            let elapsed = ((self.sync_ms - self.state_since_ms).max(0.0) / 1000.0) as f32;
            self.state_time = elapsed;
            self.idle_for = if self.state == IDLE { elapsed } else { 0.0 };
        } else {
            self.state_time += h;
            self.idle_for = if self.state == IDLE { self.idle_for + h } else { 0.0 };
        }
        self.quiet += h;
        self.poke_timer = (self.poke_timer - h).max(0.0);

        // loop weights and clocks
        for s in 0..NS {
            let goal = if s == self.state as usize { 1.0 } else { 0.0 };
            let w = self.weights[s] + (goal - self.weights[s]) * (1.0 - (-h / STATES[s].fade).exp());
            self.weights[s] = w;
            if w > 0.001 {
                if self.synced && s == self.state as usize {
                    self.clocks[s] = self.state_time;
                } else {
                    self.clocks[s] += h;
                }
            } else {
                self.clocks[s] = 0.0;
            }
        }

        // pose targets
        let mut target = [0.0f32; NP];
        for (i, t) in target.iter_mut().enumerate() {
            *t = PARAMS[i].0;
        }
        for &(i, value) in def.pose {
            target[i] = value;
        }
        for i in 0..NP {
            spring(&mut self.x[i], &mut self.v[i], target[i], PARAMS[i].1 * def.speed, PARAMS[i].2, h);
        }

        // the pointer: is it moving, is it close
        let moved = (self.pointer.0 - self.pointer_prev.0).hypot(self.pointer.1 - self.pointer_prev.1) > 0.012;
        self.pointer_prev = (self.pointer.0, self.pointer.1);
        if self.pointer.2 && moved {
            self.pointer_still = 0.0;
            self.quiet = 0.0;
        } else {
            self.pointer_still += h;
        }

        // where it looks
        let aim = |dx: f32, dy: f32| -> (f32, f32, f32) {
            let d = (dx * dx + dy * dy).sqrt().max(1e-4);
            let reach = d / (d + 0.55);
            (dx / d * reach * 1.15, dy / d * reach * 1.15, d)
        };
        let sync_life =
            if self.synced && def.fidget && !reduced { sync_fidget(self.id_seed, self.sync_ms, self.compact, self.idle_for) } else { (None, None) };
        let roam = if self.synced {
            sync_life.0.unwrap_or((0.0, 0.0))
        } else if self.time < self.wander.2 {
            (self.wander.0, self.wander.1)
        } else {
            (0.0, 0.0)
        };
        let (mut gzx, mut gzy, near) = match def.gaze {
            Gaze::Attention if self.look_at.2 => {
                let a = aim(self.look_at.0, self.look_at.1);
                (a.0, a.1, false)
            }
            Gaze::Attention => (0.0, 0.62, false),
            Gaze::Fixed(x, y) => (x, y, false),
            Gaze::Free if self.look_at.2 => {
                let a = aim(self.look_at.0, self.look_at.1);
                (a.0, a.1, false)
            }
            Gaze::Free if self.pointer.2 => {
                // it watches what moves; once the pointer rests, its interest drifts
                let a = aim(self.pointer.0, self.pointer.1);
                let hooked = 1.0 - 0.7 * smooth(1.8, 4.5, self.pointer_still);
                (a.0 * hooked + roam.0 * (1.0 - hooked), a.1 * hooked + roam.1 * (1.0 - hooked), a.2 < 1.3)
            }
            Gaze::Free => (roam.0, roam.1, false),
        };
        // the eyes are never perfectly still
        let (sac_x, sac_y) = if self.synced {
            sync_saccade(self.id_seed, self.sync_ms)
        } else {
            if self.time >= self.saccade.2 {
                let (x, y) = (self.rand() - 0.5, self.rand() - 0.5);
                self.saccade = (x * 0.09, y * 0.06, self.time + 0.5 + self.rand() * 1.3);
            }
            (self.saccade.0, self.saccade.1)
        };
        if self.state != ASLEEP && !reduced {
            gzx += sac_x;
            gzy += sac_y;
        }
        {
            let [x, vx, y, vy] = &mut self.gaze;
            spring(x, vx, clamp(gzx, -1.0, 1.0), 6.5, 0.78, h);
            spring(y, vy, clamp(gzy, -1.0, 1.0), 6.5, 0.78, h);
        }

        // someone came close after a while away: it perks up
        if near {
            if !self.was_near && self.away > 3.0 && def.social && self.state_time > 0.6 {
                self.play(G_PERK);
            }
            self.away = 0.0;
        } else {
            self.away += h;
        }
        self.was_near = near;
        {
            let [x, v] = &mut self.attn;
            spring(x, v, if def.social && near { 1.0 } else { 0.0 }, 3.0, 0.9, h);
        }
        self.pet_energy = (self.pet_energy - 0.9 * h).max(0.0);
        {
            let goal = smooth(0.4, 1.0, self.pet_energy);
            let [x, v] = &mut self.pet;
            spring(x, v, goal, 3.5, 0.85, h);
        }
        // left alone for a long time, an idle bot gets heavy-eyed
        {
            let goal = if self.state == IDLE && self.quiet > 40.0 { 1.0 } else { 0.0 };
            let [x, v] = &mut self.drowsy;
            spring(x, v, goal, 0.6, 1.0, h);
        }
        if self.giggle_in >= 0.0 {
            self.giggle_in -= h;
            if self.giggle_in < 0.0 && self.state != ASLEEP && self.state != STUCK {
                self.play(G_GIGGLE);
            }
        }

        // offsets: loops, gestures, blink, attention, petting
        let mut o: Pose = [0.0; NA];
        for s in 0..NS {
            let w = self.weights[s];
            if w <= 0.001 {
                continue;
            }
            let mut l: Pose = [0.0; NA];
            state_loop(s as u8, self.clocks[s], &mut l, self.voice(self.clocks[s]));
            for i in 0..NA {
                o[i] += l[i] * w * m;
            }
        }
        // it breathes in every waking state
        let awake = 1.0 - self.weights[ASLEEP as usize] - self.weights[IDLE as usize];
        let breath_phase = if self.synced { sync_awake_phase(self.id_seed, self.sync_ms) } else { self.time * 1.9 };
        o[SQ] += 0.008 * breath_phase.sin() * awake.max(0.0) * m;

        let hop = if reduced {
            0.3
        } else if self.compact {
            0.35
        } else {
            1.0
        };
        let mut i = 0;
        while i < self.gesture_count {
            let (g, t) = self.gestures[i];
            let t = t + h;
            let u = t / GESTURES[g as usize].1;
            if u >= 1.0 {
                self.gestures.copy_within(i + 1..self.gesture_count, i);
                self.gesture_count -= 1;
                continue;
            }
            self.gestures[i].1 = t;
            let mut l: Pose = [0.0; NA];
            gesture(g, u, &mut l);
            l[Y] *= hop;
            for k in 0..NA {
                o[k] += l[k];
            }
            i += 1;
        }

        // blinking: the right eye is a hair late, as real eyes are
        if self.synced {
            let (eol, eor) = sync_blink(self.id_seed, self.sync_ms, def.blink, self.drowsy[0]);
            o[EOL] += eol;
            o[EOR] += eor;
            if let Some((g, u)) = sync_life.1 {
                let mut l: Pose = [0.0; NA];
                gesture(g, u, &mut l);
                l[Y] *= hop;
                for k in 0..NA {
                    o[k] += l[k];
                }
            }
        } else if self.blink_t >= 0.0 {
            self.blink_t += h;
            o[EOL] -= 2.3 * bell(self.blink_t / 0.17);
            o[EOR] -= 2.3 * bell((self.blink_t - 0.016) / 0.17);
            if self.blink_t >= 0.19 {
                if self.blink_again {
                    self.blink_again = false;
                    self.blink_t = -0.09;
                } else {
                    self.blink_t = -1.0;
                }
            }
        } else if self.blink_t > -1.0 {
            self.blink_t += h; // the short gap before a second blink
            if self.blink_t >= 0.0 {
                self.blink_t = 0.0;
            }
        } else if def.blink > 0.0 {
            self.blink_in -= h * def.blink * (1.0 - 0.5 * self.drowsy[0]);
            if self.blink_in <= 0.0 {
                self.blink_in = 2.2 + self.rand() * 3.4;
                let twice = self.rand() < 0.18;
                self.blink_now(twice);
            }
        }

        // idle life: small things it does on its own
        if !self.synced && def.fidget && !reduced {
            self.fidget_in -= h * (1.0 - 0.6 * self.drowsy[0]);
            if self.fidget_in <= 0.0 {
                self.fidget_in = 2.6 + self.rand() * 3.6;
                let r = self.rand();
                let watched = near && self.pointer_still > 1.2;
                if watched && r < 0.3 {
                    self.play(G_SLOWBLINK);
                } else if r < 0.32 {
                    let x = (self.rand() * 2.0 - 1.0) * 0.8;
                    let y = self.rand() * 0.9 - 0.4;
                    self.wander = (x, y, self.time + 0.9 + self.rand() * 0.9);
                } else if r < 0.44 {
                    self.play(G_BROW);
                } else if r < 0.54 {
                    self.play(G_TILT);
                } else if r < 0.62 {
                    self.play(G_PEEK);
                } else if r < 0.7 {
                    self.play(G_WIGGLE);
                } else if r < 0.78 {
                    self.play(G_DBLINK);
                } else if r < 0.84 {
                    self.play(G_NOD);
                } else if r < 0.89 && !self.compact {
                    self.play(G_HOP);
                } else if r < 0.94 && self.idle_for > 10.0 {
                    self.play(G_STRETCH);
                } else if r < 0.955 {
                    self.play(G_SNEEZE);
                } else if self.idle_for > 18.0 {
                    self.play(G_YAWN);
                }
            }
        }

        // it leans a little toward whoever is close
        let a = self.attn[0];
        o[LD] -= 3.0 * a;
        o[MC] += 0.16 * a;
        o[ES] += 0.03 * a;
        o[LEAN] += self.gaze[0] * 1.6 * a;
        o[TILT] += self.gaze[0] * 0.022 * a;
        // stroked: it melts, closes its eyes and purrs
        let pet = self.pet[0];
        if pet > 0.001 {
            o[EB] -= 1.45 * pet;
            o[MC] += 0.45 * pet;
            o[BLUSH] += 0.55 * pet;
            o[LD] += 2.0 * pet;
            o[SQ] += 0.045 * pet;
            o[RD] += 4.0 * pet;
            o[Y] += 0.3 * (self.time * TAU * 11.0).sin() * pet * m;
        }
        let drowsy = self.drowsy[0];
        o[EO] -= 0.34 * drowsy;
        o[LD] += 2.0 * drowsy;
        o[SQ] += 0.03 * drowsy;

        // final pose
        let hat = self.hat[0];
        let p = &mut self.p;
        for i in 0..NP {
            p[i] = self.x[i] + o[i];
        }
        p[EOL] = o[EOL];
        p[EOR] = o[EOR];
        p[GX] = clamp(self.gaze[0] + o[GX], -1.15, 1.15);
        p[GY] = clamp(self.gaze[2] + o[GY], -1.15, 1.15);
        p[LD] += p[GY] * 2.2 + hat; // the hat follows the eyes, and its own weight
        p[SQ] = clamp(p[SQ], -0.3, 0.3);
        p[MO] = p[MO].max(0.0);
        p[MW] = clamp(p[MW], 0.3, 1.6);
        p[TG] = clamp(p[TG], 0.0, 1.0);
        p[BLUSH] = clamp(p[BLUSH], 0.0, 1.0);
        p[ES] = clamp(p[ES], 0.7, 1.25);
        p[EB] = clamp(p[EB], -0.9, 1.15);
        p[EO] = p[EO].min(1.3);
        p[EA] = clamp(p[EA], -0.3, 0.3);
        p[MC] = clamp(p[MC], -1.1, 1.2);

        // it never leaves the frame: the last part of a jump eases off under the ceiling
        let (up, side) = self.room();
        let p = &mut self.p;
        if p[Y] < 0.0 {
            p[Y] = -soft_cap(-p[Y], up);
        }
        p[LEAN] = p[LEAN].signum() * soft_cap(p[LEAN].abs(), side);

        self.lay = self.layout();
        self.jelly(h, m);
        self.lay = self.layout(); // place the face against where the hat is now, not a frame ago

        // the hat has weight: it presses down on take-off and floats at the top of a jump
        {
            let goal = clamp(-self.ay * 0.0011, -3.5, 3.5) * m;
            let [x, v] = &mut self.hat;
            spring(x, v, goal, 4.2, 0.34, h);
        }
    }
}
