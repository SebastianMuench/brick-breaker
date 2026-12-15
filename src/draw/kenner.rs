use crate::{WORLD_H, WORLD_W, game::Game};
use macroquad::prelude::*;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn draw_kenner(game: &Game, time: f32) {
    let lang = game.settings.language;
    if time >= 5. {
        return;
    }
    // World-space width and top of the cup at each beat.
    let poses = [
        vec2(125., WORLD_H),
        vec2(132., 318.),
        vec2(270., 124.),
        vec2(427., 44.),
        vec2(720., -57.),
    ];
    let beat = (time as usize).min(3);
    let age = time - beat as f32;
    let retreat = smooth((time - 4.5) * 2.);
    let impact = (age * 21.).sin() * (-age * 4.).exp();
    let pose = poses[beat]
        .lerp(
            poses[beat + 1],
            smooth(age / if beat == 0 { 0.52 } else { 0.19 }),
        )
        .lerp(vec2(135., WORLD_H + 30.), retreat);
    let width = pose.x * (1. + 0.1 * impact);
    let scale = width / 96.;
    let center = WORLD_W / 2. + 9. * (time * 9.).sin() + 38. * (retreat * 6.).sin();
    let top = pose.y + 23. * impact + 6. * (time * 16.).sin();
    let origin = vec2(center - width / 2., top);
    draw_texture_ex(
        &game.textures.kenner_puppet,
        origin.x,
        origin.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(width, width * 1.5)),
            ..Default::default()
        },
    );

    // Eye sockets in the original 96 x 144 sprite.
    for (i, socket) in [vec2(31.5, 38.5), vec2(64.5, 35.5)].into_iter().enumerate() {
        let eye = origin + socket * scale;
        let ball = &game.world.entities.balls[i % game.world.entities.balls.len()];
        let gaze = (vec2(ball.x, ball.y) - eye).normalize_or_zero();
        let lag = (age - 0.09 - i as f32 * 0.06).max(0.);
        let wobble = (lag * (28. + i as f32 * 6.)).sin() * (-lag * 3.).exp();
        let offset = (gaze * 5. + vec2(4. - 8. * i as f32, 7.) * wobble).clamp_length_max(6.5);
        let pupil = eye + offset * scale;
        draw_circle(
            pupil.x,
            pupil.y,
            6.8 * scale,
            Color::from_rgba(27, 14, 32, 255),
        );
        draw_circle(
            pupil.x - 2. * scale,
            pupil.y - 2.5 * scale,
            2. * scale,
            WHITE,
        );
    }
    if time < 4.5 {
        let (caption, size, baseline) = match beat {
            0 => (
                lang.pick("Wer sieht noch was?", "Who can still see?"),
                30.,
                top - 14.,
            ),
            1 => ("KENNER!", 60., 100.),
            2 => ("KENNER!", 87., 100.),
            _ => ("KEEEEENNER!!!", 110., 453.),
        };
        shout(
            caption,
            size * (1. + impact * 0.17),
            baseline + impact * 12.,
        );
    }
}

fn shout(text: &str, size: f32, y: f32) {
    let scale = size / 100.;
    let width = measure_text(text, None, 100, scale).width;
    let aspect = (450. / width).min(1.);
    let x = (WORLD_W - width * aspect) / 2.;
    let stroke = size * 0.055;
    let ink = Color::from_rgba(32, 12, 35, 255);
    let stamp = |dx: f32, dy: f32, color| {
        draw_text_ex(
            text,
            x + dx * stroke,
            y + dy * stroke,
            TextParams {
                font_size: 100,
                font_scale: scale,
                font_scale_aspect: aspect,
                color,
                ..Default::default()
            },
        );
    };
    for dx in [-1., 0., 1.] {
        for dy in [-1., 0., 1., 1.7] {
            stamp(dx, dy, ink);
        }
    }
    stamp(0., 0., YELLOW);
    stamp(0.25, 0., YELLOW);
}
