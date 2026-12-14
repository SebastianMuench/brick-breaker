use macroquad::{
    camera::{Camera2D, set_camera},
    color::{Color, WHITE},
    math::{Rect as TextureRect, Vec2, vec2},
    miniquad::window::screen_size,
    shapes::draw_rectangle,
    text::{TextParams, draw_text_ex},
    texture::{DrawTextureParams, draw_texture_ex},
    time::get_time,
};

use crate::{
    BLOCKS_H, BLOCKS_W, WORLD_H, WORLD_W,
    entities::{
        BEER_FOUNTAIN_FRAME_COUNT, BEER_FOUNTAIN_FRAME_TIME, BallEffect,
        CHARCOAL_BLOCK_FRAME_COUNT, CHARCOAL_BLOCK_FRAME_TIME, FallingPowerUp, PowerUp,
    },
    game::Game,
};

const FIRE_BALL_EFFECT_SCALE: f32 = 1.4;

pub fn draw_game(game: &Game) {
    let color = get_color(game);

    let progress = format!(
        "LEVEL {} / {}",
        game.entities.level + 1,
        crate::levels::LEVEL_COUNT
    );
    draw_text_ex(
        &progress,
        8.,
        WORLD_H * 0.5 + 18.,
        TextParams {
            font_size: 36,
            font_scale: 1. / 3.,
            color: Color::from_rgba(145, 153, 175, 255),
            ..Default::default()
        },
    );
    if let Some(pool) = &game.timers.pool {
        super::pool::draw_pool(pool);
    }
    draw_player(game, color);

    for (j, row) in game.entities.blocks.iter().enumerate().take(BLOCKS_H) {
        for (i, block) in row.iter().enumerate().take(BLOCKS_W) {
            if block.hits_left > 0 {
                let block_width = WORLD_W / BLOCKS_W as f32;
                let block_height = WORLD_H / (2.0 * BLOCKS_H as f32);
                let grill_active = game.timers.grill_end_time > 0.0;
                let texture = if grill_active {
                    &game.textures.charcoal_block_sheet
                } else {
                    &game.textures.block
                };
                let source = if grill_active {
                    let frame_width = game.textures.charcoal_block_sheet.width()
                        / CHARCOAL_BLOCK_FRAME_COUNT as f32;
                    let frame_height = game.textures.charcoal_block_sheet.height();
                    let frame = ((get_time() / CHARCOAL_BLOCK_FRAME_TIME) as usize + i + j)
                        % CHARCOAL_BLOCK_FRAME_COUNT;

                    Some(TextureRect::new(
                        frame as f32 * frame_width,
                        0.0,
                        frame_width,
                        frame_height,
                    ))
                } else {
                    None
                };

                let x = i as f32 * block_width;
                let y = j as f32 * block_height;
                let tint = match block.hits_left {
                    _ if grill_active || game.timers.rainbow_mode_end_time > 0. => color,
                    2 => Color::from_rgba(80, 195, 255, 255),
                    3 => Color::from_rgba(255, 186, 60, 255),
                    _ => color,
                };
                draw_texture_ex(
                    texture,
                    x,
                    y,
                    tint,
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(block_width, block_height)),
                        source,
                        ..Default::default()
                    },
                );

                // Keep durability readable during rainbow and charcoal effects.
                if block.hits_left > 1 {
                    let count = block.hits_left as f32;
                    let left = x + (block_width - count * 8.) / 2.;
                    let top = y + block_height / 2. - 4.;
                    draw_rectangle(
                        left - 1.,
                        top,
                        count * 8. + 2.,
                        8.,
                        Color::from_rgba(25, 30, 50, 255),
                    );
                    for mark in 0..block.hits_left {
                        draw_rectangle(left + mark as f32 * 8. + 2., top + 2., 4., 4., WHITE);
                    }
                }
            }
        }
    }

    if let Some(effect) = &game.timers.partybox {
        super::partybox::draw_partybox(&game.textures.partybox, effect);
    }

    if let Some((time, caption)) = game
        .timers
        .toast
        .as_ref()
        .and_then(|toast| toast.current_sweep())
    {
        super::toast::draw_toast(&game.textures.toast_sheet, time, caption);
    }

    if game.timers.beamer_remaining > 0. {
        super::beamer::draw_beamer(game);
    }

    for ball in game.entities.balls.iter() {
        if ball.slow_remaining > 0. && !ball.is_held() {
            let alpha = (ball.slow_remaining * 6.).min(1.);
            macroquad::shapes::draw_circle_lines(
                ball.x,
                ball.y,
                ball.radius + 3.,
                1.8,
                Color::new(0.25, 0.95, 1., alpha),
            );
        }
        match ball.ball_effect {
            BallEffect::Normal => {
                draw_texture_ex(
                    &game.textures.ball,
                    ball.x - ball.radius,
                    ball.y - ball.radius,
                    color,
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(ball.radius * 2.0, ball.radius * 2.0)),
                        ..Default::default()
                    },
                );
            }
            BallEffect::Fire { animation, .. } => {
                let fire_ball_effect_texture = &game.textures.fire_ball_effects[animation.frame];
                let effect_size = ball.radius * 2.0 * FIRE_BALL_EFFECT_SCALE;
                let effect_offset = effect_size / 2.0;

                draw_texture_ex(
                    fire_ball_effect_texture,
                    ball.x - effect_offset,
                    ball.y - effect_offset,
                    color,
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(effect_size, effect_size)),
                        ..Default::default()
                    },
                );
            }
        }
    }

    for power_up in game.entities.falling_power_ups.iter() {
        draw_power_up(game, power_up, color);
    }
}

fn draw_player(game: &Game, color: Color) {
    if game.timers.beer_fountain_end_time > 0.0 {
        draw_beer_fountain(game, color);
    } else {
        draw_texture_ex(
            &game.textures.paddle,
            game.entities.player.x,
            game.entities.player.y,
            color,
            DrawTextureParams {
                dest_size: Some(Vec2::new(
                    game.entities.player.width,
                    game.entities.player.height,
                )),
                ..Default::default()
            },
        );
    }
}

fn draw_power_up(game: &Game, power_up: &FallingPowerUp, color: Color) {
    let texture = game.textures.power_up(power_up.power_up);
    if matches!(power_up.power_up, PowerUp::PartyBox) {
        let center = vec2(
            power_up.x + power_up.width / 2.,
            power_up.y + power_up.height / 2.,
        );
        super::partybox::draw_speaker(texture, center, power_up.height, get_time() as f32);
        return;
    }

    draw_texture_ex(
        texture,
        power_up.x,
        power_up.y,
        color,
        DrawTextureParams {
            dest_size: Some(Vec2::new(power_up.width, power_up.height)),
            ..Default::default()
        },
    );
}

fn draw_beer_fountain(game: &Game, color: Color) {
    let fountain = game.entities.player.beer_fountain_rect();
    let bottle = game.entities.player.upright_beer_bottle_rect();
    let splash = game.entities.player.beer_fountain_splash_rect();
    let frame_width = game.textures.beer_fountain_sheet.width() / BEER_FOUNTAIN_FRAME_COUNT as f32;
    let frame_height = game.textures.beer_fountain_sheet.height();
    let frame = ((get_time() / BEER_FOUNTAIN_FRAME_TIME) as usize) % BEER_FOUNTAIN_FRAME_COUNT;

    draw_texture_ex(
        &game.textures.beer_fountain_sheet,
        fountain.x,
        fountain.y,
        color,
        DrawTextureParams {
            dest_size: Some(Vec2::new(fountain.width, fountain.height)),
            source: Some(TextureRect::new(
                frame as f32 * frame_width,
                0.0,
                frame_width,
                frame_height,
            )),
            ..Default::default()
        },
    );

    draw_texture_ex(
        &game.textures.upright_beer_bottle,
        bottle.x,
        bottle.y,
        color,
        DrawTextureParams {
            dest_size: Some(Vec2::new(bottle.width, bottle.height)),
            ..Default::default()
        },
    );

    if game.timers.beer_fountain_splash_end_time > 0.0 {
        draw_texture_ex(
            &game.textures.beer_fountain_splash,
            splash.x,
            splash.y,
            color,
            DrawTextureParams {
                dest_size: Some(Vec2::new(splash.width, splash.height)),
                ..Default::default()
            },
        );
    }
}

fn game_viewport(width: i32, height: i32) -> (i32, i32, i32, i32) {
    let scale = (width as f32 / WORLD_W).min(height as f32 / WORLD_H);
    let w = (WORLD_W * scale).round() as i32;
    let h = (WORLD_H * scale).round() as i32;
    ((width - w) / 2, (height - h) / 2, w, h)
}

pub fn paddle_target(screen_x: f32) -> f32 {
    let (width, height) = screen_size();
    let pixel_x = screen_x * macroquad::window::screen_dpi_scale();
    world_x(pixel_x, width as i32, height as i32)
}

fn world_x(pixel_x: f32, width: i32, height: i32) -> f32 {
    let (left, _, w, _) = game_viewport(width, height);
    (pixel_x - left as f32) * WORLD_W / w.max(1) as f32
}

pub fn set_game_camera() {
    // Camera viewports use framebuffer pixels, including on high-DPI displays.
    let (width, height) = screen_size();
    set_camera(&Camera2D {
        viewport: Some(game_viewport(width as i32, height as i32)),
        zoom: vec2(2.0 / WORLD_W, 2.0 / WORLD_H),
        target: vec2(WORLD_W / 2.0, WORLD_H / 2.0),
        ..Default::default()
    });
}

fn get_color(game: &Game) -> Color {
    if game.timers.rainbow_mode_end_time > 0.0 {
        let t = get_time() as f32;
        Color::new(
            (t * 2.0).sin() * 0.5 + 0.5,
            (t * 2.0 + 2.0).sin() * 0.5 + 0.5,
            (t * 2.0 + 4.0).sin() * 0.5 + 0.5,
            1.0,
        )
    } else {
        WHITE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_positions_follow_the_visible_playfield() {
        assert_eq!(world_x(227., 844, 390), 0.);
        assert_eq!(world_x(422., 844, 390), WORLD_W / 2.);
        assert_eq!(world_x(617., 844, 390), WORLD_W);
        assert_eq!(world_x(195., 390, 844), WORLD_W / 2.);
        assert_eq!(world_x(390., 780, 1688), WORLD_W / 2.);
    }

    #[test]
    fn playfield_fits_and_stays_centered_after_resizing() {
        assert_eq!(game_viewport(3840, 2160), (840, 0, 2160, 2160));
        assert_eq!(game_viewport(3440, 1440), (1000, 0, 1440, 1440));
        assert_eq!(game_viewport(900, 1601), (0, 350, 900, 900));
        assert_eq!(game_viewport(800, 800), (0, 0, 800, 800));
    }
}
