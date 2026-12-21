//! The look: colours, shapes and the adjustable style, and the geometry they give the box and its hat.

use super::*;

/// Named colours. The first one, Kiste orange, is the default.
pub(crate) static COLORS: [(&[u8], u32); 12] = [
    (b"orange\0", 0xf2541b),
    (b"amber\0", 0xf59f1c),
    (b"sun\0", 0xeebd25),
    (b"leaf\0", 0x4fae58),
    (b"teal\0", 0x22ab9b),
    (b"sky\0", 0x2f9cf0),
    (b"indigo\0", 0x5a6df0),
    (b"violet\0", 0x9660ea),
    (b"pink\0", 0xea5aa2),
    (b"rose\0", 0xe2464b),
    (b"sand\0", 0xc2956a),
    (b"slate\0", 0x687282),
];

//                                width  height bottom corners  hat's share of the height
pub(crate) static SHAPES: [(&[u8], f32, f32, f32, f32); 5] = [
    (b"cube\0", 112.0, 100.0, 30.0, 0.22), // the plain box
    (b"tall\0", 98.0, 110.0, 30.0, 0.2),   // a carton
    (b"wide\0", 130.0, 86.0, 28.0, 0.23),  // a shoe box
    (b"soft\0", 108.0, 102.0, 48.0, 0.22), // a round-bottomed tin
    (b"crate\0", 116.0, 94.0, 13.0, 0.22), // sharp corners
];

/// Everything about the look that can be adjusted, with its range. A shape is a preset of these.
//                                       smallest  largest
pub(crate) static STYLE: [(&[u8], f32, f32); NSTYLE] = [
    (b"width\0", 80.0, 150.0),  // the box's width
    (b"height\0", 70.0, 130.0), // its height, hat included
    (b"corner\0", 0.0, 1.0),    // the box's bottom corners, as a share of half its width
    (b"hat\0", 0.12, 0.4),      // the hat's height, as a share of the box's height
    (b"hat_round\0", 0.0, 1.0), // the hat's top corners, as a share of the hat's height
    (b"hat_foot\0", 0.0, 1.0),  // the hat's bottom corners, as a share of the hat's height (what the top leaves)
    (b"overhang\0", 0.0, 8.0),  // how far the hat reaches past the box on each side
    (b"shadow\0", 0.0, 1.0),    // the shadow line under the hat: 1 on, 0 off
    (b"eyes\0", 0.6, 1.5),      // eye size
    (b"eye_gap\0", 0.6, 1.4),   // how far apart the eyes are
    (b"mouth\0", 0.5, 1.6),     // mouth size
    (b"line\0", 0.5, 1.6),      // the weight of the lines of the eyes and the mouth
];
pub const NSTYLE: usize = 12;
pub(crate) const S_WIDTH: usize = 0;
pub(crate) const S_HEIGHT: usize = 1;
pub(crate) const S_CORNER: usize = 2;
pub(crate) const S_HAT: usize = 3;
pub(crate) const S_HAT_ROUND: usize = 4;
pub(crate) const S_HAT_FOOT: usize = 5;
pub(crate) const S_OVERHANG: usize = 6;
pub(crate) const S_SHADOW: usize = 7;
pub(crate) const S_EYES: usize = 8;
pub(crate) const S_EYE_GAP: usize = 9;
pub(crate) const S_MOUTH: usize = 10;
pub(crate) const S_LINE: usize = 11;

/// The style a shape stands for.
pub(crate) fn preset(shape: usize) -> [f32; NSTYLE] {
    let (_, bw, bh, r, share) = SHAPES[shape.min(SHAPES.len() - 1)];
    let hat = bh * share;
    let hat_r = r.min(hat * 0.72); // round at the top: the corner ends well above the seam
                                   // the hat's bottom corners slightly round, no shadow line under the hat
    [bw, bh, r / (bw / 2.0), share, hat_r / hat, 0.25, LIP, 0.0, 1.0, 1.0, 1.0, 1.0]
}

pub(crate) type Rgb = [f32; 3];

pub(crate) fn rgb(hex: u32) -> Rgb {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0]
}
pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub(crate) base: Rgb,  // the box
    pub(crate) lid: Rgb,   // the hat, lit from above
    pub(crate) shade: Rgb, // the shadow the hat casts on the box
    pub(crate) ink: Rgb,   // eyes and mouth
    pub(crate) blush: Rgb, // a rosy tint of its own colour
    pub(crate) tongue: Rgb,
    pub(crate) dark_ink: bool,
}

pub(crate) fn look(hex: u32) -> Look {
    let base = rgb(hex);
    let lum = 0.2126 * base[0] + 0.7152 * base[1] + 0.0722 * base[2];
    let dark_ink = lum > 0.3; // dark boxes get light eyes
    Look {
        base,
        // on a pale box the hat is the darker part
        lid: if lum > 0.78 { mix(base, rgb(0x8a6a50), 0.13) } else { mix(base, rgb(0xfff6e4), 0.3) },
        shade: mix(base, rgb(0x2e0a22), 0.24),
        ink: if dark_ink { mix(base, rgb(0x140a0e), 0.9) } else { rgb(0xfaf6f0) },
        blush: mix(mix(base, rgb(0xffffff), 0.3), rgb(0xff6f96), 0.34),
        tongue: rgb(0xff808e),
        dark_ink,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Geom {
    pub(crate) bw: f32,
    pub(crate) bh: f32,
    /// Radius of the body's bottom corners.
    pub(crate) r: f32,
    /// Height of the hat, the radius of its two top corners and of its two bottom corners.
    pub(crate) hat: f32,
    pub(crate) hat_r: f32,
    pub(crate) hat_f: f32,
    /// How far the hat overhangs the box on each side (never less than its bottom corners' radius),
    /// and how far the body reaches up inside it.
    pub(crate) lip: f32,
    pub(crate) tuck: f32,
    /// Radius of the body's top corners, inside the hat where the body is never drawn.
    pub(crate) rt: f32,
    /// Height of the shadow line under the hat (0 when it is off).
    pub(crate) shade: f32,
    /// Line weights of the eyes and the mouth; the mouth's half width, how far it opens, how much it curves.
    pub(crate) eline: f32,
    pub(crate) mline: f32,
    pub(crate) mw: f32,
    pub(crate) mo: f32,
    pub(crate) mc: f32,
    /// Where the hat's bottom edge rests: the seam.
    pub(crate) seam: f32,
    pub(crate) k: f32,
    pub(crate) eye_dx: f32,
    pub(crate) eye_y: f32,
    pub(crate) ew: f32,
    pub(crate) eh: f32,
    pub(crate) mouth_y: f32,
    pub(crate) cheek_dx: f32,
    /// How many outline points each of the nine parts of the body's outline gets (see `jelly`).
    pub(crate) ring: [usize; 9],
    /// Zoom that makes the box fill the frame and still leaves room to hop.
    pub(crate) z: f32,
    /// Zoom of the compact framing, where the box sits in the middle.
    pub(crate) zc: f32,
}

pub(crate) fn geom(st: &[f32; NSTYLE], level: bool) -> Geom {
    let (bw, bh) = (st[S_WIDTH], st[S_HEIGHT]);
    let a = bw / 2.0;
    let k = clamp(bw.min(bh) / 100.0, 0.82, 1.08);
    let hat = bh * st[S_HAT];
    let seam = -(bh - hat);
    let hat_r = (st[S_HAT_ROUND] * hat).min(a + st[S_OVERHANG]);
    let hat_f = (st[S_HAT_FOOT] * hat).min(hat - hat_r).max(0.0);
    // The hat reaches past the box by at least its bottom corners' radius, plus a little for the
    // wobble of the box's sides: where those corners curve in, they never cut inside the box's side.
    let lip = if hat_f > 0.0 { st[S_OVERHANG].max(hat_f + 0.6) } else { st[S_OVERHANG] };
    let shade = 3.2 * k * st[S_SHADOW];

    // The face: if big eyes and a big mouth would not fit in the box below the hat, both shrink until they do.
    // Calibrated so that every preset keeps its face as it is. Everything but the fixed space between
    // the eyes and the mouth shrinks: the eyes, the mouth and the weight of their lines.
    let room = (bh - hat - shade - LEVEL_GAP - CHIN - 6.0) * 1.25;
    let parts = 13.4 * k * st[S_EYES] * 2.6 + 15.0 * k * st[S_MOUTH] * 0.9 + 8.5 * k * st[S_LINE];
    let fit = clamp((room - 11.1 * k) / parts, 0.1, 1.0);
    let (eline, mline) = (4.2 * k * st[S_LINE] * fit, 4.3 * k * st[S_LINE] * fit);
    let (es, ms) = (st[S_EYES] * fit, st[S_MOUTH] * fit);
    let (ew, eh) = (9.6 * k * es, 13.4 * k * es);
    let (mw, mo, mc) = (9.8 * k * ms, 15.0 * k * ms, ms);
    let drop = eh + 11.1 * k; // from the eyes' centre line to the mouth's

    let eye_y = if level {
        // the resting face sits in the middle of the box below the hat: from the shadow under the hat to
        // the top of the open eyes is as far as from the bottom of the resting smile to the bottom of the box
        let face_top = eh + eline / 2.0; // above eye_y: the open eye and half its line
        let face_bottom = drop + PARAMS[MC].0 * 3.2 * mc + mline / 2.0; // below eye_y: the mouth, its resting smile, half its line
        (seam + shade + face_top - face_bottom) / 2.0
    } else {
        seam + 10.5 * k + eh // a clear band of box between the hat and the eyes
    };
    // The body reaches a little way up into the hat with small top corners. It is only ever drawn below
    // the hat's bottom edge, so up there it just has to be present, and its corners finish above the edge.
    let tuck = TUCK.min(hat - 0.5);
    let rt = 3.0f32.min(tuck - 1.0).max(0.5);
    // The outline points: a fixed number on every round corner, so a small corner is as smooth as
    // a big one; the rest along the straight parts by their length. Fixed per look, so a point keeps
    // its place on the outline while the body moves.
    let ring = {
        let height = bh - hat + tuck;
        let rb = clamp(st[S_CORNER] * a, 2.0, a.min(height - rt) - 0.5);
        let side = height - rt - rb;
        let straight = [(0usize, a - rt), (2, side), (4, 2.0 * (a - rb)), (6, side), (8, a - rt)];
        let free = RING - 4 * CORNER_PTS;
        let total: f32 = straight.iter().map(|s| s.1.max(0.0)).sum::<f32>().max(1e-3);
        let mut counts = [CORNER_PTS; 9];
        let mut left = [0.0f32; 9];
        let mut given = 0;
        for &(k, len) in &straight {
            let exact = len.max(0.0) / total * free as f32;
            // a straight part with no length (a fully round bottom) gets no point of its own
            counts[k] = if len < 0.5 { 0 } else { (exact as usize).max(1) };
            left[k] = if len < 0.5 { f32::MIN } else { exact - counts[k] as f32 };
            given += counts[k];
        }
        // hand out what rounding left over, largest remainder first (or take back, smallest first)
        while given != free {
            let more = given < free;
            let pick =
                straight.iter().filter(|s| s.1 >= 0.5).map(|s| s.0).filter(|&k| more || counts[k] > 1).fold(
                    None,
                    |best: Option<usize>, k| match best {
                        Some(b) if (more && left[b] >= left[k]) || (!more && left[b] <= left[k]) => Some(b),
                        _ => Some(k),
                    },
                );
            let k = pick.unwrap_or(4);
            if more {
                counts[k] += 1;
                left[k] -= 1.0;
                given += 1;
            } else {
                counts[k] -= 1;
                left[k] += 1.0;
                given -= 1;
            }
        }
        counts
    };
    // the eyes keep apart from each other and from the sides of the box
    let eye_dx = (bw * 0.205 * st[S_EYE_GAP]).min(a - ew * 1.4 - 4.0).max(ew * 1.25);
    Geom {
        bw,
        bh,
        r: st[S_CORNER] * a,
        hat,
        hat_r,
        hat_f,
        lip,
        tuck,
        rt,
        shade,
        eline,
        mline,
        mw,
        mo,
        mc,
        seam,
        k,
        eye_dx,
        eye_y,
        ew,
        eh,
        mouth_y: eye_y + drop,
        cheek_dx: (eye_dx + 17.0 * k).min(a - 4.0 - 7.2 * k - 5.8),
        ring,
        z: (150.0 / (bw + 2.0 * lip)).min(118.0 / bh),
        zc: (88.0 / (a + lip + 14.0)).min(88.0 / (bh / 2.0 + 10.0)),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Xf {
    pub(crate) a: f32,
    pub(crate) b: f32,
    pub(crate) c: f32,
    pub(crate) d: f32,
    pub(crate) e: f32,
    pub(crate) f: f32,
}

impl Xf {
    pub(crate) const ID: Xf = Xf { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
    /// `self` after `o`: points go through `o` first.
    pub(crate) fn then(self, o: Xf) -> Xf {
        Xf {
            a: self.a * o.a + self.c * o.b,
            b: self.b * o.a + self.d * o.b,
            c: self.a * o.c + self.c * o.d,
            d: self.b * o.c + self.d * o.d,
            e: self.a * o.e + self.c * o.f + self.e,
            f: self.b * o.e + self.d * o.f + self.f,
        }
    }
    pub(crate) fn translate(self, x: f32, y: f32) -> Xf {
        self.then(Xf { e: x, f: y, ..Xf::ID })
    }
    pub(crate) fn rotate(self, r: f32) -> Xf {
        let (s, c) = r.sin_cos();
        self.then(Xf { a: c, b: s, c: -s, d: c, e: 0.0, f: 0.0 })
    }
    pub(crate) fn scale(self, x: f32, y: f32) -> Xf {
        self.then(Xf { a: x, d: y, ..Xf::ID })
    }
    pub(crate) fn inverse(self) -> Xf {
        let det = self.a * self.d - self.b * self.c;
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Xf { a, b, c, d, e: -(a * self.e + c * self.f), f: -(b * self.e + d * self.f) }
    }
    #[inline]
    pub(crate) fn at(self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }
    /// The uniform scale it applies, for line widths.
    pub(crate) fn unit(self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }
}
