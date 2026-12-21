//! The promises, each checked for every shape and for styles at the edges of their ranges.

use super::probes::*;
use super::*;

#[test]
fn every_state_draws_a_well_formed_finite_list() {
    for s in 0..NS as u8 {
        let mut bot = Bot::new(7, IDLE);
        bot.set_state(s, true);
        for _ in 0..240 {
            bot.step(1.0 / 60.0);
        }
        let list = bot.draw().to_vec();
        assert!(walk(&list) > 80, "state {s}");
        assert!(list.iter().all(|v| v.is_finite()), "state {s}");
    }
}

#[test]
fn every_segment_is_a_cubic_bezier() {
    torture(|bot, what| {
        let list = bot.draw().to_vec();
        let mut i = 0;
        while i < list.len() {
            assert!(list[i] != OP_LINE && list[i] != OP_QUAD, "{what}: a segment that is not a cubic Bézier curve");
            i += 1 + args(list[i]);
        }
    });
}

#[test]
fn every_coordinate_stays_close_to_the_frame() {
    // The frame is the square 0..1. Nothing in the list, not even a clip that is never seen, may
    // reach more than a few frame widths out of it: a renderer that works in 32-bit floats keeps
    // its sub-pixel precision only near the frame.
    torture(|bot, what| {
        let list = bot.draw().to_vec();
        let mut i = 0;
        while i < list.len() {
            let n = args(list[i]);
            if matches!(list[i] as u32, 2..=5) {
                for &v in &list[i + 1..=i + n] {
                    assert!((-3.0..=4.0).contains(&v), "{what}, state {}: a coordinate at {v}", bot.state());
                }
            }
            i += 1 + n;
        }
    });
}

#[test]
fn the_box_is_drawn_true_to_its_shape() {
    // At rest, the drawn outline of the box (its Bézier curves, sampled) follows the exact rounded
    // box: no dent cut across a small corner, no bulge past a straight side.
    let looks: [&[(usize, f32)]; 4] = [&[], &[(S_CORNER, LO)], &[(S_CORNER, HI)], &[(S_WIDTH, HI), (S_HEIGHT, LO), (S_CORNER, 0.05)]];
    for shape in 0..SHAPES.len() as u8 {
        for extra in looks {
            let mut bot = Bot::new(4, IDLE);
            bot.set_shape(shape);
            for &(k, v) in extra {
                bot.set_style(k, v);
            }
            for _ in 0..600 {
                bot.step(1.0 / 60.0); // reduced motion, idle: the jelly settles
            }
            let (g, p) = (bot.geom, bot.p);
            let a = g.bw / 2.0;
            let top = g.seam + bot.lay.ld - g.tuck;
            let rt = g.rt.min(-top * 0.3);
            let rb = clamp(g.r + p[RD], 2.0, a.min(-top - rt) - 0.5);
            // distance from the exact outline: a box from -a..a and top..0 with round corners
            let off = |x: f32, y: f32| {
                if y < top + rt || y > -rb {
                    // a top or a bottom corner zone: the round corner, or the flat edge between them
                    let (r, cy, edge) = if y < top + rt { (rt, top + rt, top - y) } else { (rb, -rb, y) };
                    let dx = x.abs() - (a - r);
                    if dx > 0.0 {
                        dx.hypot(y - cy) - r
                    } else {
                        edge
                    }
                } else {
                    x.abs() - a // a straight side
                }
            };
            let inv = bot.body_xf().inverse();
            let list = bot.draw().to_vec();
            let body: Vec<_> = drawn_by_path(&list).into_iter().filter(|q| q.2 == 1).collect();
            assert!(body.len() > 4 * RING, "shape {shape} {extra:?}: the box is not one path of curves");
            let worst = body.iter().map(|&(x, y, _)| inv.at(x, y)).map(|(x, y)| off(x, y).abs()).fold(0.0f32, f32::max);
            assert!(worst < 0.05, "shape {shape} {extra:?}: the drawn box is off its shape by {worst:.3}");
        }
    }
}

#[test]
fn it_never_leaves_the_frame() {
    let mut tightest = 1.0f32;
    torture(|bot, what| {
        let state = bot.state();
        // everything it draws: body, hat, shadow, eyes, mouth
        for (x, y, path) in drawn_by_path(bot.draw()) {
            let d = x.min(y).min(1.0 - x).min(1.0 - y);
            tightest = tightest.min(d);
            assert!(d >= 0.012, "{what}, state {state}: path {path} drew at {x:.3}, {y:.3}; lift {:.1}, squash {:.2}", bot.p[Y], bot.p[SQ]);
        }
    });
    assert!(tightest < 0.2, "the test never came near an edge: {tightest}");
}

#[test]
fn the_hat_is_always_a_cap() {
    // Whatever the box is doing, the hat that reaches the screen has a straight bottom edge and
    // sides at a right angle to it, and it is as wide as the body it sits on, plus its lip.
    torture(|bot, what| {
        let state = bot.state();
        let hat = hat_path(bot.draw());
        // drawing order (end points): left foot top, left side top, top left, top right, right side top,
        // right foot top, bottom right, bottom left, back to the start
        assert_eq!(hat.len(), 9, "{what}, state {state}: the hat is not one closed cap");
        let (lf, lt, rt, rf, br, bl) = (hat[0], hat[1], hat[4], hat[5], hat[6], hat[7]);
        let along = (rf.0 - lf.0, rf.1 - lf.1); // across the hat, parallel to its bottom edge
        let width = along.0.hypot(along.1);
        for (foot, head) in [(lf, lt), (rf, rt)] {
            let up = (head.0 - foot.0, head.1 - foot.1);
            let len = up.0.hypot(up.1);
            if len > 1e-3 {
                let cos = (along.0 * up.0 + along.1 * up.1) / (width * len);
                assert!(cos.abs() < 1e-3, "{what}, state {state}: a side of the hat leans, cos {cos}");
            }
        }
        // the bottom edge is straight and parallel to the line across, and nothing bulges below it
        for &(x, y) in &hat {
            let below = (along.0 * (y - bl.1) - along.1 * (x - bl.0)) / width;
            assert!(below < 1e-4, "{what}, state {state}: the hat's bottom edge is not straight");
        }
        let tilt = (along.0 * (br.1 - bl.1) - along.1 * (br.0 - bl.0)) / width;
        assert!(tilt.abs() < 1e-4, "{what}, state {state}: the hat's bottom edge is not parallel to its top");
        // the box is drawn only below the hat's bottom edge, reaching OVERLAP up under it: the first
        // path is a clip parallel to that edge, just inside the hat
        let list = bot.draw().to_vec();
        assert!(list[0] == OP_SAVE && list[1] == OP_BEGIN && list[2] == OP_MOVE && list[5] == OP_CUBIC, "{what}: no clip under the hat");
        let (c0, c1) = ((list[3], list[4]), (list[10], list[11]));
        let off = |(x, y): (f32, f32)| ((c1.0 - c0.0) * (y - c0.1) - (c1.1 - c0.1) * (x - c0.0)) / (c1.0 - c0.0).hypot(c1.1 - c0.1);
        let (ol, or) = (off(bl), off(br));
        // parallel to the hat's bottom edge, and a little inside the hat (the hat is above the clip line)
        assert!((ol - or).abs() < 1e-4, "{what}, state {state}: the clip is not parallel to the hat's bottom edge");
        let top = off(hat[2]); // a point on the hat's top edge is on the hat's side of the clip line
        assert!(ol * top < 0.0 && ol.abs() > 0.002 && ol.abs() < 0.03, "{what}, state {state}: the box does not reach just under the hat ({ol})");
        if bot.level {
            // the level hat is level with the ground (the body beside it is checked on screen in the_level_hat_clears_the_face)
            assert!((along.1 / width).abs() < 1e-4, "{what}, state {state}: the level hat is not level");
            return;
        }
        // the hat keeps its height, and where the box meets its bottom edge the flat part of that edge
        // spans the whole box (above it the box is never drawn)
        let (l, r, t, b) = bot.hat_box();
        assert!((b - t - bot.geom.hat).abs() < 1e-3, "{what}, state {state}: the hat changed its height");
        let (_, f) = bot.hat_radii(r - l, b - t, 1.0);
        for x in crossings(&outline(bot), b) {
            assert!(
                x >= l + f - 0.05 && x <= r - f + 0.05,
                "{what}, state {state}: the box at {x:.1} reaches past the hat ({l:.1}..{r:.1}, corners {f:.1})"
            );
        }
    });
}

#[test]
fn the_hat_stays_above_the_eyes_and_the_mouth_below_them() {
    torture(|bot, what| {
        let (p, g, lay) = (bot.p, bot.geom, bot.lay);
        let state = bot.state();
        let line = g.eline * p[ES];
        let shadow = bot.hat_box().3 + g.shade;
        let mut lowest_eye = f32::MIN;
        for i in 0..2 {
            let top = lay.fy + lay.ey + g.eye_y - p[ES] * lay.top[i].max(0.0) - line / 2.0;
            lowest_eye = lowest_eye.max(lay.fy + lay.ey + g.eye_y + p[ES] * lay.bottom[i].max(0.0) + line / 2.0);
            let gap = if bot.level { GAP_MIN } else { BROW_GAP };
            assert!(shadow <= top - gap * 0.5, "{what}, state {state}: hat {shadow:.1} reaches eye {top:.1}");
        }
        if !bot.level && bot.style == preset(bot.shape as usize) {
            assert!(lay.ld >= -LIFT_MAX - 0.01, "{what}: the hat lifted {:.1}", -lay.ld);
        }
        // the mouth: under the eyes, above the chin
        let mline = g.mline;
        let curve = p[MC] * g.mc;
        let mouth_top = lay.fy + lay.mouth_y + (-curve * 2.2).min(curve * 3.2) - mline / 2.0;
        let mouth_bottom = lay.fy + lay.mouth_y + (-curve * 2.2).max(curve * 3.2 + lay.open * g.mo) + mline / 2.0;
        assert!(mouth_top >= lowest_eye + FACE_GAP * 0.5, "{what}, state {state}: mouth {mouth_top:.1} reaches eye {lowest_eye:.1}");
        assert!(mouth_bottom <= -CHIN * 0.5, "{what}, state {state}: the mouth reaches the chin at {mouth_bottom:.1}");
    });
}

#[test]
fn the_level_hat_clears_the_face() {
    // Measured on screen: every point along the top of both eyes and of the mouth stays below the
    // level hat's shadow, with a gap; the hat keeps its height; and where the box meets the hat's
    // bottom edge, the flat part of that edge spans it.
    torture(|bot, what| {
        if !bot.level {
            return;
        }
        let (p, g, lay) = (bot.p, bot.geom, bot.lay);
        let state = bot.state();
        let body = bot.body_xf();
        let u = body.unit();
        let (l, r, t, b) = bot.level_hat(body);
        let (_, f) = bot.hat_radii(r - l, b - t, u);
        let floor = b + g.shade * u; // the shadow's lower edge
        let face = body.translate(lay.fx, lay.fy);
        let eyes = face.translate(lay.ex, lay.ey);
        let bez = |t: f32, a: f32, b: f32, c: f32, d: f32| {
            let m = 1.0 - t;
            m * m * m * a + 3.0 * m * m * t * b + 3.0 * m * t * t * c + t * t * t * d
        };
        let q = 4.0 / 3.0;
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let eye = eyes.translate(side * g.eye_dx, g.eye_y).rotate(-side * p[ET]).scale(p[ES], p[ES]);
            let half = g.eline * eye.unit() / 2.0;
            let t = lay.top[i];
            for n in 0..=16 {
                let s = n as f32 / 16.0;
                let (x, y) = eye.at(bez(s, -g.ew, -g.ew, g.ew, g.ew), bez(s, 0.0, -q * t, -q * t, 0.0));
                let gap = (y - half - floor) / u;
                assert!(gap > GAP_MIN * 0.5, "{what}, state {state}: the eye at {x:.3} comes within {gap:.2} of the hat");
            }
        }
        let w = g.mw * p[MW];
        let cy = -p[MC] * g.mc * 2.2;
        let mid = p[MC] * g.mc * 3.2;
        let mouth = face.translate(p[MX] + lay.ex * 0.45, lay.mouth_y);
        let half = g.mline * u / 2.0;
        for n in 0..=16 {
            let s = n as f32 / 16.0;
            let m = 1.0 - s;
            let (_, y) = mouth.at(w * (s * s - m * m), cy * m * m + 2.0 * m * s * (2.0 * mid - cy) + cy * s * s);
            assert!(y - half > floor, "{what}, state {state}: the mouth reaches the hat");
        }
        assert!((b - t - g.hat * u).abs() < 1e-5, "{what}, state {state}: the level hat changed its height");
        let on_screen: Vec<_> = outline(bot).into_iter().map(|(x, y)| body.at(x, y)).collect();
        for x in crossings(&on_screen, b) {
            assert!(x >= l + f - 2e-4 && x <= r - f + 2e-4, "{what}, state {state}: the box at {x:.4} reaches past the hat");
        }
        // and where it reaches up under the hat, the hat (with its round bottom corners) still covers it
        let ov = OVERLAP * u;
        let inset = f - (f * f - (f - ov).max(0.0).powi(2)).max(0.0).sqrt();
        for x in crossings(&on_screen, b - ov) {
            assert!(x >= l + inset - 2e-4 && x <= r - inset + 2e-4, "{what}, state {state}: the box shows beside the hat at {x:.4}");
        }
    });
}

#[test]
fn rapid_interrupts_never_jump() {
    // A new state every 0.12 s, gestures and pokes on top, stepped in very small steps.
    // Smooth motion covers little ground in 1/480 s however fast it is; a jump does not shrink
    // with the step, so it would stand out.
    let mut bot = Bot::new(3, IDLE);
    bot.set_reduced_motion(false); // the full performance is the harder case
    let mut prev = silhouette(&bot);
    let mut worst = 0.0f32;
    let step = 1.0 / 480.0;
    for tick in 0..28_800u32 {
        if tick % 56 == 0 {
            bot.set_state(((tick / 56) * 5 % NS as u32) as u8, false);
        }
        if tick % 248 == 0 {
            bot.play((tick / 248 % NG as u32) as u8);
        }
        if tick % 776 == 0 {
            bot.poke(0.5, 0.6);
        }
        bot.set_pointer((tick as f32 * 0.004).sin() * 2.0, (tick as f32 * 0.003).cos() * 2.0, tick % 4800 < 3600);
        bot.step(step);
        let now = silhouette(&bot);
        for (a, b) in now.iter().zip(&prev) {
            worst = worst.max((a.0 - b.0).hypot(a.1 - b.1));
        }
        prev = now;
    }
    // the fastest honest motion, several hops stacked, is about 6 frame heights per second
    assert!(worst < 0.02, "largest move in 1/480 s was {worst} of the frame");
}

#[test]
fn a_sleeping_bot_wakes_before_it_works() {
    let mut bot = Bot::new(1, ASLEEP);
    bot.set_state(WORKING, false);
    assert_eq!(bot.state(), WAKING);
    assert_eq!(bot.target(), WORKING);
    for _ in 0..90 {
        bot.step(1.0 / 60.0);
    }
    assert_eq!(bot.state(), WORKING);
}

#[test]
fn done_returns_to_idle() {
    let mut bot = Bot::new(1, IDLE);
    bot.set_state(DONE, false);
    for _ in 0..120 {
        bot.step(1.0 / 60.0);
    }
    assert_eq!(bot.state(), IDLE);
}

#[test]
fn blush_and_tongue_are_off_until_switched_on() {
    let pinks = |bot: &mut Bot| {
        let (blush, tongue) = (bot.look.blush, bot.look.tongue);
        let list = bot.draw();
        let (mut n, mut i) = (0, 0);
        while i < list.len() {
            if list[i] == OP_FILL {
                let colour = [list[i + 1], list[i + 2], list[i + 3]];
                if colour == blush || colour == tongue {
                    n += 1;
                }
            }
            i += 1 + args(list[i]);
        }
        n
    };
    let mut bot = Bot::new(5, IDLE);
    bot.set_state(WORKING, true);
    bot.step(2.0);
    assert_eq!(pinks(&mut bot), 0);
    bot.set_blush(true);
    bot.set_tongue(true);
    assert!(pinks(&mut bot) >= 3);
}

#[test]
fn the_level_hat_is_the_default() {
    // a new bot's hat stays level while the box tilts; switched off, it turns with the box
    for (level, expect_level) in [(None, true), (Some(false), false)] {
        let mut bot = Bot::new(5, IDLE);
        if let Some(on) = level {
            bot.set_level_hat(on);
        }
        bot.set_state(4, true); // thinking: the head tilts
        for _ in 0..240 {
            bot.step(1.0 / 60.0);
        }
        let hat = hat_path(bot.draw());
        let (bl, br) = (hat[7], hat[6]); // the bottom edge
        assert_eq!((br.1 - bl.1).abs() < 1e-4, expect_level, "level hat {level:?}");
    }
}

#[test]
fn the_style_is_kept_in_range_and_a_shape_resets_it() {
    let mut bot = Bot::new(3, IDLE);
    for key in 0..NSTYLE {
        let (_, lo, hi) = STYLE[key];
        bot.set_style(key, hi + 100.0);
        assert_eq!(bot.style(key), hi);
        bot.set_style(key, lo - 100.0);
        assert_eq!(bot.style(key), lo);
        bot.set_style(key, f32::NAN); // ignored
        assert_eq!(bot.style(key), lo);
    }
    bot.set_shape(3);
    assert!(bot.style == preset(3));
    // every preset keeps its face at full size: nothing needs to shrink to fit
    for shape in 0..SHAPES.len() {
        for level in [true, false] {
            let g = geom(&preset(shape), level);
            assert!((g.eh - 13.4 * g.k).abs() < 1e-4, "shape {shape}: the face had to shrink");
        }
    }
}

#[test]
fn reduced_motion_is_the_default() {
    // a new bot is calm: left alone for a minute it starts no gesture of its own
    let mut calm = Bot::new(9, IDLE);
    let mut lively = Bot::new(9, IDLE);
    lively.set_reduced_motion(false);
    let (mut calm_gestures, mut lively_gestures) = (0, 0);
    for _ in 0..3600 {
        calm.step(1.0 / 60.0);
        lively.step(1.0 / 60.0);
        calm_gestures += calm.gesture_count;
        lively_gestures += lively.gesture_count;
    }
    assert_eq!(calm_gestures, 0);
    assert!(lively_gestures > 0);
    // and a hop asked of it is a small one
    calm.play(G_HOP);
    lively.play(G_HOP);
    let (mut calm_top, mut lively_top) = (0.0f32, 0.0f32);
    for _ in 0..50 {
        calm.step(1.0 / 60.0);
        lively.step(1.0 / 60.0);
        calm_top = calm_top.max(-calm.p[Y]);
        lively_top = lively_top.max(-lively.p[Y]);
    }
    assert!(calm_top > 4.0 && calm_top < 0.5 * lively_top, "calm {calm_top}, lively {lively_top}");
}

#[test]
fn same_seed_same_motion() {
    let run = || {
        let mut bot = Bot::new(42, IDLE);
        for _ in 0..600 {
            bot.step(1.0 / 60.0);
        }
        bot.draw().to_vec()
    };
    assert_eq!(run(), run());
}

#[test]
fn server_clock_sync_is_identical_across_devices_and_framerates() {
    let seed = seed_from_id(b"g8px42djuw");
    let state_since = 1_796_126_400_000.0; // Tue 01 Dec 2026 12:00:00Z
    let t_target = state_since + 12_345.0;

    // Device A (60Hz iPhone): mounted at state_since + 2s, stepped at 60Hz to t_target
    let mut iphone = Bot::new(seed, IDLE);
    iphone.set_reduced_motion(false);
    let mut t = state_since + 2_000.0;
    while t <= t_target {
        iphone.sync(t, WORKING, state_since);
        t += 1000.0 / 60.0;
    }
    iphone.sync(t_target, WORKING, state_since);

    // Device B (120Hz Mac): mounted 9 seconds later, stepped at 120Hz to t_target
    let mut mac = Bot::new(seed, ASLEEP);
    mac.set_reduced_motion(false);
    let mut tm = state_since + 11_000.0;
    while tm <= t_target {
        mac.sync(tm, WORKING, state_since);
        tm += 1000.0 / 120.0;
    }
    mac.sync(t_target, WORKING, state_since);

    // Device C (30Hz Watch): just opened right at t_target
    let mut watch = Bot::new(seed, IDLE);
    watch.set_reduced_motion(false);
    watch.sync(t_target, WORKING, state_since);

    let a = iphone.draw().to_vec();
    let b = mac.draw().to_vec();
    let c = watch.draw().to_vec();
    assert_eq!(a.len(), b.len());
    assert_eq!(a.len(), c.len());
    let max_ab = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
    let max_ac = a.iter().zip(&c).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
    assert!(max_ab < 1e-4, "60Hz iPhone vs 120Hz Mac drifted by {max_ab}");
    assert!(max_ac < 2e-3, "60Hz iPhone vs freshly-opened Watch drifted by {max_ac}");
}

#[test]
fn server_clock_sync_does_not_loop_expired_done_cheer() {
    let mut bot = Bot::new(seed_from_id(b"donebot"), IDLE);
    bot.set_reduced_motion(false);
    bot.set_compact(true);
    let done_at = 1_796_126_400_000.0;
    let mut t = done_at + 60_000.0;
    for _ in 0..120 {
        bot.sync(t, DONE, done_at);
        assert_eq!(bot.state(), IDLE, "expired done must stay idle");
        assert_eq!(bot.gesture_count, 0, "expired done must not replay cheer");
        assert!(bot.p[Y].abs() < 4.0, "expired done jumped: y={}", bot.p[Y]);
        t += 1000.0 / 60.0;
    }
}

#[test]
fn sync_blink_does_not_flicker_while_drowsy_ramps_or_clock_jitters() {
    let (seed, t0) = (seed_from_id(b"flickerbot"), 1_796_137_200_000.0);
    let (mut prev, mut transitions) = (sync_blink(seed, t0, 1.0, 0.0).0, 0u32);
    for i in 1..600 {
        let cur = sync_blink(seed, t0 + (i as f64) * (1000.0 / 60.0), 1.0, (i as f32 / 600.0).min(1.0)).0;
        if (cur < -0.5) != (prev < -0.5) {
            transitions += 1;
        }
        prev = cur;
    }
    assert!(transitions <= 8, "drowsy ramp caused blink flicker: {transitions}");
    let mut bot = Bot::new(seed, IDLE);
    bot.sync(t0, IDLE, t0 - 5000.0);
    let before = bot.sync_ms;
    bot.sync(t0 - 25.0, IDLE, t0 - 5000.0);
    assert_eq!(bot.sync_ms, before, "small backwards clock jitter must hold");
}
