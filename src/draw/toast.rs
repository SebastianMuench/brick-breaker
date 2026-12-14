use macroquad::prelude::*;

use crate::{
    WORLD_W,
    power_ups::toast::{CLINK, Hand, SIZE},
};

pub(super) fn draw_toast(sheet: &Texture2D, elapsed: f32, caption: &str) {
    let frame = sheet.width() / 2.;
    for hand in Hand::pair(elapsed) {
        let left = hand.side > 0.;
        let offset = if left { 0. } else { frame };
        let x = hand.cap.x - SIZE * if left { 0.63 } else { 0.37 };
        let y = hand.cap.y - SIZE * 0.035;
        let params = DrawTextureParams {
            pivot: Some(hand.cap),
            rotation: hand.angle,
            ..Default::default()
        };

        // Extend a strip of cuff past the edge of the playfield.
        let cuff = if left { 0.20 } else { 0.79 };
        let sleeve_x = x + SIZE * cuff - if left { WORLD_W } else { 0. };
        draw_texture_ex(
            sheet,
            sleeve_x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(WORLD_W + 1., SIZE)),
                source: Some(Rect::new(offset + cuff * frame, 0., 2., sheet.height())),
                ..params.clone()
            },
        );
        draw_texture_ex(
            sheet,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(SIZE)),
                source: Some(Rect::new(offset, 0., frame, sheet.height())),
                ..params
            },
        );
    }

    let age = elapsed - CLINK;
    if !(0.0..0.65).contains(&age) {
        return;
    }
    let center = WORLD_W * 0.5;
    let alpha = ((0.65 - age) * 5.).min(1.);
    let gold = Color::new(1., 0.82, 0.22, alpha);
    let dark = Color::new(0.13, 0.055, 0.025, alpha);
    let rise = (age * 6.).min(1.);
    let scale = 0.55 + 0.13 * (rise * std::f32::consts::PI).sin();
    let width = measure_text(caption, None, 72, scale).width;
    let x = center - width / 2.;
    let y = 231. - 10. * rise;
    for (dx, dy) in [(-2., 0.), (2., 0.), (0., -2.), (0., 3.), (0., 0.)] {
        draw_text_ex(
            caption,
            x + dx,
            y + dy,
            TextParams {
                font_size: 72,
                font_scale: scale,
                color: if dx == 0. && dy == 0. { gold } else { dark },
                ..Default::default()
            },
        );
    }
    for i in -3..=3 {
        let direction = vec2((i as f32 * 0.47).sin(), -(i as f32 * 0.47).cos());
        let pos = vec2(center, 261. + 165. * age * age) + direction * (10. + 80. * age);
        draw_rectangle(
            pos.x - 2.,
            pos.y - 2.,
            4.,
            4.,
            if i % 2 == 0 {
                gold
            } else {
                Color::new(1., 1., 1., alpha)
            },
        );
    }
}
