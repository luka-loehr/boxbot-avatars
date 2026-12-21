//! The C interface: the same engine from Swift, Kotlin and JavaScript.

use super::*;

/// FNV-1a over the bytes of a bot id: the seed that decides how a bot looks and fidgets.
pub fn seed_from_id(id: &[u8]) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for &b in id {
        h ^= b as u32;
        h = h.wrapping_mul(16_777_619);
    }
    h
}

#[no_mangle]
pub extern "C" fn boxbot_new(seed: u32, state: u32) -> *mut Bot {
    Box::into_raw(Box::new(Bot::new(seed, state.min(255) as u8)))
}

#[no_mangle]
pub unsafe extern "C" fn boxbot_free(bot: *mut Bot) {
    if !bot.is_null() {
        drop(Box::from_raw(bot));
    }
}

macro_rules! with {
    ($bot:ident, $body:expr) => {
        if let Some($bot) = $bot.as_mut() {
            $body
        }
    };
}

#[no_mangle]
pub unsafe extern "C" fn boxbot_set_color(bot: *mut Bot, rgb: u32) {
    with!(bot, bot.set_color(rgb))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_shape(bot: *mut Bot, shape: u32) {
    with!(bot, bot.set_shape(shape.min(255) as u8))
}
/// Give the bot the colour and shape that belong to its seed.
#[no_mangle]
pub unsafe extern "C" fn boxbot_use_identity(bot: *mut Bot, seed: u32) {
    with!(bot, {
        bot.set_color(COLORS[seed as usize % COLORS.len()].1);
        bot.set_shape(((seed >> 9) as usize % SHAPES.len()) as u8);
    })
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_compact(bot: *mut Bot, on: u32) {
    with!(bot, bot.set_compact(on != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_reduced_motion(bot: *mut Bot, on: u32) {
    with!(bot, bot.set_reduced_motion(on != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_blush(bot: *mut Bot, on: u32) {
    with!(bot, bot.set_blush(on != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_tongue(bot: *mut Bot, on: u32) {
    with!(bot, bot.set_tongue(on != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_level_hat(bot: *mut Bot, on: u32) {
    with!(bot, bot.set_level_hat(on != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_style(bot: *mut Bot, key: u32, value: f32) {
    with!(bot, bot.set_style(key as usize, value))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_style(bot: *mut Bot, key: u32) -> f32 {
    bot.as_ref().map_or(0.0, |b| b.style(key as usize))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_state(bot: *mut Bot, state: u32, immediate: u32) {
    with!(bot, bot.set_state(state.min(255) as u8, immediate != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_state(bot: *mut Bot) -> u32 {
    bot.as_ref().map_or(IDLE as u32, |b| b.state() as u32)
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_target(bot: *mut Bot) -> u32 {
    bot.as_ref().map_or(IDLE as u32, |b| b.target() as u32)
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_play(bot: *mut Bot, gesture: u32) {
    with!(bot, bot.play(gesture.min(255) as u8))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_pointer(bot: *mut Bot, dx: f32, dy: f32, active: u32) {
    with!(bot, bot.set_pointer(dx, dy, active != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_look(bot: *mut Bot, dx: f32, dy: f32, active: u32) {
    with!(bot, bot.set_look(dx, dy, active != 0))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_set_mouth(bot: *mut Bot, level: f32) {
    with!(bot, bot.set_mouth(level))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_pet(bot: *mut Bot, distance: f32) {
    with!(bot, bot.pet(distance))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_poke(bot: *mut Bot, x: f32, y: f32) {
    with!(bot, bot.poke(x, y))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_step(bot: *mut Bot, dt: f32) {
    with!(bot, bot.step(dt))
}
#[no_mangle]
pub unsafe extern "C" fn boxbot_sync(bot: *mut Bot, server_ms: f64, state: u32, state_since_ms: f64) {
    with!(bot, bot.sync(server_ms, state.min(255) as u8, state_since_ms))
}
/// Build the display list and return it. Valid until the next call on this bot.
#[no_mangle]
pub unsafe extern "C" fn boxbot_draw(bot: *mut Bot) -> *const f32 {
    match bot.as_mut() {
        Some(bot) => bot.draw().as_ptr(),
        None => std::ptr::null(),
    }
}
/// Number of floats in the display list built by the last `boxbot_draw`.
#[no_mangle]
pub unsafe extern "C" fn boxbot_draw_len(bot: *mut Bot) -> u32 {
    bot.as_ref().map_or(0, |b| b.list.len() as u32)
}

// catalogue: names live here, so every platform reads the same lists
#[no_mangle]
pub extern "C" fn boxbot_state_count() -> u32 {
    NS as u32
}
#[no_mangle]
pub extern "C" fn boxbot_state_name(i: u32) -> *const u8 {
    STATES.get(i as usize).map_or(std::ptr::null(), |s| s.name.as_ptr())
}
/// Gestures an app may play. The engine's own reactions come after these and are not listed.
#[no_mangle]
pub extern "C" fn boxbot_gesture_count() -> u32 {
    G_PERK as u32
}
#[no_mangle]
pub extern "C" fn boxbot_gesture_name(i: u32) -> *const u8 {
    GESTURES.get(i as usize).map_or(std::ptr::null(), |g| g.0.as_ptr())
}
#[no_mangle]
pub extern "C" fn boxbot_shape_count() -> u32 {
    SHAPES.len() as u32
}
#[no_mangle]
pub extern "C" fn boxbot_shape_name(i: u32) -> *const u8 {
    SHAPES.get(i as usize).map_or(std::ptr::null(), |s| s.0.as_ptr())
}
#[no_mangle]
pub extern "C" fn boxbot_style_count() -> u32 {
    NSTYLE as u32
}
#[no_mangle]
pub extern "C" fn boxbot_style_name(i: u32) -> *const u8 {
    STYLE.get(i as usize).map_or(std::ptr::null(), |s| s.0.as_ptr())
}
#[no_mangle]
pub extern "C" fn boxbot_style_min(i: u32) -> f32 {
    STYLE.get(i as usize).map_or(0.0, |s| s.1)
}
#[no_mangle]
pub extern "C" fn boxbot_style_max(i: u32) -> f32 {
    STYLE.get(i as usize).map_or(0.0, |s| s.2)
}
#[no_mangle]
pub extern "C" fn boxbot_color_count() -> u32 {
    COLORS.len() as u32
}
#[no_mangle]
pub extern "C" fn boxbot_color_name(i: u32) -> *const u8 {
    COLORS.get(i as usize).map_or(std::ptr::null(), |c| c.0.as_ptr())
}
#[no_mangle]
pub extern "C" fn boxbot_color_rgb(i: u32) -> u32 {
    COLORS.get(i as usize).map_or(COLORS[0].1, |c| c.1)
}
