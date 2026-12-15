use crate::entities::{Animation, Ball, BallEffect};

pub fn ignite(balls: &mut [Ball], until: f64) {
    for ball in balls {
        if let BallEffect::Fire { expires_at, .. } = &mut ball.ball_effect {
            *expires_at = expires_at.max(until);
        } else {
            ball.ball_effect = BallEffect::Fire {
                expires_at: until,
                animation: Animation::new(crate::entities::FIRE_BALL_FRAMES, 0.1),
            };
        }
    }
}

pub fn advance(balls: &mut [Ball], now: f64, dt: f32) {
    for ball in balls {
        match &mut ball.ball_effect {
            BallEffect::Normal => {}
            BallEffect::Fire {
                expires_at,
                animation,
            } => {
                if now > *expires_at {
                    ball.ball_effect = BallEffect::Normal;
                } else {
                    animation.update(dt);
                }
            }
        }
    }
}
