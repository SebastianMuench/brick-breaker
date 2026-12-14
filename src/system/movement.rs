use macroquad::prelude::*;

use crate::{WORLD_H, entities::Ball, game::Game};

pub fn increase_speed(game: &mut Game, speed_multiplier: f32) {
    if game.timers.now > game.timers.next_speed_increase_time {
        game.timers.next_speed_increase_time = game.timers.now + 10.0;
        for ball in game.entities.balls.iter_mut() {
            scale_ball_speed(ball, speed_multiplier);
        }
    }
}

fn scale_ball_speed(ball: &mut Ball, speed_multiplier: f32) {
    if let Some(held) = ball.held_by_paddle.as_mut() {
        held.release_velocity_x *= speed_multiplier;
        held.release_velocity_y *= speed_multiplier;
    } else {
        ball.velocity_x *= speed_multiplier;
        ball.velocity_y *= speed_multiplier;
    }
}

pub fn check_ball_out_of_bounds(game: &mut Game) {
    if game.automatic() {
        crate::power_ups::kenner::bounce_at_bottom(&mut game.entities.balls);
        return;
    }
    game.entities
        .balls
        .retain(|ball| ball.is_held() || ball.y - ball.radius <= WORLD_H);
}

pub fn update_ball_position(balls: &mut [Ball], dt: f32) {
    for ball in balls {
        // Scale displacement only, preserving bounce angles and speed upgrades.
        let factor = if ball.slow_remaining > 0. {
            crate::power_ups::partybox::SLOW_FACTOR
        } else {
            1.
        };
        ball.slow_remaining = (ball.slow_remaining - dt).max(0.);
        if !ball.is_held() {
            ball.x += ball.velocity_x * factor;
            ball.y += ball.velocity_y * factor;
        }
    }
}

pub fn update_held_ball_positions(game: &mut Game) {
    let paddle_hitbox = game
        .entities
        .player
        .active_hitbox(game.active.beer_fountain_end_time > 0.0);

    for ball in game.entities.balls.iter_mut() {
        ball.update_held_position(paddle_hitbox);
    }
}

pub fn update_falling_power_ups_position(game: &mut Game) {
    for power_up in game.entities.falling_power_ups.iter_mut() {
        power_up.y += power_up.velocity_y;
    }
}

pub fn update_ball_previous_position(game: &mut Game) {
    for ball in game.entities.balls.iter_mut() {
        ball.prev_x = ball.x;
        ball.prev_y = ball.y;
    }
}

pub fn update_player_position(game: &mut Game) {
    if game.entities.grid.mobile() {
        game.entities
            .player
            .fit_mobile_board(crate::draw::board_aspect());
    } else {
        game.entities.player.y = WORLD_H * 0.95;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{BallEffect, Rect};

    #[test]
    fn slowdown_preserves_bounces_and_speed_upgrades() {
        let mut balls = [Ball {
            x: 0.,
            y: 0.,
            velocity_x: 2.,
            velocity_y: 4.,
            slow_remaining: 0.1,
            ..Ball::new()
        }];
        update_ball_position(&mut balls, 0.1);
        assert_eq!((balls[0].x, balls[0].y), (1.1, 2.2));
        balls[0].velocity_y *= -1.;
        scale_ball_speed(&mut balls[0], 1.5);
        update_ball_position(&mut balls, 0.1);
        assert_eq!((balls[0].x, balls[0].y), (4.1, -3.8));
    }

    #[test]
    fn held_release_velocity_scales_when_speed_increases() {
        let paddle_hitbox = Rect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 10.0,
        };
        let mut ball = Ball {
            x: 120.0,
            y: 196.0,
            prev_x: 120.0,
            prev_y: 196.0,
            radius: 5.0,
            velocity_x: 0.2,
            velocity_y: 0.6,
            ball_effect: BallEffect::Normal,
            slow_remaining: 0.,
            projection_contacts: Default::default(),
            held_by_paddle: None,
        };
        ball.hold_on_paddle(paddle_hitbox);

        scale_ball_speed(&mut ball, 1.5);

        let held = ball.held_by_paddle.unwrap();
        assert!((held.release_velocity_x - 0.3).abs() < 0.0001);
        assert!((held.release_velocity_y - 0.9).abs() < 0.0001);
    }
}
