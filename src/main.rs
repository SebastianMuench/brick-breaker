use macroquad::prelude::*;

use crate::game::{Game, GameTextures};

mod draw;
mod entities;
mod game;
mod kenner;
mod lava_lamp;
mod levels;
mod menu;
mod partybox;
mod pirates;
mod pool;
mod settings;
mod state;
mod system;
mod toast;

pub const BLOCKS_W: usize = 10;
pub const BLOCKS_H: usize = 10;

// we'll use this to scale the entire game
pub const WORLD_W: f32 = 500.0;
pub const WORLD_H: f32 = 500.0;
pub const PADDLE_MOVE_DELTA: f32 = WORLD_W * 0.01;

const SPEED_MULTIPLYER: f32 = 1.1;

#[macroquad::main("Seppong")]
async fn main() {
    // Avoid replaying the same item drops and hidden roles on every launch.
    macroquad::rand::srand((macroquad::miniquad::date::now() * 1_000_000.) as u64);
    let mut game = Game::new(GameTextures::load().await);

    loop {
        clear_background(BLACK);

        game.update();
        game.draw();

        next_frame().await
    }
}
