//! Drawing: the display list for the current moment.

use super::*;

impl Bot {
    /// Build the display list for the current moment: only the avatar, in a 0..1 square.
    pub fn draw(&mut self) -> &[f32] {
        let mut out = std::mem::take(&mut self.list);
        out.clear();
        self.paint(&mut List { out: &mut out, at: (0.0, 0.0) });
        self.list = out;
        &self.list
    }

    pub(crate) fn paint(&self, dl: &mut List) {
        let p = &self.p;
        let c = &self.look;
        let g = &self.geom;
        let lay = &self.lay;
        let k = g.k;
        let body = self.body_xf();
        // the hat's box and the space it is drawn in: turning with the box, or level on the screen
        let (hat_xf, (hat_l, hat_r, hat_t, hat_b), u) =
            if self.level { (Xf::ID, self.level_hat(body), body.unit()) } else { (body, self.hat_box(), 1.0) };

        // Above the hat's bottom edge only the hat is ever seen: the body (and the face on it) is drawn
        // below that edge only, so no part of it can show beside or above the hat, however it tilts.
        // It reaches a little way up under the hat: two shapes that only meet at an edge both fade out
        // along it when smoothed, and the background would show through as a thin, flickering line.
        dl.save();
        dl.begin();
        // The rectangle reaches two frame widths past the hat: that covers the frame however the hat is
        // turned, and it goes no further. A renderer that works in 32-bit floats loses its precision on
        // coordinates far outside the frame, and then puts this very edge a pixel or two off.
        let far = 2.0 / hat_xf.unit();
        let edge = hat_b - OVERLAP * u;
        dl.mv(hat_xf, hat_l - far, edge);
        dl.line(hat_xf, hat_r + far, edge);
        dl.line(hat_xf, hat_r + far, hat_b + far);
        dl.line(hat_xf, hat_l - far, hat_b + far);
        dl.close();
        dl.clip();

        // The body: one cubic Bézier curve between each pair of outline points. Each handle points
        // along the box's true direction at its point (straight along a side, along the circle on a
        // corner), turned by however much the wobble has turned the outline there, and reaches a
        // third of the way to the next point. At rest that is exact: straight sides stay straight and
        // corners are circles to within a hair, however the points are spaced. No dents, no bulges.
        let (x, y) = (&self.px, &self.py);
        let mut dir = [(0.0f32, 0.0f32); RING];
        for (k, d) in dir.iter_mut().enumerate() {
            let (prev, next) = ((k + RING - 1) % RING, (k + 1) % RING);
            let now = (x[next] - x[prev], y[next] - y[prev]);
            let rest = (self.rx[next] - self.rx[prev], self.ry[next] - self.ry[prev]);
            // the turn of the outline here since rest: from the rest chord to the current one
            let (cos, sin) = (rest.0 * now.0 + rest.1 * now.1, rest.0 * now.1 - rest.1 * now.0);
            let len = cos.hypot(sin);
            let (cos, sin) = if len > 1e-9 { (cos / len, sin / len) } else { (1.0, 0.0) };
            *d = (self.tx[k] * cos - self.ty[k] * sin, self.tx[k] * sin + self.ty[k] * cos);
        }
        dl.begin();
        dl.mv(body, x[0], y[0]);
        for i in 0..RING {
            let j = (i + 1) % RING;
            let reach = (x[j] - x[i]).hypot(y[j] - y[i]) / 3.0;
            let (a, b) = (dir[i], dir[j]);
            dl.cubic(body, x[i] + a.0 * reach, y[i] + a.1 * reach, x[j] - b.0 * reach, y[j] - b.1 * reach, x[j], y[j]);
        }
        dl.close();
        dl.fill(c.base, 1.0);
        dl.save();
        dl.clip();

        // the thin shadow the hat casts on the box (unless it is switched off)
        if g.shade > 0.0 {
            dl.begin();
            dl.mv(hat_xf, hat_l, hat_b);
            dl.line(hat_xf, hat_r, hat_b);
            dl.line(hat_xf, hat_r, hat_b + g.shade * u);
            dl.line(hat_xf, hat_l, hat_b + g.shade * u);
            dl.close();
            dl.fill(c.shade, 1.0);
        }

        // the face turns a little with the gaze; the eyes travel further than the rest
        let face = body.translate(lay.fx, lay.fy);
        let eyes = face.translate(lay.ex, lay.ey);

        if self.blush && p[BLUSH] > 0.02 {
            for side in [-1.0f32, 1.0] {
                // under the eyes, but never below the bottom of the box, where its round corners curve up
                let a = g.bw / 2.0;
                let rb = clamp(g.r + p[RD], 2.0, a);
                let x = (g.cheek_dx + 7.2 * k).min(a);
                let over = (x - (a - rb)).max(0.0);
                let floor = -(rb - (rb * rb - over * over).max(0.0).sqrt());
                let cheek_y = (g.eye_y + g.eh + 7.0 * k).min(floor - lay.fy - lay.ey - 4.4 * k - 3.0);
                dl.ellipse(eyes, side * g.cheek_dx, cheek_y, 7.2 * k, 4.4 * k);
                dl.fill(c.blush, p[BLUSH] * 0.8);
            }
        }

        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (t, b) = (lay.top[i], lay.bottom[i]);
            let open = clamp((t + b) / (2.0 * g.eh), 0.0, 1.3);
            let eye = eyes.translate(side * g.eye_dx, g.eye_y).rotate(-side * p[ET]).scale(p[ES], p[ES]);
            let q = 4.0 / 3.0;
            dl.begin();
            dl.mv(eye, -g.ew, 0.0);
            dl.cubic(eye, -g.ew, -q * t, g.ew, -q * t, g.ew, 0.0);
            dl.cubic(eye, g.ew, q * b, -g.ew, q * b, -g.ew, 0.0);
            dl.close();
            dl.fill(c.ink, 1.0);
            dl.stroke(c.ink, 1.0, g.eline * eye.unit());
            if c.dark_ink && open > 0.36 {
                dl.save();
                dl.clip();
                let r = g.ew * (3.5 / 9.6); // the highlight grows with the eye
                dl.ellipse(eye, -g.ew * 0.26 + p[GX] * 1.3, -t * 0.4 + p[GY] * 1.2, r, r);
                dl.fill([1.0, 1.0, 1.0], smooth(0.36, 0.7, open));
                dl.restore();
            }
        }

        // mouth
        {
            let w = g.mw * p[MW];
            let curve = p[MC] * g.mc;
            let open = lay.open;
            let cy = -curve * 2.2;
            let mid = curve * 3.2;
            let mouth = face.translate(p[MX] + lay.ex * 0.45, lay.mouth_y);
            if self.tongue && p[TG] > 0.03 {
                dl.ellipse(mouth, w * 0.42, mid * 0.5 + 3.4 * g.mc * p[TG], 3.7 * k * g.mc, 4.4 * k * g.mc * p[TG]);
                dl.fill(c.tongue, 1.0);
            }
            dl.begin();
            dl.mv(mouth, -w, cy);
            dl.quad(mouth, 0.0, 2.0 * mid - cy, w, cy);
            dl.quad(mouth, 0.0, 2.0 * (mid + open * g.mo) - cy, -w, cy);
            dl.close();
            dl.fill(c.ink, 1.0);
            dl.stroke(c.ink, 1.0, g.mline * mouth.unit());
            if self.tongue && open > 0.3 {
                dl.save();
                dl.clip();
                dl.ellipse(mouth, 0.0, mid + open * g.mo - 1.0, w * 0.62, open * g.mo * 0.47);
                dl.fill(c.tongue, smooth(0.3, 0.6, open));
                dl.restore();
            }
        }
        dl.restore();
        dl.restore();

        // the hat, on top of everything: a straight bottom edge, straight sides, its own corners at the top and the bottom.
        // Path: up the left side, top left corner, across the top, top right corner, down the right side,
        // bottom right corner, back along the bottom, bottom left corner.
        let (r, f) = self.hat_radii(hat_r - hat_l, hat_b - hat_t, u);
        let (q, qf) = (r * KAPPA, f * KAPPA);
        let body = hat_xf;
        dl.begin();
        dl.mv(body, hat_l, hat_b - f);
        dl.line(body, hat_l, hat_t + r);
        dl.cubic(body, hat_l, hat_t + r - q, hat_l + r - q, hat_t, hat_l + r, hat_t);
        dl.line(body, hat_r - r, hat_t);
        dl.cubic(body, hat_r - r + q, hat_t, hat_r, hat_t + r - q, hat_r, hat_t + r);
        dl.line(body, hat_r, hat_b - f);
        dl.cubic(body, hat_r, hat_b - f + qf, hat_r - f + qf, hat_b, hat_r - f, hat_b);
        dl.line(body, hat_l + f, hat_b);
        dl.cubic(body, hat_l + f - qf, hat_b, hat_l, hat_b - f + qf, hat_l, hat_b - f);
        dl.close();
        dl.fill(c.lid, 1.0);
    }
}
