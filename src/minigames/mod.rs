pub mod pirates;

use crate::{
    draw,
    game::{Game, GameEntities},
};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub enum Minigame {
    Pirates(pirates::Challenge),
}

impl Minigame {
    pub fn pirates() -> Self {
        Self::Pirates(pirates::Challenge::new(rand::gen_range(0, 2)))
    }

    /// Return true once the frozen round can resume.
    pub fn advance(&mut self, entities: &mut GameEntities, press: Option<Vec2>, dt: f32) -> bool {
        match self {
            Self::Pirates(challenge) => {
                challenge.advance(dt, draw::pirates::input(press), entities)
            }
        }
    }

    pub fn draw(self, game: &Game) {
        match self {
            Self::Pirates(challenge) => draw::pirates::draw(game, challenge),
        }
    }
}
