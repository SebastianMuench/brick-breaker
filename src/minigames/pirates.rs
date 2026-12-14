use crate::{WORLD_W, game::GameEntities, levels::Board, system::destroy_block};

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

    // True when control should return to the round.
    pub fn advance(&mut self, dt: f32, input: Input, entities: &mut GameEntities) -> bool {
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
                    return true;
                }
                self.phase = Phase::Kraken {
                    row: fullest_row(&entities.blocks),
                };
                self.elapsed = 0.;
            }
            Phase::Reveal => {}
            Phase::Kraken { row } => {
                entities.effects.advance(dt);
                // Even a long frame that skips the tip's arrival must clear the full row.
                let columns = entities.grid.columns();
                for column in 0..columns {
                    if self.elapsed * columns as f32 >= column as f32 + 0.5 {
                        destroy_block(entities, row, column);
                    }
                }
                return self.elapsed >= 1.5;
            }
        }
        false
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
                let mut e = GameEntities::new(0, 0, &[]);
                let mut c = Challenge::new(role);
                assert!(!c.advance(30., Input::Focus(pick), &mut e));
                assert!(!c.advance(0., Input::Confirm, &mut e));
                assert!(!c.advance(1., Input::Pick(1 - pick), &mut e));
                assert_eq!(c.advance(0.6, Input::None, &mut e), role != pick);
                assert_eq!(e.blocks[3][0].hits_left, 1);
                assert_eq!(e.effects.time, 0.);
            }
        }
    }

    #[test]
    fn sweep_breaks_top_tie_once_and_drops_loot() {
        let mut e = GameEntities::new(0, 0, &[]);
        for row in &mut e.blocks {
            for b in row {
                b.hits_left = 0;
            }
        }
        for r in [1, 3] {
            for i in [0, 9] {
                e.blocks[r][i].hits_left = 3;
                e.blocks[r][i].power_up = Some(PowerUp::VerraeterAnBord);
            }
        }
        let mut c = Challenge::new(1);
        c.advance(0., Input::Pick(1), &mut e);
        c.advance(1.5, Input::None, &mut e);
        assert!(!c.advance(0.5, Input::None, &mut e));
        assert_eq!(e.blocks[1][0].hits_left, 0);
        assert_eq!(e.blocks[1][9].hits_left, 3);
        assert!(c.advance(1.1, Input::None, &mut e));
        assert_eq!(e.blocks[1][9].hits_left, 0);
        assert_eq!(e.blocks[3][0].hits_left, 3);
        assert_eq!(e.falling_power_ups.len(), 2);
    }
}
