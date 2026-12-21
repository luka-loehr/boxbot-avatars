//! What the tests look at: the display list walked, the outlines read back, and every state and
//! gesture driven through its motion.

use super::*;

/// How many floats follow each command.
pub(crate) fn args(op: f32) -> usize {
    match op as u32 {
        1 | 6 | 9 | 10 | 11 => 0,
        2 | 3 => 2,
        4 | 7 => 4,
        5 => 6,
        8 => 5,
        other => panic!("unknown op {other}"),
    }
}

/// Walks the display list and returns the number of commands. Panics on a malformed list.
pub(crate) fn walk(list: &[f32]) -> usize {
    let (mut i, mut n, mut depth) = (0, 0, 0i32);
    while i < list.len() {
        let op = list[i];
        i += 1 + args(op);
        if op == OP_SAVE {
            depth += 1;
        }
        if op == OP_RESTORE {
            depth -= 1;
        }
        assert!(depth >= 0);
        n += 1;
    }
    assert_eq!(i, list.len());
    assert_eq!(depth, 0);
    n
}

/// Points along everything the display list paints, in frame coordinates, with the number of the
/// path each belongs to (0 is the clip below the hat, 1 the body, the last one the hat). Curves are
/// sampled: a control point is not a place anything is drawn. Paths only used as a clip are left out.
pub(crate) fn drawn_by_path(list: &[f32]) -> Vec<(f32, f32, usize)> {
    let (mut pts, mut i, mut path) = (Vec::new(), 0, 0usize);
    let mut at = (0.0f32, 0.0f32);
    let mut painted = std::collections::HashSet::new(); // a path only used as a clip is never seen
    while i < list.len() {
        let a = &list[i + 1..];
        match list[i] as u32 {
            1 => path += 1,
            2 | 3 => {
                at = (a[0], a[1]);
                pts.push((at.0, at.1, path - 1));
            }
            4 => {
                for t in [0.25f32, 0.5, 0.75, 1.0] {
                    let u = 1.0 - t;
                    pts.push((u * u * at.0 + 2.0 * u * t * a[0] + t * t * a[2], u * u * at.1 + 2.0 * u * t * a[1] + t * t * a[3], path - 1));
                }
                at = (a[2], a[3]);
            }
            5 => {
                for t in [0.25f32, 0.5, 0.75, 1.0] {
                    let u = 1.0 - t;
                    let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    pts.push((b0 * at.0 + b1 * a[0] + b2 * a[2] + b3 * a[4], b0 * at.1 + b1 * a[1] + b2 * a[3] + b3 * a[5], path - 1));
                }
                at = (a[4], a[5]);
            }
            7 | 8 => {
                painted.insert(path - 1);
            }
            _ => {}
        }
        i += 1 + args(list[i]);
    }
    pts.retain(|p| painted.contains(&p.2));
    pts
}

/// The hat is the last path of the list: the end point of each of its segments, in drawing order.
pub(crate) fn hat_path(list: &[f32]) -> Vec<(f32, f32)> {
    let (mut start, mut i) = (0, 0);
    while i < list.len() {
        if list[i] == OP_BEGIN {
            start = i;
        }
        i += 1 + args(list[i]);
    }
    let (mut pts, mut i) = (Vec::new(), start);
    while i < list.len() {
        let n = args(list[i]);
        if matches!(list[i] as u32, 2..=5) {
            pts.push((list[i + n - 1], list[i + n]));
        }
        i += 1 + n;
    }
    pts
}

/// The silhouette in frame coordinates: the body's outline and the hat's corners.
pub(crate) fn silhouette(bot: &Bot) -> Vec<(f32, f32)> {
    bot.extent(bot.body_xf()).collect()
}

/// Where a closed outline crosses the horizontal line at `y`.
pub(crate) fn crossings(outline: &[(f32, f32)], y: f32) -> Vec<f32> {
    let mut out = Vec::new();
    for i in 0..outline.len() {
        let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
        if (p.1 - y) * (q.1 - y) < 0.0 || p.1 == y {
            out.push(if p.1 == q.1 { p.0 } else { p.0 + (q.0 - p.0) * (y - p.1) / (q.1 - p.1) });
        }
    }
    out
}

/// The body's outline, densely: its points and three more between each pair.
pub(crate) fn outline(bot: &Bot) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for i in 0..RING {
        let j = (i + 1) % RING;
        for s in [0.0f32, 0.25, 0.5, 0.75] {
            out.push((lerp(bot.px[i], bot.px[j], s), lerp(bot.py[i], bot.py[j], s)));
        }
    }
    out
}

/// Styles at the edges of their ranges, on top of the cube. LO and HI are clamped to each value's
/// smallest and largest.
pub(crate) const LO: f32 = -1e9;
pub(crate) const HI: f32 = 1e9;
pub(crate) const EXTREMES: [&[(usize, f32)]; 8] = [
    &[
        (S_WIDTH, LO),
        (S_HEIGHT, LO),
        (S_CORNER, LO),
        (S_HAT, LO),
        (S_HAT_ROUND, LO),
        (S_HAT_FOOT, LO),
        (S_OVERHANG, LO),
        (S_SHADOW, LO),
        (S_EYES, LO),
        (S_EYE_GAP, LO),
        (S_MOUTH, LO),
        (S_LINE, LO),
    ],
    &[
        (S_WIDTH, HI),
        (S_HEIGHT, HI),
        (S_CORNER, HI),
        (S_HAT, HI),
        (S_HAT_ROUND, HI),
        (S_HAT_FOOT, HI),
        (S_OVERHANG, HI),
        (S_SHADOW, HI),
        (S_EYES, HI),
        (S_EYE_GAP, HI),
        (S_MOUTH, HI),
        (S_LINE, HI),
    ],
    &[(S_WIDTH, LO), (S_HEIGHT, HI), (S_EYES, HI), (S_MOUTH, HI), (S_LINE, HI), (S_EYE_GAP, HI)],
    &[(S_WIDTH, HI), (S_HEIGHT, LO), (S_HAT, HI), (S_EYES, HI), (S_MOUTH, HI), (S_LINE, HI)], // the tightest face
    &[(S_HAT_ROUND, HI), (S_HAT_FOOT, HI), (S_OVERHANG, HI), (S_CORNER, HI)],
    &[(S_HAT_ROUND, LO), (S_HAT_FOOT, LO), (S_OVERHANG, LO), (S_CORNER, LO), (S_SHADOW, LO)],
    &[(S_WIDTH, LO), (S_HEIGHT, LO), (S_HAT, LO), (S_HAT_FOOT, 0.5), (S_EYES, HI), (S_EYE_GAP, HI)],
    &[
        (S_WIDTH, 125.0),
        (S_HEIGHT, 92.0),
        (S_CORNER, 0.7),
        (S_HAT, 0.3),
        (S_HAT_ROUND, 0.4),
        (S_HAT_FOOT, 0.4),
        (S_OVERHANG, 5.0),
        (S_SHADOW, 0.0),
        (S_EYES, 1.2),
        (S_EYE_GAP, 0.8),
        (S_MOUTH, 1.3),
        (S_LINE, 0.8),
    ],
];

/// Runs a bot through everything it can do, with both hats, in every shape and both framings,
/// calm and lively, and calls `check` each frame.
pub(crate) fn torture(mut check: impl FnMut(&mut Bot, &str)) {
    for level in [true, false] {
        for look in 0..(SHAPES.len() + EXTREMES.len()) as u8 {
            let shape = look.min(SHAPES.len() as u8 - 1);
            for compact in [false, true] {
                for (features, reduced) in [(false, false), (true, false), (false, true), (true, true)] {
                    let mut bot = Bot::new(11 + shape as u32, IDLE);
                    bot.set_level_hat(level);
                    bot.set_shape(shape);
                    if let Some(extreme) = EXTREMES.get((look as usize).wrapping_sub(SHAPES.len())) {
                        for &(key, value) in *extreme {
                            bot.set_style(key, value);
                        }
                    }
                    bot.set_compact(compact);
                    bot.set_blush(features);
                    bot.set_tongue(features);
                    bot.set_reduced_motion(reduced);
                    let what = format!("level hat {level} look {look} compact {compact} features {features} reduced {reduced}");
                    for frame in 0..5200u32 {
                        if frame % 110 == 0 {
                            bot.set_state(((frame / 110) % NS as u32) as u8, frame % 220 == 0);
                        }
                        if frame % 37 == 0 {
                            bot.play(((frame / 37) % NG as u32) as u8);
                        }
                        if frame % 53 == 0 {
                            bot.play(G_CHEER); // jumps on top of everything else
                        }
                        if frame % 400 < 30 {
                            bot.poke(0.3 + 0.4 * ((frame % 7) as f32 / 7.0), 0.55);
                        }
                        if frame % 900 > 700 {
                            bot.pet(0.08);
                        }
                        // the pointer sweeps around, far and near, so the gaze hits its limits
                        let t = frame as f32 * 0.05;
                        bot.set_pointer(t.sin() * 3.0, (t * 0.7).cos() * 3.0, frame % 600 < 450);
                        bot.set_mouth(((frame % 20) as f32 / 20.0).powi(2));
                        bot.step(1.0 / 60.0);
                        check(&mut bot, &what);
                    }
                }
            }
        }
    }
}
