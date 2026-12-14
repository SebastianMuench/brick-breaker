use macroquad::prelude::*;

use crate::{
    WORLD_H,
    entities::{
        self, BEER_FOUNTAIN_DURATION_SECONDS, Ball, BallEffect, FallingPowerUp,
        GRILL_DURATION_SECONDS, PaddleEffect, PowerUp, Rect as EntityRect,
    },
    game::Game,
};

pub fn handle_power_up_collision(game: &mut Game) -> bool {
    let fire_ball_effect_frame_count = game.textures.fire_ball_effects.len();
    let paddle_hitbox = game
        .entities
        .player
        .active_hitbox(game.timers.beer_fountain_end_time > 0.0);
    let falling_power_ups = std::mem::take(&mut game.entities.falling_power_ups);
    let mut remaining_power_ups = Vec::with_capacity(falling_power_ups.len());
    let mut collected_power_ups = Vec::new();

    for power_up in falling_power_ups {
        if power_up_collides_with_paddle(&power_up, paddle_hitbox) {
            game.entities
                .effects
                .pickup(vec2(power_up.x + power_up.width / 2., paddle_hitbox.y));
            collected_power_ups.push(power_up.power_up);
        } else if power_up.y <= WORLD_H {
            remaining_power_ups.push(power_up);
        }
    }

    game.entities.falling_power_ups = remaining_power_ups;

    let pirates = collected_power_ups.contains(&PowerUp::VerraeterAnBord);
    for power_up in collected_power_ups {
        apply_collected_power_up(game, power_up, fire_ball_effect_frame_count);
    }
    pirates
}

fn power_up_collides_with_paddle(power_up: &FallingPowerUp, paddle_hitbox: EntityRect) -> bool {
    power_up.y + power_up.height >= paddle_hitbox.y
        && power_up.y <= paddle_hitbox.y + paddle_hitbox.height
        && power_up.x + power_up.width >= paddle_hitbox.x
        && power_up.x <= paddle_hitbox.x + paddle_hitbox.width
}

fn apply_collected_power_up(
    game: &mut Game,
    power_up: PowerUp,
    fire_ball_effect_frame_count: usize,
) {
    match power_up {
        PowerUp::VerraeterAnBord => {} // Enter once after resolving all collisions.
        PowerUp::ExtraBall => game.entities.balls.push(Ball::new()),
        PowerUp::PaddleExpand => {
            game.entities
                .player
                .paddle_effects
                .push(PaddleEffect::Expanded {
                    expires_at: game.timers.now + 30.0,
                });
        }
        PowerUp::RainbowMode => {
            game.timers.rainbow_mode_end_time = game.timers.now + 30.0;
        }
        PowerUp::FireBall => {
            let now = game.timers.now;

            for ball in game.entities.balls.iter_mut() {
                ball.ball_effect = BallEffect::Fire {
                    expires_at: now + 5.0,
                    animation: entities::Animation::new(fire_ball_effect_frame_count, 0.1),
                };
            }
        }
        PowerUp::BeerFountain => {
            let now = game.timers.now;
            game.timers.beer_fountain_end_time = now + BEER_FOUNTAIN_DURATION_SECONDS;
        }
        PowerUp::StickyPaddle => {
            game.entities
                .player
                .paddle_effects
                .push(PaddleEffect::Sticky {
                    expires_at: game.timers.now + 30.0,
                });
        }
        PowerUp::LavaLamp => game.entities.lava_lamp.collect(
            game.entities
                .player
                .active_hitbox(game.timers.beer_fountain_end_time > 0.),
        ),
        PowerUp::Kenner => game.timers.kenner = Some(Default::default()),
        PowerUp::Beamer => game.timers.beamer_remaining = 12.,
        PowerUp::Pool => game.timers.pool.get_or_insert_default().refresh(),
        PowerUp::PartyBox => game.timers.partybox = Some(Default::default()),
        PowerUp::Cowbell => game.timers.toast = Some(Default::default()),
        PowerUp::Grill => {
            game.timers.grill_end_time = game.timers.now + GRILL_DURATION_SECONDS;
            game.entities
                .recalculate_power_ups(10, &game.settings.enabled_items);
        }
    }
}

pub fn update_rainbow_mode(game: &mut Game) {
    if game.timers.now > game.timers.rainbow_mode_end_time {
        game.timers.rainbow_mode_end_time = 0.0;
    }
}

pub fn update_beer_fountain(game: &mut Game) {
    let now = game.timers.now;

    if now > game.timers.beer_fountain_end_time {
        game.timers.beer_fountain_end_time = 0.0;
    }
}

pub fn update_grill(game: &mut Game) {
    if game.timers.grill_end_time > 0.0 && game.timers.now > game.timers.grill_end_time {
        game.timers.grill_end_time = 0.0;
        game.entities.recalculate_power_ups(
            game.settings.item_frequency.drop_chance(),
            &game.settings.enabled_items,
        );
    }
}

pub fn update_ball_effects(game: &mut Game) {
    for ball in game.entities.balls.iter_mut() {
        match &mut ball.ball_effect {
            BallEffect::Normal => {}
            BallEffect::Fire {
                expires_at,
                animation,
            } => {
                if game.timers.now > *expires_at {
                    ball.ball_effect = BallEffect::Normal;
                } else {
                    animation.update(get_frame_time());
                }
            }
        }
    }
}
