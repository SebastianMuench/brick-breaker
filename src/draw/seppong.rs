use super::arcade::*;
use crate::{game::Game, input::PlayerInput, minigames::seppong::*, power_ups::PowerUp};
use macroquad::prelude::*;

pub fn input() -> PlayerInput {
    PlayerInput {
        left: is_key_down(KeyCode::Left),
        right: is_key_down(KeyCode::Right),
        target_x: is_mouse_button_down(MouseButton::Left)
            .then(|| super::paddle_target(mouse_position().0)),
        release_ball: false,
    }
}

fn sprite(tex: &Texture2D, r: Rect, color: Color, rotation: f32) {
    draw_texture_ex(
        tex,
        r.x,
        r.y,
        color,
        DrawTextureParams {
            dest_size: Some(r.size()),
            rotation,
            ..Default::default()
        },
    );
}

pub(super) fn cabinet(tex: &Texture2D, center: Vec2, height: f32, time: f32, tint: Color) {
    let u = height / 32.;
    let pos = center - vec2(12., 16.) * u;
    sprite(tex, Rect::new(pos.x, pos.y, 24. * u, height), tint, 0.);
    let x = (time * 3.).sin();
    let y = (time * 5.).sin().abs();
    draw_rectangle(pos.x + (9. + 3. * x) * u, pos.y + 17. * u, 6. * u, u, tint);
    draw_rectangle(
        pos.x + (11. + 5. * x) * u,
        pos.y + (15. - 3. * y) * u,
        2. * u,
        2. * u,
        tint,
    );
}

pub fn draw(game: &Game, c: Challenge) {
    let lang = game.settings.language;
    let art = &game.textures;
    let machine = art.power_up(PowerUp::Seppong);
    if c.phase == Phase::Reward {
        game.draw_playing();
        super::set_game_camera();
        draw_rectangle(90., 280., 320., 46., INK);
        label(
            &format!("{}  +{}", lang.pick("Gratistreffer", "Free hits"), c.earned),
            250.,
            303.,
            29,
            ARCADE_GOLD,
        );
        return;
    }
    super::set_game_camera();
    if matches!(c.phase, Phase::Zoom | Phase::Finale) {
        let t = c.elapsed / ZOOM_TIME;
        if c.phase == Phase::Finale && c.elapsed >= SCRATCH_TIME {
            finale(game, c.elapsed - SCRATCH_TIME);
            return;
        }
        let h = 105. + 1495. * t.powi(4);
        // Keep the cabinet monitor centered. Its opening spans pixels
        // 5..19 horizontally and 8..18 vertically in the 24x32 sprite.
        let unit = h / 32.;
        sprite(
            machine,
            Rect::new(250. - 12. * unit, 250. - 13. * unit, 24. * unit, h),
            WHITE,
            0.,
        );
        let (w, h) = macroquad::miniquad::window::screen_size();
        set_camera(&Camera2D {
            viewport: Some(super::gameplay::game_viewport(w as i32, h as i32)),
            zoom: vec2(
                2. / 500. * (14. * unit / 500.).min(1.),
                2. / 500. * (10. * unit / 500.).min(1.),
            ),
            target: vec2(250., 250.),
            ..Default::default()
        });
    }
    let accent = match c.depth {
        2 => ARCADE_GOLD,
        3 => CORAL,
        _ => SKYBLUE,
    };
    draw_rectangle(0., 0., 500., 500., INK);
    for i in 0..c.depth {
        draw_rectangle_lines(
            1. + i as f32 * 3.,
            1. + i as f32 * 3.,
            498. - i as f32 * 6.,
            498. - i as f32 * 6.,
            4.,
            if i % 2 == 0 { accent } else { PURPLE },
        );
    }
    draw_rectangle(
        EDGE,
        TOP,
        500. - 2. * EDGE,
        500. - EDGE - TOP,
        color_u8!(12, 14, 32, 255),
    );
    for i in 0..55 {
        let p = vec2(
            20. + ((i * 179) % 460) as f32,
            72. + ((i * 97) % 410) as f32,
        );
        draw_rectangle(p.x, p.y, 2., 2., PANEL);
    }
    pixel_title_at("SEPPONG", 139., 25., 4.7);
    pixel_title_at(&c.depth.to_string(), 252., 16., 3.);
    label(
        &format!("{}  +{}", lang.pick("Treffer", "Hits"), c.earned),
        332.,
        37.,
        25,
        accent,
    );
    label(
        &format!("{:.0}s", (LIMIT - c.elapsed).max(0.).ceil()),
        445.,
        37.,
        25,
        WHITE,
    );

    for (i, &live) in c.bricks.iter().enumerate() {
        if live {
            let r = brick(i);
            sprite(
                &art.block,
                Rect::new(r.x, r.y, r.width, r.height),
                if i < 5 { accent } else { WHITE },
                0.,
            );
        }
    }
    if c.phase == Phase::Play {
        let hint = if c.cabinet.is_some() {
            lang.pick("Fang den Automaten!", "Catch the cabinet!")
        } else if crate::touch_layout() {
            lang.pick("Ziehen zum Steuern", "Drag to move")
        } else {
            lang.pick("Pfeiltasten oder ziehen", "Arrow keys or drag")
        };
        label(
            hint,
            250.,
            275.,
            24,
            if c.cabinet.is_some() { accent } else { MUTED },
        );
        if let Some(drop) = c.cabinet {
            cabinet(machine, drop.center(), drop.h, c.elapsed, WHITE);
        }
    }
    let aspect = super::board_aspect();
    let mut paddle = c.paddle;
    paddle.h *= aspect.min(1.08);
    sprite(&art.paddle, paddle, WHITE, 0.);
    let b = c.ball;
    sprite(
        &art.ball,
        cap_rect(vec2(b.x, b.y), b.radius, aspect),
        WHITE,
        0.,
    );
}

fn finale(game: &Game, age: f32) {
    let lang = game.settings.language;
    let art = &game.textures;
    draw_rectangle(0., 0., 500., 500., INK);
    let aspect = super::board_aspect();
    // Rotate in square pixels even when the phone stretches the playfield.
    let (w, h) = macroquad::miniquad::window::screen_size();
    set_camera(&Camera2D {
        viewport: Some(super::gameplay::game_viewport(w as i32, h as i32)),
        zoom: vec2(2. / (500. * aspect), 2. / 500.),
        ..Default::default()
    });
    for i in 0..44 {
        let angle = i as f32 * 2.4;
        let v = Vec2::from_angle(angle) * (150. + (i % 7) as f32 * 52.);
        let p = v * age + vec2(0., 240. * age * age);
        sprite(&art.ball, cap_rect(p, 15., 1.), WHITE, angle + age * 9.);
    }
    super::set_game_camera();
    draw_rectangle(10., 204., 480., 92., INK);
    pixel_title_at(lang.pick("JETZT REICHT'S!", "ENOUGH!"), 250., 230., 5.3);
}

fn cap_rect(center: Vec2, radius: f32, aspect: f32) -> Rect {
    let scale = aspect.sqrt();
    let half = vec2(radius / scale, radius * scale);
    Rect::new(
        center.x - half.x,
        center.y - half.y,
        2. * half.x,
        2. * half.y,
    )
}
