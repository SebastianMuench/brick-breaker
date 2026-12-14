use crate::{WORLD_H, WORLD_W, power_ups::pool::Pool};
use macroquad::prelude::*;

pub(super) fn draw_pool(pool: &Pool) {
    let y = pool.surface();
    let depth = WORLD_H - y;
    if depth <= 0. {
        return;
    }
    let foam = Color::from_rgba(174, 255, 251, 255);
    let aqua = Color::from_rgba(0, 218, 228, 255);
    for band in 0..8 {
        let top = y + depth * band as f32 / 8.;
        let color = Color::from_rgba(0, 136 - band * 14, 167 - band * 12, 210);
        draw_rectangle(0., top, WORLD_W, depth / 8., color);
    }
    draw_rectangle(0., y, WORLD_W, 5., aqua);
    draw_rectangle(0., y, WORLD_W, 2., foam);

    // Keep the collision line flat and move the reflections underneath.
    for i in 0..36 {
        let phase = i as f32 * 2.4 + pool.elapsed * 3.;
        let x = 6. + (i * 137) as f32 % (WORLD_W - 26.) + (phase.sin() * 6.).round();
        let top = y + 3. + (i * i * 7 % 31) as f32;
        let width = 8. + (phase.cos() * 6.).round();
        draw_rectangle(x, top, width, 2., if i % 3 == 0 { foam } else { aqua });
    }
    for &(x, age) in &pool.splashes {
        for speed in [-85., -50., -15., 30., 70.] {
            let height = (240. - f32::abs(speed)) * age - 680. * age * age;
            if height > 0. && (0.0..=WORLD_W - 3.).contains(&(x + speed * age)) {
                draw_rectangle(x + speed * age, y - height, 3., 4., foam);
            }
        }
    }
}
