use super::{ChallengeOutcome, Reward};
use crate::{events::GameEvent, world::World};

pub const ZONE: f32 = 0.14;
const LIMIT: f32 = 20.;
const TARGET_HITS: u8 = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Play,
    Won,
    Lost,
}

#[derive(Clone, Copy)]
pub struct Challenge {
    pub phase: Phase,
    pub elapsed: f32,
    pub result_elapsed: f32,
    pub hits: u8,
    pub punch: f32,
}

impl Challenge {
    pub fn new() -> Self {
        Self {
            phase: Phase::Ready,
            elapsed: 0.,
            result_elapsed: 0.,
            hits: 0,
            punch: 0.,
        }
    }

    pub fn meter(&self) -> f32 {
        (self.elapsed * 3.2).sin() * 0.5 + 0.5
    }

    pub fn advance(&mut self, world: &mut World, press: bool, dt: f32) -> ChallengeOutcome {
        let dt = dt.clamp(0., 0.1);
        self.punch = (self.punch - dt).max(0.);
        match self.phase {
            Phase::Ready if press => self.phase = Phase::Play,
            Phase::Play => {
                // Judge the marker that was on screen when the player pressed.
                let on_target = (self.meter() - 0.5).abs() <= ZONE;
                self.elapsed += dt;
                if self.elapsed >= LIMIT {
                    self.phase = Phase::Lost;
                } else if press && self.punch <= 0. {
                    self.punch = 0.25;
                    world
                        .entities
                        .events
                        .push(GameEvent::DoorPunch { landed: on_target });
                    if on_target {
                        self.hits += 1;
                        if self.hits >= TARGET_HITS {
                            self.phase = Phase::Won;
                            world.apply_reward(Reward::Backpack);
                        }
                    }
                }
            }
            Phase::Won | Phase::Lost => {
                self.result_elapsed += dt;
                if self.result_elapsed >= 2.5 {
                    return if self.phase == Phase::Won {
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{levels::Grid, settings::GameSettings};

    fn world() -> World {
        World::new(0, Grid::Standard, &GameSettings::default())
    }

    #[test]
    fn punch_scores_the_visible_marker_even_if_next_frame_is_outside() {
        let mut world = world();
        let mut c = Challenge::new();
        c.advance(&mut world, true, 0.);
        c.advance(&mut world, false, 0.08);
        c.advance(&mut world, true, 0.02);
        assert_eq!(c.hits, 1);
    }

    #[test]
    fn timing_misses_and_five_hits_pay_only_once() {
        let mut world = world();
        let mut c = Challenge::new();
        c.advance(&mut world, true, 0.);
        c.elapsed = std::f32::consts::FRAC_PI_2 / 3.2;
        c.advance(&mut world, true, 0.);
        assert_eq!(c.hits, 0);
        for _ in 0..5 {
            c.elapsed = 0.;
            c.punch = 0.;
            c.advance(&mut world, true, 0.);
        }
        assert!(c.phase == Phase::Won);
        assert_eq!(world.active.door_boost_end_time, 15.);
        let remaining = crate::power_ups::heroes::targets(&world.entities).count();
        c.advance(&mut world, true, 0.1);
        let after = crate::power_ups::heroes::targets(&world.entities).count();
        assert_eq!(remaining, after);
    }

    #[test]
    fn timeout_loses_without_reward() {
        let mut world = world();
        let mut c = Challenge::new();
        c.phase = Phase::Play;
        c.elapsed = 19.95;
        c.advance(&mut world, true, 0.1);
        assert!(c.phase == Phase::Lost);
        assert_eq!(world.active.door_boost_end_time, 0.);
    }
}
