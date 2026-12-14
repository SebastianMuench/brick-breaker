pub mod expedition;
pub mod pirates;

use crate::{draw, game::Game};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub enum Minigame {
    Pirates(pirates::Challenge),
    Expedition(expedition::Challenge),
}

impl Minigame {
    pub fn pirates() -> Self {
        Self::Pirates(pirates::Challenge::new(rand::gen_range(0, 2)))
    }

    /// Return true once the frozen round can resume.
    pub fn advance(&mut self, game: &mut Game, press: Option<Vec2>, dt: f32) -> bool {
        match self {
            Self::Expedition(c) => c.advance(game, draw::expedition::input(c, game, press), dt),
            Self::Pirates(challenge) => {
                challenge.advance(dt, draw::pirates::input(press), &mut game.entities)
            }
        }
    }

    pub fn draw(self, game: &Game) {
        match self {
            Self::Expedition(c) => draw::expedition::draw(game, c),
            Self::Pirates(challenge) => draw::pirates::draw(game, challenge),
        }
    }
}
