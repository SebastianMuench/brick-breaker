use super::{ChallengeOutcome, Reward};
use crate::{
    KEYBOARD_PADDLE_STEP, WORLD_H, WORLD_W,
    entities::{Ball, BlockCoordinates},
    events::{GameEvent, Wall},
    input::PlayerInput,
    settings::GameSpeed,
    system::{block_contact, calculate_paddle_bounce_velocity},
    world::{STEP, World},
};
use macroquad::prelude::*;

const HITS_PER_BRICK: u8 = 1;
const LAST_DEPTH: u8 = 4;
pub const ZOOM_TIME: f32 = 0.8;
pub const SCRATCH_TIME: f32 = ZOOM_TIME * 0.7;
pub const LIMIT: f32 = 15.;
pub const TOP: f32 = 65.;
pub const EDGE: f32 = 12.;
pub const BRICKS: usize = 10;
const DROP_AT: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Zoom,
    Play,
    Finale,
    Reward,
}

#[derive(Clone, Copy)]
pub struct Challenge {
    pub phase: Phase,
    pub elapsed: f32,
    pub depth: u8,
    pub earned: u8,
    paid: u8,
    accumulator: f32,
    pub ball: Ball,
    pub paddle: Rect,
    pub bricks: [bool; BRICKS],
    pub cabinet: Option<Rect>,
}

pub fn brick(i: usize) -> BlockCoordinates {
    BlockCoordinates {
        x: 22. + 92. * (i % 5) as f32,
        y: 90. + 41. * (i / 5) as f32,
        width: 88.,
        height: 36.,
    }
}

impl Challenge {
    pub fn new() -> Self {
        Self::layer(2, 0)
    }

    fn layer(depth: u8, earned: u8) -> Self {
        let speed = 1.15_f32.powi(i32::from(depth - 2));
        Self {
            phase: Phase::Zoom,
            elapsed: 0.,
            depth,
            earned,
            paid: 0,
            accumulator: 0.,
            ball: Ball {
                x: 250.,
                y: 390.,
                prev_x: 250.,
                prev_y: 390.,
                radius: 10.,
                velocity_x: if depth == 3 { -1.35 } else { 1.35 } * speed,
                velocity_y: -3.4 * speed,
                ..Ball::new()
            },
            paddle: Rect::new(190., 446., 120., 40.),
            bricks: [true; BRICKS],
            cabinet: None,
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.elapsed = 0.;
        self.accumulator = 0.;
    }

    pub fn advance(
        &mut self,
        world: &mut World,
        input: PlayerInput,
        dt: f32,
        speed: GameSpeed,
    ) -> ChallengeOutcome {
        let dt = dt.clamp(0., 0.1);
        self.elapsed += dt;
        match self.phase {
            Phase::Zoom if self.elapsed >= ZOOM_TIME => self.enter(Phase::Play),
            Phase::Play if self.elapsed >= LIMIT => self.enter(Phase::Reward),
            Phase::Play => {
                self.accumulator += dt * speed.multiplier() as f32;
                while self.accumulator >= STEP && self.phase == Phase::Play {
                    self.accumulator -= STEP;
                    self.tick(input, &mut world.entities.events);
                }
            }
            Phase::Finale if self.elapsed >= 1.8 => self.enter(Phase::Reward),
            Phase::Reward => {
                while self.paid < self.earned && self.elapsed >= 0.15 + f32::from(self.paid) * 0.1 {
                    world.apply_reward(Reward::FreeHit);
                    self.paid += 1;
                }
                if self.elapsed >= 0.85 + f32::from(self.earned) * 0.1 {
                    return if self.earned > 0 {
                        ChallengeOutcome::Won
                    } else {
                        ChallengeOutcome::Lost
                    };
                }
            }
            _ => {}
        }
        ChallengeOutcome::Running
    }

    fn tick(&mut self, input: PlayerInput, events: &mut Vec<GameEvent>) {
        let old = self.paddle.x;
        let direction = i8::from(input.right) - i8::from(input.left);
        self.paddle.x = (input.target_x.map_or(old, |x| x - self.paddle.w / 2.)
            + f32::from(direction) * KEYBOARD_PADDLE_STEP)
            .clamp(EDGE, WORLD_W - EDGE - self.paddle.w);

        if let Some(drop) = &mut self.cabinet {
            drop.y += 4.2;
            if drop.overlaps(&self.paddle) {
                if self.depth == LAST_DEPTH {
                    self.enter(Phase::Finale);
                } else {
                    *self = Self::layer(self.depth + 1, self.earned);
                }
                return;
            }
            if drop.y > self.paddle.bottom() {
                self.enter(Phase::Reward);
                return;
            }
        }

        let b = &mut self.ball;
        (b.prev_x, b.prev_y) = (b.x, b.y);
        b.x += b.velocity_x;
        b.y += b.velocity_y;
        let bound = EDGE + b.radius;
        if b.x < bound || b.x > WORLD_W - bound {
            events.push(GameEvent::WallHit(if b.x < bound {
                Wall::Left
            } else {
                Wall::Right
            }));
            b.x = b.x.clamp(bound, WORLD_W - bound);
            b.velocity_x = -b.velocity_x;
        }
        if b.y < TOP + b.radius {
            events.push(GameEvent::WallHit(Wall::Top));
            b.y = TOP + b.radius;
            b.velocity_y = b.velocity_y.abs();
        }
        if b.velocity_y > 0.
            && b.prev_y + b.radius <= self.paddle.y
            && b.y + b.radius >= self.paddle.y
            && (self.paddle.x..=self.paddle.right()).contains(&b.x)
        {
            events.push(GameEvent::PaddleHit(vec2(b.x, self.paddle.y)));
            b.y = self.paddle.y - b.radius;
            (b.velocity_x, b.velocity_y) =
                calculate_paddle_bounce_velocity(b.velocity_x, b.velocity_y, self.paddle.x - old);
        }
        if b.y - b.radius > WORLD_H {
            events.push(GameEvent::BallLost);
            self.enter(Phase::Reward);
            return;
        }
        let first = (0..BRICKS)
            .filter(|&i| self.bricks[i])
            .filter_map(|i| block_contact::contact(b, brick(i)).map(|hit| (i, hit)))
            .min_by(|a, b| a.1.time.total_cmp(&b.1.time));
        if let Some((i, hit)) = first {
            hit.bounce(b);
            events.push(GameEvent::BrickDestroyed {
                rect: brick(i),
                hits_before: 1,
                piercing: false,
            });
            self.bricks[i] = false;
            self.earned += HITS_PER_BRICK;
            if self.bricks.iter().filter(|&&live| !live).count() == DROP_AT {
                let r = brick(i);
                self.cabinet = Some(Rect::new(r.x + r.width / 2. - 24., r.y, 48., 64.));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        entities::PowerUp,
        levels::{Grid, LEVEL_COUNT},
        minigames::Minigame,
        world::RoundOutcome,
    };

    #[test]
    fn three_playable_layers_end_with_a_fake_zoom() {
        let mut world = World::new(0, Grid::Standard, &Default::default());
        let mut c = Challenge::new();
        for depth in 2..=4 {
            assert_eq!(c.depth, depth);
            assert_eq!(c.phase, Phase::Zoom);
            // Move to the first return, then stay still for a clean bounce.
            let input = PlayerInput {
                target_x: Some(if depth == 3 { 70. } else { 430. }),
                ..Default::default()
            };
            for _ in 0..500 {
                c.advance(&mut world, input, STEP, GameSpeed::Normal);
                if c.depth != depth || matches!(c.phase, Phase::Finale | Phase::Reward) {
                    break;
                }
            }
            assert!(c.earned >= 2 * (depth - 1));
        }
        assert_eq!(c.phase, Phase::Finale);
        for _ in 0..19 {
            c.advance(&mut world, Default::default(), 0.1, GameSpeed::Normal);
        }
        assert_eq!(c.phase, Phase::Reward);
        assert_eq!(world.timers.now, 0.);
        assert_eq!(world.entities.balls.len(), 1);
    }

    #[test]
    fn misses_and_timeout_keep_earlier_hits() {
        let mut world = World::new(0, Grid::Portrait, &Default::default());
        for case in 0..3 {
            let mut c = Challenge::layer(3, 3);
            c.enter(Phase::Play);
            match case {
                0 => c.ball.y = 530.,
                1 => c.cabinet = Some(Rect::new(40., 485., 48., 64.)),
                _ => c.elapsed = LIMIT - STEP / 2.,
            }
            c.advance(&mut world, Default::default(), STEP, GameSpeed::Normal);
            assert_eq!(c.phase, Phase::Reward);
            assert_eq!(c.earned, 3);
        }
    }

    #[test]
    fn payout_damages_then_drops_once_and_resolves_round() {
        for level in [0, LEVEL_COUNT - 1] {
            let mut w = World::new(level, Grid::Standard, &Default::default());
            for b in w.entities.blocks.iter_mut().flatten() {
                b.hits_left = 0;
            }
            let last = &mut w.entities.blocks[1][2];
            last.hits_left = 2;
            last.power_up = Some(PowerUp::ExtraBall);
            let mut c = Challenge::layer(2, 3);
            c.enter(Phase::Reward);
            let mut result = ChallengeOutcome::Running;
            for step in 1..=15 {
                result = c.advance(&mut w, Default::default(), 0.1, GameSpeed::Normal);
                if step == 2 {
                    assert_eq!(w.entities.blocks[1][2].hits_left, 1);
                    assert!(w.entities.falling_power_ups.is_empty());
                }
                if result != ChallengeOutcome::Running {
                    break;
                }
            }
            assert_eq!(result, ChallengeOutcome::Won);
            assert_eq!(w.entities.falling_power_ups.len(), 1);
            let outcome = w.resolve_minigame(Minigame::Seppong(c), result);
            assert!(matches!(
                (level, outcome),
                (0, RoundOutcome::LevelCleared) | (_, RoundOutcome::GameWon)
            ));
        }
    }
}
