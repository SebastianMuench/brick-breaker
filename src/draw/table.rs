use super::pickups;
use crate::{
    assets::GameTextures,
    power_ups::{
        PowerUp,
        table::{SHATTER, Table},
    },
};
use macroquad::prelude::*;

pub fn draw(table: &Table, textures: &GameTextures) {
    let r = table.bounds();
    let texture = textures.power_up(PowerUp::Fliesentisch);
    // The top and apron span the collision box. The feet extend below it.
    let size = vec2(r.w, r.h * 1.23);
    if let Some(elapsed) = table.broken {
        shards(texture, r.point(), size, elapsed / SHATTER);
        return;
    }
    let shake = (table.shake * 100.).sin() * table.shake * 17.;
    let origin = r.point() + vec2(shake, -2.);
    draw_texture_ex(
        texture,
        origin.x,
        origin.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        },
    );
    let crack_color = color_u8!(56, 20, 21, 255);
    for (i, offset) in [111., 50., 169., 88.].iter().take(table.cracks).enumerate() {
        let x = origin.x + offset;
        let y = origin.y + 5. + (i % 2) as f32 * 7.;
        for (j, dx) in [0., 2., 4., 2., 0., -2., 0., 2., 4.].iter().enumerate() {
            draw_rectangle(x + dx, y + j as f32 * 2.5, 3., 2.5, crack_color);
        }
    }

    // Stagger the bases across the three tile rows, clear of the ashtray.
    let offsets = [(6., 32.), (1., 18.), (-3., 29.), (-4., 15.), (-7., 26.)];
    for (i, &slot) in table.slots.iter().enumerate() {
        let Some(item) = slot else { continue };
        let (dx, dy) = offsets[i];
        let base = vec2(table.slot_x(i) + shake + dx, origin.y + dy);
        let art = textures.power_up(item);
        let aspect = art.width() / art.height();
        let height = 35_f32.min(34. / aspect);
        let shadow = (height * aspect * 0.39).clamp(6., 15.);
        let shade = color_u8!(39, 9, 15, 155);
        draw_ellipse(base.x + 2., base.y, shadow, 3., 0., shade);
        pickups::draw(
            textures,
            item,
            base - vec2(0., height * 0.47),
            height,
            table.age,
            pickups::Display::Gallery { lit: true },
        );
    }
}

fn shards(texture: &Texture2D, origin: Vec2, size: Vec2, t: f32) {
    let grid = vec2(10., 4.);
    let piece = size / grid;
    for i in 0..40 {
        let cell = vec2((i % 10) as f32, (i / 10) as f32);
        let drift = (cell.x - 4.5) * 13. + (i * 19 % 23) as f32 - 11.;
        let lift = (i * 13 % 17) as f32 * 6.;
        let pos = origin + cell * piece + vec2(drift, 140. * t - lift) * t;
        let src = texture.size() / grid;
        draw_texture_ex(
            texture,
            pos.x,
            pos.y,
            Color { a: 1. - t, ..WHITE },
            DrawTextureParams {
                source: Some(Rect::new(cell.x * src.x, cell.y * src.y, src.x, src.y)),
                dest_size: Some(piece),
                rotation: drift * t * 0.1,
                ..Default::default()
            },
        );
    }
}
