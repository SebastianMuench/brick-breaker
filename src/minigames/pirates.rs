use super::{ChallengeOutcome, Reward};
use crate::{WORLD_W, levels::Board, world::World};

#[derive(Clone, Copy)]
pub enum Phase {
    Choose,
    Reveal,
    Kraken { row: usize },
}

#[derive(Clone, Copy)]
pub struct Challenge {
    pub mutineer: usize,
    pub selected: usize,
    pub phase: Phase,
    pub elapsed: f32,
}

pub enum Input {
    Focus(usize),
    Pick(usize),
    Confirm,
    None,
}

fn fullest_row(board: &Board) -> usize {
    board
        .iter()
        .enumerate()
        .min_by_key(|(_, row)| row.iter().filter(|b| b.hits_left == 0).count())
        .unwrap()
        .0
}

impl Challenge {
    pub fn new(mutineer: usize) -> Self {
        Self {
            mutineer,
            selected: 0,
            phase: Phase::Choose,
            elapsed: 0.,
        }
    }

    pub fn won(self) -> bool {
        self.selected == self.mutineer
    }

    pub fn reach(self) -> f32 {
        // Extend for one second, then pull the tentacle back twice as fast.
        WORLD_W * self.elapsed.min(3. - 2. * self.elapsed).clamp(0., 1.)
    }

    pub fn advance(&mut self, world: &mut World, input: Input, dt: f32) -> ChallengeOutcome {
        self.elapsed += dt;
        match self.phase {
            Phase::Choose => {
                match input {
                    Input::Focus(i) => self.selected = i,
                    Input::Pick(i) => self.selected = i,
                    _ => {}
                }
                if matches!(input, Input::Pick(_) | Input::Confirm) {
                    self.phase = Phase::Reveal;
                    self.elapsed = 0.;
                }
            }
            Phase::Reveal if self.elapsed >= 1.5 => {
                if !self.won() {
                    return ChallengeOutcome::Lost;
                }
                self.phase = Phase::Kraken {
                    row: fullest_row(&world.entities.blocks),
                };
                self.elapsed = 0.;
            }
            Phase::Reveal => {}
            Phase::Kraken { row } => {
                // Even a long frame that skips the tip's arrival must clear the full row.
                let width = world.entities.grid.columns();
                let reach = self.elapsed * width as f32;
                let columns = (0..width).take_while(|&i| reach >= i as f32 + 0.5).count();
                world.apply_reward(Reward::Kraken { row, columns });
                if self.elapsed >= 1.5 {
                    return ChallengeOutcome::Won;
                }
            }
        }
        ChallengeOutcome::Running
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::PowerUp;

    #[test]
    fn both_roles_and_choices() {
        for role in 0..2 {
            for pick in 0..2 {
                let mut world = World::new(0, crate::levels::Grid::Standard, &Default::default());
                let mut c = Challenge::new(role);
                assert_eq!(
                    c.advance(&mut world, Input::Focus(pick), 30.),
                    ChallengeOutcome::Running
                );
                assert_eq!(
                    c.advance(&mut world, Input::Confirm, 0.),
                    ChallengeOutcome::Running
                );
                assert_eq!(
                    c.advance(&mut world, Input::Pick(1 - pick), 1.),
                    ChallengeOutcome::Running
                );
                assert_eq!(
                    c.advance(&mut world, Input::None, 0.6),
                    if role != pick {
                        ChallengeOutcome::Lost
                    } else {
                        ChallengeOutcome::Running
                    }
                );
                assert_eq!(world.entities.blocks[3][0].hits_left, 1);
                assert!(world.entities.events.is_empty());
            }
        }
    }

    #[test]
    fn sweep_breaks_top_tie_once_and_drops_loot() {
        let mut world = World::new(0, crate::levels::Grid::Standard, &Default::default());
        for row in &mut world.entities.blocks {
            for b in row {
                b.hits_left = 0;
            }
        }
        for r in [1, 3] {
            for i in [0, 9] {
                world.entities.blocks[r][i].hits_left = 3;
                world.entities.blocks[r][i].power_up = Some(PowerUp::VerraeterAnBord);
            }
        }
        let mut c = Challenge::new(1);
        c.advance(&mut world, Input::Pick(1), 0.);
        c.advance(&mut world, Input::None, 1.5);
        assert_eq!(
            c.advance(&mut world, Input::None, 0.5),
            ChallengeOutcome::Running
        );
        assert_eq!(world.entities.blocks[1][0].hits_left, 0);
        assert_eq!(world.entities.blocks[1][9].hits_left, 3);
        assert_eq!(
            c.advance(&mut world, Input::None, 1.1),
            ChallengeOutcome::Won
        );
        assert_eq!(world.entities.blocks[1][9].hits_left, 0);
        assert_eq!(world.entities.blocks[3][0].hits_left, 3);
        assert_eq!(world.entities.falling_power_ups.len(), 2);
    }
}
