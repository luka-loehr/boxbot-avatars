//! How long one frame costs: `cargo run --release --example bench`.
use std::time::Instant;

fn main() {
    let mut bot = boxbot::Bot::new(7, boxbot::IDLE);
    bot.set_reduced_motion(false); // measure the full performance, the heavier case
    let frames = 200_000u32;
    let mut floats = 0usize;
    let start = Instant::now();
    for i in 0..frames {
        if i % 240 == 0 {
            bot.set_state(((i / 240) % 11) as u8, false);
        }
        bot.step(1.0 / 60.0);
        floats += bot.draw().len();
    }
    let per = start.elapsed().as_secs_f64() / frames as f64;
    println!("{:.2} µs per frame (step + display list), {} floats per list", per * 1e6, floats / frames as usize);
}
