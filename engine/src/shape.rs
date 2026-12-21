//! Where everything ends up: the room in the frame, the layout of the face, the jelly outline, the hat.

use super::*;

impl Bot {
    /// How far it may rise and shift before it would touch the edge of the frame.
    pub(crate) fn room(&self) -> (f32, f32) {
        let g = &self.geom;
        let tall = (g.bh + LIFT_MAX) * (1.0 - self.p[SQ]);
        let wide = (g.bw / 2.0 + g.lip) * (1.0 + self.p[SQ] * 0.7) + g.bh * self.p[TILT].abs();
        let margin = 200.0 * EDGE + 6.0;
        if self.compact {
            ((100.0 - margin) / g.zc - tall + g.bh / 2.0, (100.0 - margin) / g.zc - wide)
        } else {
            ((GROUND - margin) / g.z - tall, (100.0 - margin) / g.z - wide)
        }
    }

    /// Lets the parts of the face make room for each other: the eyes push the hat up, and when the
    /// hat has gone as far as it goes the face gives way; the mouth stays below the eyes and above the chin.
    pub(crate) fn layout(&self) -> Layout {
        let p = &self.p;
        let g = &self.geom;
        let k = g.k;
        let fx = p[GX] * 2.4 + self.sway * 0.6;
        let mut fy = p[GY] * 2.2;
        let (ex, ey) = (p[GX] * 2.6, p[GY] * 2.8);
        let line = g.eline * p[ES];

        // how far each eye reaches up and down
        let (mut top, mut bottom) = ([0.0f32; 2], [0.0f32; 2]);
        for (i, lid) in [p[EOL] + p[EA], p[EOR] - p[EA]].into_iter().enumerate() {
            let b = g.eh * p[EB];
            top[i] = clamp(g.eh * (p[EO] + lid), -b + 0.02, g.eh * 1.5);
            bottom[i] = b;
        }
        let eye_bottom = |i: usize| g.eye_y + ey + p[ES] * bottom[i].max(0.0) + line / 2.0;

        // How close the hat may come. A level hat's bottom is at the box's lower top corner: seen from
        // the box, that line dips below the hat's own bottom edge on the high side; `dip` is by how much.
        let level = self.level;
        let (sn, cs) = if level { p[TILT].sin_cos() } else { (0.0, 1.0) };
        let (sx, sy) = if level { (1.0 + p[SQ] * 0.7, 1.0 - p[SQ]) } else { (1.0, 1.0) };
        let w = g.bw / 2.0 + g.lip;
        let shade = g.shade / (sy * cs); // a level hat's shadow is drawn on screen: it does not squash with the box
        let gap = if level { LEVEL_GAP } else { BROW_GAP };
        let dip = |x: f32| sx * (sn * self.cap.0 + w * sn.abs() - sn * x) / (cs * sy);
        // every point along the top of each eye, as drawn (slant and size included), stays clear of it
        let q = 4.0 / 3.0;
        let mut room = f32::MAX; // the hat's bottom may come down to fy + room
        let mut sink = 0.0f32; // how far the level line dips over the eyes: the hat may lift that much further
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (rs, rc) = (-side * p[ET]).sin_cos();
            let t = top[i];
            for n in 0..=12 {
                let u = n as f32 / 12.0;
                let m = 1.0 - u;
                let bx = g.ew * (-m * m * m - 3.0 * m * m * u + 3.0 * m * u * u + u * u * u);
                let by = -q * t * 3.0 * m * u;
                let (lx, ly) = (p[ES] * bx, p[ES] * by);
                let x = fx + ex + side * g.eye_dx + lx * rc - ly * rs;
                let y = ey + g.eye_y + lx * rs + ly * rc - line / 2.0;
                room = room.min(y - dip(x) - gap - shade - g.seam - self.cap.1);
                sink = sink.max(dip(x));
            }
        }

        // the mouth: below the eyes, above the chin
        let curve = p[MC] * g.mc;
        let mline = g.mline;
        let lowest_eye = eye_bottom(0).max(eye_bottom(1));
        let mouth_top = (-curve * 2.2).min(curve * 3.2) - mline / 2.0;
        let highest = lowest_eye + FACE_GAP - mouth_top; // the mouth may not sit above this
        let tongue = if self.tongue { (3.4 + 4.4 * k) * g.mc * p[TG] } else { 0.0 }; // as drawn: it grows with the mouth
        let reach = |open: f32| (-curve * 2.2).max(curve * 3.2 + open * g.mo).max(curve * 1.6 + tongue) + mline / 2.0;

        // if even a closed mouth would reach the chin, the whole face moves up
        fy = fy.min(-CHIN - highest - reach(0.0));
        // the eyes push the hat up; it goes only so far, and then it is the face that gives way
        let mut ld = p[LD].min(fy + room);
        let lift = if level { LIFT_MAX + sink.min(self.sink_max()) } else { LIFT_MAX };
        if level {
            // when it is tight, the gap under the hat closes first, down to a minimum
            ld += clamp(-lift - ld, 0.0, LEVEL_GAP - GAP_MIN);
        }
        if ld < -lift {
            fy += -lift - ld;
            ld = -lift;
        }
        // a face that barely fits (a flat box, big eyes, or a wide box squashed and tilted under a level
        // hat): rather than push a closed mouth onto the chin, the hat lifts further, by just as much as that takes
        let lowest = -CHIN - highest - reach(0.0);
        if fy > lowest {
            ld -= fy - lowest;
            fy = lowest;
        }

        let floor = -CHIN - fy;
        let mut open = clamp(p[MO], 0.0, 1.25);
        let mut mouth_y = (g.mouth_y + ey).max(highest);
        let over = mouth_y + reach(open) - floor;
        if over > 0.0 {
            // first it moves up as far as the eyes allow, then it opens less
            mouth_y = (mouth_y - over).max(highest);
            let still = mouth_y + reach(open) - floor;
            if still > 0.0 {
                open = (open - still / g.mo).max(0.0);
            }
        }

        Layout { ld, fx, fy, ex, ey, top, bottom, mouth_y, open }
    }

    /// The body's outline: a soft box that ends inside the hat. Its points are pushed around by the
    /// body's own acceleration; near the hat they move as one, and they carry the hat with them.
    pub(crate) fn jelly(&mut self, h: f32, m: f32) {
        let p = self.p;
        let g = self.geom;
        let a = g.bw / 2.0;
        let seam = g.seam + self.lay.ld; // where the hat's bottom edge is
        let top = seam - g.tuck; // the body ends a little way up inside the hat
        let height = -top;
        let rt = g.rt.min(height * 0.3);
        let rb = clamp(g.r + p[RD], 2.0, a.min(height - rt) - 0.5);

        // rest outline, walked clockwise from the top centre in nine parts: half the top, a corner, a
        // side, a corner, the bottom, a corner, a side, a corner, the other half of the top
        let side = height - rt - rb;
        let lengths = [a - rt, PI / 2.0 * rt, side, PI / 2.0 * rb, 2.0 * (a - rb), PI / 2.0 * rb, side, PI / 2.0 * rt, a - rt];
        // a point on a round corner, and the direction of travel there
        let corner = |cx: f32, cy: f32, rad: f32, from: f32, s: f32| {
            let th = from + s / rad;
            (cx + th.cos() * rad, cy + th.sin() * rad, -th.sin(), th.cos())
        };
        let mut i = 0;
        for (part, &count) in g.ring.iter().enumerate() {
            for j in 0..count {
                let s = j as f32 / count as f32 * lengths[part];
                let (x, y, tx, ty) = match part {
                    0 => (s, top, 1.0, 0.0),
                    1 => corner(a - rt, top + rt, rt, -PI / 2.0, s),
                    2 => (a, top + rt + s, 0.0, 1.0),
                    3 => corner(a - rb, -rb, rb, 0.0, s),
                    4 => (a - rb - s, 0.0, -1.0, 0.0),
                    5 => corner(-(a - rb), -rb, rb, PI / 2.0, s),
                    6 => (-a, -rb - s, 0.0, -1.0),
                    7 => corner(-(a - rt), top + rt, rt, PI, s),
                    _ => (-(a - rt) + s, top, 1.0, 0.0),
                };
                self.wt[i] = y / top; // 0 at the floor, 1 at the top
                (self.px[i], self.py[i], self.rx[i], self.ry[i], self.tx[i], self.ty[i]) = (x, y, x, y, tx, ty);
                i += 1;
            }
        }

        // inertia: when the body speeds up or stops, the top lags behind
        let vx = (p[LEAN] - self.prev_x) / h;
        let vy = (p[Y] - self.prev_y) / h;
        self.prev_x = p[LEAN];
        self.prev_y = p[Y];
        let f = 1.0 - (-h / 0.03).exp();
        self.ax += ((vx - self.pvx) / h - self.ax) * f;
        self.ay += ((vy - self.pvy) / h - self.ay) * f;
        self.pvx = vx;
        self.pvy = vy;
        let w = TAU * 5.4;
        let w2 = w * w;
        let damp = 2.0 * 0.26 * w;
        let (mut sway, mut sum) = (0.0, 0.0);
        let (mut cx, mut cy, mut held) = (0.0, 0.0, 0.0f32);
        for i in 0..RING {
            let wt = self.wt[i];
            let fx = -self.ax * 0.9 * wt * m;
            let fy = -self.ay * 0.5 * wt * m;
            self.jvx[i] += (fx - w2 * self.jx[i] - damp * self.jvx[i]) * h;
            self.jvy[i] += (fy - w2 * self.jy[i] - damp * self.jvy[i]) * h;
            self.jx[i] = clamp(self.jx[i] + self.jvx[i] * h, -11.0, 11.0);
            self.jy[i] = clamp(self.jy[i] + self.jvy[i] * h, -11.0, 11.0);
            sway += self.jx[i] * wt;
            sum += wt;
            if self.py[i] <= seam + 3.0 {
                cx += self.jx[i];
                cy += self.jy[i];
                held += 1.0;
            }
        }
        self.sway = sway / sum;
        // the part of the body that holds the hat moves as one piece, and the hat moves with it
        self.cap = (cx / held.max(1.0), cy / held.max(1.0));
        for i in 0..RING {
            let rigid = smooth(seam + 16.0, seam + 3.0, self.py[i]);
            self.px[i] += lerp(self.jx[i], self.cap.0, rigid);
            self.py[i] += lerp(self.jy[i], self.cap.1, rigid);
        }
    }

    /// The hat in the box's own coordinates: left, right, top, bottom.
    pub(crate) fn hat_box(&self) -> (f32, f32, f32, f32) {
        let g = &self.geom;
        let w = g.bw / 2.0 + g.lip;
        let bottom = g.seam + self.lay.ld + self.cap.1;
        (self.cap.0 - w, self.cap.0 + w, bottom - g.hat, bottom)
    }

    /// The level hat in the space `body` maps to: level with the ground, its bottom at the box's lower
    /// top corner, as wide as the box where its sides meet that line plus the overhang, and always
    /// the hat's own height. (left, right, top, bottom)
    pub(crate) fn level_hat(&self, body: Xf) -> (f32, f32, f32, f32) {
        let g = &self.geom;
        let u = body.unit();
        let (hat_l, hat_r, _, hat_b) = self.hat_box();
        let line = body.at(hat_l, hat_b).1.max(body.at(hat_r, hat_b).1);
        // as wide as the box where its sides meet the hat's bottom edge (above it the box is never drawn)
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let pt = |i: usize| body.at(self.px[i], self.py[i]);
        // ... and where the box reaches up under the hat (see OVERLAP), so that band is covered too
        for y in [line, line - OVERLAP * u] {
            for i in 0..RING {
                let (p0, p1) = (pt(i), pt((i + 1) % RING));
                if p0.1 == y {
                    lo = lo.min(p0.0);
                    hi = hi.max(p0.0);
                }
                if (p0.1 - y) * (p1.1 - y) < 0.0 {
                    let x = p0.0 + (p1.0 - p0.0) * (y - p0.1) / (p1.1 - p0.1);
                    lo = lo.min(x);
                    hi = hi.max(x);
                }
            }
        }
        if lo > hi {
            // the box does not reach the line (it cannot happen with a sane rig): the turning hat's width
            let (a, b) = (body.at(hat_l, hat_b).0, body.at(hat_r, hat_b).0);
            (lo, hi) = (a.min(b) + g.lip * u, a.max(b) - g.lip * u);
        }
        let lip = g.lip * u;
        // only the width follows the box; the height is the hat's own, always
        (lo - lip, hi + lip, line - g.hat * u, line)
    }

    /// How much further a level hat may lift over a tilted box: more for a wider hat, which dips further.
    pub(crate) fn sink_max(&self) -> f32 {
        SINK_MAX * (self.geom.bw + 2.0 * self.geom.lip) / 117.2
    }

    /// The hat's top and bottom corner radii for a hat of this size, drawn at scale `u`.
    pub(crate) fn hat_radii(&self, width: f32, height: f32, u: f32) -> (f32, f32) {
        let g = &self.geom;
        let r = (g.hat_r * u).min(height).min(width / 2.0);
        let f = (g.hat_f * u).min(height - r).min(width / 2.0).max(0.0);
        (r, f)
    }

    /// From the 200 x 200 drawing space to the 0..1 frame.
    pub(crate) fn view(&self) -> Xf {
        let g = &self.geom;
        let view = Xf::ID.scale(1.0 / 200.0, 1.0 / 200.0);
        if self.compact {
            view.translate(100.0, 100.0).scale(g.zc, g.zc).translate(-100.0, -(GROUND - g.bh * 0.5))
        } else {
            view.translate(100.0, GROUND).scale(g.z, g.z).translate(-100.0, -GROUND)
        }
    }

    /// Every point that decides how much room the avatar takes: the body's outline and the hat's corners.
    pub(crate) fn extent(&self, at: Xf) -> impl Iterator<Item = (f32, f32)> + '_ {
        let (l, r, t, b) = self.hat_box();
        let mut corners = [(l, b), (l, t), (r, t), (r, b)].map(|(x, y)| at.at(x, y));
        if self.level {
            let (l, r, t, b) = self.level_hat(at);
            corners = [(l, b), (l, t), (r, t), (r, b)];
        }
        (0..RING).map(move |i| at.at(self.px[i], self.py[i])).chain(corners)
    }

    /// The box's own coordinates to the frame, shrunk if that is what it takes to stay inside it.
    pub(crate) fn body_xf(&self) -> Xf {
        let p = &self.p;
        let place = |view: Xf| view.translate(100.0 + p[LEAN], GROUND + p[Y]).rotate(p[TILT]).scale(1.0 + p[SQ] * 0.7, 1.0 - p[SQ]);
        let body = place(self.view());
        let mut fit = 1.0f32;
        let half = 0.5 - EDGE;
        for (x, y) in self.extent(body) {
            let d = (x - 0.5).abs().max((y - 0.5).abs());
            if d > half {
                fit = fit.min(half / d);
            }
        }
        if fit < 1.0 {
            place(Xf::ID.translate(0.5, 0.5).scale(fit, fit).translate(-0.5, -0.5).then(self.view()))
        } else {
            body
        }
    }
}
