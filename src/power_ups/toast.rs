use super::BallModifier;
use crate::{WORLD_H, WORLD_W, entities::Ball};
use macroquad::math::{Vec2, vec2};

pub const CLINK: f32 = 0.62;
const CAPTIONS: [&str; 3] = ["Skall!", "CHHHHHHHHH", "CHHHHHHHHH"];
const SWEEP: f32 = 1.55;
const GAP: f32 = 0.25;
const PERIOD: f32 = SWEEP + GAP;
pub const DURATION: f32 = PERIOD * (CAPTIONS.len() - 1) as f32 + SWEEP;
pub const SIZE: f32 = WORLD_H * 0.37;
const HOLD: f32 = 0.36;
const CONTACT: f32 = 0.075;

// Both halves of yachter-toast.png pivot around the center of the bottle cap.
pub struct Hand {
    pub cap: Vec2,
    pub angle: f32,
    pub side: f32,
}

impl Hand {
    pub fn pair(time: f32) -> [Self; 2] {
        let t = if time <= CLINK {
            time / CLINK
        } else {
            1. - ((time - CLINK - HOLD) / (SWEEP - CLINK - HOLD)).max(0.)
        };
        let reach = t * t * (3. - 2. * t);
        let recoil = if time > CLINK + CONTACT {
            let phase = ((time - CLINK - CONTACT) / (HOLD - CONTACT)).min(1.);
            (phase * std::f32::consts::PI).sin() * 9.
        } else {
            0.
        };
        let x = -SIZE * 0.24 + reach * (WORLD_W * 0.5 + SIZE * 0.18) - recoil;
        let y = WORLD_H * (0.62 - 0.09 * reach) + recoil;
        [1., -1.].map(|side| Self {
            cap: vec2(if side > 0. { x } else { WORLD_W - x }, y),
            angle: side * (0.08 + 0.24 * reach),
            side,
        })
    }

    fn touches(&self, point: Vec2, radius: f32) -> bool {
        // Transform the ball into the unrotated left sprite's coordinates.
        let local = Vec2::from_angle(-self.angle).rotate(point - self.cap) / SIZE;
        let x = local.x * self.side;
        let y = local.y;
        let r = radius / SIZE;
        // Neck, glass body, curled fingers, then sleeve.
        (y >= -0.03 - r && y <= 0.35 + r && x.abs() <= 0.075 + r)
            || (y >= 0.29 - r && y <= 0.95 + r && x.abs() <= 0.145 + r)
            || (y >= 0.69 - r && y <= 0.95 + r && x >= -0.30 - r && x <= 0.18 + r)
            || (y >= 0.78 - r && y <= 0.94 + r && x < -0.29 + r)
    }
}

#[derive(Clone, Default)]
pub struct Toast {
    pub elapsed: f32,
}

impl Toast {
    pub fn clinks_within(&self, dt: f32) -> bool {
        (0..CAPTIONS.len()).any(|i| {
            let at = i as f32 * PERIOD + CLINK;
            self.elapsed < at && self.elapsed + dt >= at
        })
    }

    pub fn current_sweep(&self) -> Option<(f32, &'static str)> {
        let index = (self.elapsed / PERIOD) as usize;
        let time = self.elapsed - index as f32 * PERIOD;
        (time < SWEEP && self.elapsed < DURATION).then(|| (time, CAPTIONS[index]))
    }
}

impl BallModifier for Toast {
    fn advance(&mut self, dt: f32, balls: &mut [Ball]) {
        let start = self.elapsed;
        self.elapsed = (start + dt).min(DURATION);

        // Only the inward part of each sweep hits balls. A frame can cross a gap.
        for index in 0..CAPTIONS.len() {
            let offset = index as f32 * PERIOD;
            let from = start.max(offset);
            let to = self.elapsed.min(offset + CLINK);
            if from >= to {
                continue;
            }

            // Sample the inward sweep so a slow frame can't skip over a ball.
            let steps = ((to - from) * 90.).ceil() as usize;
            for i in 1..=steps {
                let time = from + (to - from) * i as f32 / steps as f32;
                let hands = Hand::pair(time - offset);
                let fraction = (time - start) / dt;
                for ball in balls.iter_mut().filter(|b| !b.is_held()) {
                    let position =
                        vec2(ball.prev_x, ball.prev_y).lerp(vec2(ball.x, ball.y), fraction);
                    if hands.iter().any(|hand| hand.touches(position, ball.radius)) {
                        ball.velocity_y = -ball.velocity_y.abs().max(WORLD_H * 0.004);
                    }
                }
            }
        }
    }

    fn finished(&self) -> bool {
        self.elapsed >= DURATION
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::Paddle;

    fn ball_at(x: f32, y: f32) -> Ball {
        Ball {
            x,
            y,
            prev_x: x,
            prev_y: y,
            velocity_x: 0.4,
            velocity_y: 1.,
            ..Ball::new()
        }
    }

    #[test]
    fn both_sides_launch_all_balls_in_their_path_even_on_a_slow_frame() {
        let mut balls = [80., 180., 320., 420.].map(|x| ball_at(x, 350.));
        balls[2].velocity_y = 3.;
        Toast::default().advance(CLINK + 0.1, &mut balls);
        assert!(
            balls
                .iter()
                .all(|b| b.velocity_y < 0. && b.velocity_x == 0.4)
        );
        assert_eq!(balls[2].velocity_y, -3.);
    }

    #[test]
    fn misses_held_balls_and_retreating_hands_do_not_launch() {
        let mut held = ball_at(100., 350.);
        let mut paddle = Paddle::new();
        paddle.x = 80.;
        paddle.y = 360.;
        held.hold_on_paddle(paddle.hitbox());
        let mut balls = [held, ball_at(80., 100.)];
        let mut toast = Toast::default();
        toast.advance(CLINK, &mut balls);
        assert!(balls[0].is_held());
        assert_eq!(balls[0].velocity_y, 0.);
        assert_eq!(balls[1].velocity_y, 1.);
        balls[1] = ball_at(80., 350.);
        toast.advance(PERIOD - CLINK, &mut balls);
        assert_eq!(balls[1].velocity_y, 1.);
        assert_eq!(toast.elapsed, PERIOD);
    }

    #[test]
    fn three_clinks_have_separate_captions_and_quiet_gaps() {
        let mut toast = Toast::default();
        for (index, caption) in ["Skall!", "CHHHHHHHHH", "CHHHHHHHHH"].iter().enumerate() {
            let mut balls = [ball_at(100., 350.)];
            let clink = index as f32 * PERIOD + CLINK;
            toast.advance(clink - toast.elapsed, &mut balls);
            assert_eq!(toast.current_sweep().unwrap().1, *caption);
            assert!(balls[0].velocity_y < 0.);
            balls[0].velocity_y = 1.;
            toast.advance(SWEEP - CLINK + GAP / 2., &mut balls);
            assert!(toast.current_sweep().is_none());
            assert_eq!(balls[0].velocity_y, 1.);
        }
        assert_eq!(toast.elapsed, DURATION);
    }
}
