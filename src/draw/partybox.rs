use macroquad::{color::hsl_to_rgb, prelude::*};

use crate::power_ups::partybox::{PartyBox, SPEAKERS, WAVE_WIDTH};

pub(super) fn draw_speaker(texture: &Texture2D, center: Vec2, height: f32, time: f32) {
    let size = vec2(height * 0.5, height);
    let pos = center - size * 0.5;
    draw_texture_ex(
        texture,
        pos.x,
        pos.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        },
    );

    // Track the two unlit rims in the sprite, leaving the grille and badge intact.
    for (offset, phase) in [(-0.203, 0.), (0.211, 0.5)] {
        let y = center.y + offset * height;
        let radius = height * 0.157;
        let hue = time * 0.45 + phase;
        draw_circle_lines(
            center.x,
            y,
            radius * 0.75,
            radius * 0.5,
            Color {
                a: 0.25,
                ..hsl_to_rgb(hue.fract(), 1., 0.56)
            },
        );
        for i in 0..16 {
            let color = hsl_to_rgb((hue + i as f32 / 16.).fract(), 1., 0.60);
            draw_arc(
                center.x,
                y,
                16,
                radius * 0.91,
                i as f32 * 22.5,
                radius * 0.18,
                22.5,
                color,
            );
        }
    }
}

pub(super) fn draw_partybox(texture: &Texture2D, effect: &PartyBox) {
    for (center, radius) in effect.waves() {
        let hue = (effect.elapsed * 0.25 + radius / 650.).fract();
        let color = hsl_to_rgb(hue, 1., 0.62);
        for (width, alpha) in [(9., 0.16), (WAVE_WIDTH, 0.92)] {
            draw_poly_lines(
                center.x,
                center.y,
                128,
                (radius - width / 2.).max(0.),
                0.,
                width,
                Color { a: alpha, ..color },
            );
        }
    }
    for center in SPEAKERS {
        draw_speaker(texture, center, 96., effect.elapsed);
    }
}
