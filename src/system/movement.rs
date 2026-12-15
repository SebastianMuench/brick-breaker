use crate::{
    WORLD_H,
    entities::{Ball, FallingPowerUp, Paddle, Rect},
    events::GameEvent,
    levels::Grid,
};

pub fn increase_speed(balls: &mut [Ball], speed_multiplier: f32) {
    for ball in balls {
        scale_ball_speed(ball, speed_multiplier);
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

pub fn check_ball_out_of_bounds(
    balls: &mut Vec<Ball>,
    automatic: bool,
    events: &mut Vec<GameEvent>,
) {
    if automatic {
        crate::power_ups::kenner::bounce_at_bottom(balls);
        return;
    }
    balls.retain(|ball| {
        let keep = ball.is_held() || ball.y - ball.radius <= WORLD_H;
        if !keep {
            events.push(GameEvent::BallLost);
        }
        keep
    });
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

pub fn update_held_ball_positions(balls: &mut [Ball], paddle_hitbox: Rect) {
    for ball in balls {
        ball.update_held_position(paddle_hitbox);
    }
}

pub fn update_falling_power_ups_position(pickups: &mut [FallingPowerUp]) {
    for power_up in pickups {
        power_up.y += power_up.velocity_y;
    }
}

pub fn update_ball_previous_position(balls: &mut [Ball]) {
    for ball in balls {
        ball.prev_x = ball.x;
        ball.prev_y = ball.y;
    }
}

pub fn update_player_position(player: &mut Paddle, grid: Grid, board_aspect: f32) {
    if grid.mobile() {
        player.fit_mobile_board(board_aspect);
    } else {
        player.y = WORLD_H * 0.95;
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
