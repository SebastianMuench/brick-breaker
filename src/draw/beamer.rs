use macroquad::prelude::*;

use crate::{WORLD_H, WORLD_W, game::Game};

pub(super) fn draw_beamer(game: &Game) {
    let remaining = game.world.active.beamer_remaining;
    let opacity = if remaining < 2. {
        0.65 + 0.35 * (remaining * 38.).sin()
    } else {
        1.
    };
    let lens = vec2(WORLD_W / 2., WORLD_H - 32.);
    for ball in &game.world.entities.balls {
        let Some(x) = ball.projection_x() else {
            continue;
        };
        let center = vec2(x, ball.y);
        let edge = (center - lens).normalize_or_zero().perp() * ball.radius;
        for spread in [1.6, 0.6] {
            draw_triangle(
                lens,
                center - edge * spread,
                center + edge * spread,
                Color::new(0.65, 0.32, 1., 0.15 * opacity),
            );
        }
        draw_circle(
            x,
            ball.y,
            ball.radius + 3.,
            Color::new(0.62, 0.24, 1., 0.2 * opacity),
        );
        draw_circle(
            x,
            ball.y,
            ball.radius,
            Color::new(0.46, 0.17, 0.94, 0.82 * opacity),
        );
        for offset in [-0.75, -0.25, 0.25, 0.75] {
            let dy = ball.radius * offset;
            let half = (ball.radius.powi(2) - dy.powi(2)).sqrt();
            draw_rectangle(
                x - half,
                ball.y + dy - 0.6,
                half * 2.,
                1.2,
                Color::new(0.92, 0.8, 1., 0.95 * opacity),
            );
        }
    }
    draw_texture_ex(
        game.textures.power_up(crate::power_ups::PowerUp::Beamer),
        lens.x - 23.,
        lens.y - 12.,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(32., 20.)),
            ..Default::default()
        },
    );
    draw_circle(lens.x, lens.y, 3., Color::new(0.8, 0.55, 1., 0.7 * opacity));
}
