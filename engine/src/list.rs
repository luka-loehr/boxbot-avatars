//! The display list as it is built: paths made of cubic Bézier curves only.

use super::*;

/// Builds the display list. Every segment it emits is a cubic Bézier curve: straight edges are
/// cubics with their handles on the line, and quadratic curves are raised to the cubic that traces
/// exactly the same curve. One kind of segment everywhere means every renderer draws one smooth
/// curve type, with the same smoothing along every edge and no corner where none is meant.
pub(crate) struct List<'a> {
    pub(crate) out: &'a mut Vec<f32>,
    /// Where the current path is, in frame coordinates: the start of the next segment.
    pub(crate) at: (f32, f32),
}

impl List<'_> {
    pub(crate) fn begin(&mut self) {
        self.out.push(OP_BEGIN);
    }
    pub(crate) fn mv(&mut self, m: Xf, x: f32, y: f32) {
        let p = m.at(x, y);
        self.out.extend_from_slice(&[OP_MOVE, p.0, p.1]);
        self.at = p;
    }
    /// A straight edge, as a cubic whose handles sit at a third and two thirds along it.
    pub(crate) fn line(&mut self, m: Xf, x: f32, y: f32) {
        let (a, p) = (self.at, m.at(x, y));
        let third = |t: f32| (lerp(a.0, p.0, t), lerp(a.1, p.1, t));
        self.emit(third(1.0 / 3.0), third(2.0 / 3.0), p);
    }
    /// A quadratic curve, as the cubic that traces exactly the same curve.
    pub(crate) fn quad(&mut self, m: Xf, cx: f32, cy: f32, x: f32, y: f32) {
        let (a, c, p) = (self.at, m.at(cx, cy), m.at(x, y));
        let raise = |from: (f32, f32)| (lerp(from.0, c.0, 2.0 / 3.0), lerp(from.1, c.1, 2.0 / 3.0));
        self.emit(raise(a), raise(p), p);
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cubic(&mut self, m: Xf, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.emit(m.at(ax, ay), m.at(bx, by), m.at(x, y));
    }
    pub(crate) fn emit(&mut self, a: (f32, f32), b: (f32, f32), p: (f32, f32)) {
        self.out.extend_from_slice(&[OP_CUBIC, a.0, a.1, b.0, b.1, p.0, p.1]);
        self.at = p;
    }
    pub(crate) fn close(&mut self) {
        self.out.push(OP_CLOSE);
    }
    pub(crate) fn fill(&mut self, c: Rgb, a: f32) {
        self.out.extend_from_slice(&[OP_FILL, c[0], c[1], c[2], a]);
    }
    pub(crate) fn stroke(&mut self, c: Rgb, a: f32, w: f32) {
        self.out.extend_from_slice(&[OP_STROKE, c[0], c[1], c[2], a, w]);
    }
    pub(crate) fn save(&mut self) {
        self.out.push(OP_SAVE);
    }
    pub(crate) fn restore(&mut self) {
        self.out.push(OP_RESTORE);
    }
    pub(crate) fn clip(&mut self) {
        self.out.push(OP_CLIP);
    }
    pub(crate) fn ellipse(&mut self, m: Xf, cx: f32, cy: f32, rx: f32, ry: f32) {
        let (kx, ky) = (rx * KAPPA, ry * KAPPA);
        self.begin();
        self.mv(m, cx + rx, cy);
        self.cubic(m, cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry);
        self.cubic(m, cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy);
        self.cubic(m, cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry);
        self.cubic(m, cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy);
        self.close();
    }
}
