use crate::power_ups::lava_lamp::{LavaLamp, PINCH_TIME, RADIUS, SPEED};
use macroquad::prelude::*;

pub fn draw_lamp(texture: &Texture2D, center: Vec2, height: f32, time: f32, tint: Color) {
    let frame = (time * 12.) as usize % 32;
    let size = vec2(height * 24. / 64., height);
    let pos = center - size * 0.5;
    draw_texture_ex(
        texture,
        pos.x,
        pos.y,
        tint,
        DrawTextureParams {
            source: Some(Rect::new(frame as f32 * 24., 0., 24., 64.)),
            dest_size: Some(size),
            ..Default::default()
        },
    );
}

const EDGE: Color = color_u8!(84, 6, 20, 255);
const SHADOW: Color = color_u8!(188, 12, 28, 255);
const WAX: Color = color_u8!(255, 42, 34, 255);
const HIGHLIGHT: Color = color_u8!(255, 185, 143, 255);
pub(super) const SPLASH: [Color; 3] = [WAX, SHADOW, HIGHLIGHT];

pub fn draw_blobs(lamp: &LavaLamp) {
    for blob in &lamp.blobs {
        let x = blob.pos.x.round();
        let y = blob.pos.y.round();
        let growth = (blob.age / PINCH_TIME).min(1.);
        let pulse = (blob.age * 6.).sin();
        let radius = RADIUS * (0.45 + 0.55 * growth) - pulse;
        for r in [radius + 5., radius + 10., radius + 15.] {
            draw_circle(x, y, r, Color { a: 0.08, ..WAX });
        }
        if growth < 1. {
            let length = blob.age * SPEED;
            for row in 0..(length / 2.).ceil() as usize {
                let h = row as f32 * 2.;
                let waist = (2. * h / length - 1.).powi(2);
                let width = (6. * (1. - growth) + 6. * waist).round();
                if width > 0. {
                    strip(x, y + h, width);
                }
            }
        }
        let ry = (radius + 2. * pulse + 4. * (1. - growth)).round();
        for row in 0..ry as i32 {
            let v = (row as f32 * 2. + 1.) / ry - 1.;
            let width = (radius * (1. - v * v).sqrt() * (1. + 0.14 * v * pulse)).round();
            let cx = x + (v * (blob.age * 5.).cos() * 2.).round();
            let top = y - ry + row as f32 * 2.;
            if row == 0 || row == ry as i32 - 1 {
                draw_rectangle(cx - width, top, width * 2., 2., EDGE);
            } else {
                strip(cx, top, width);
                if (-0.75..-0.1).contains(&v) {
                    draw_rectangle(cx - width + 3., top, 3., 2., HIGHLIGHT);
                }
            }
        }
    }
}

fn strip(x: f32, y: f32, w: f32) {
    draw_rectangle(x - w, y, w * 2., 2., EDGE);
    if w > 2. {
        draw_rectangle(x - w + 2., y, w * 2. - 4., 2., SHADOW);
        draw_rectangle(x - w + 2., y, w * 1.5 - 3., 2., WAX);
    }
}
