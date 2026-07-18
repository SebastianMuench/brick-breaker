mod collision;
mod movement;
mod power_ups;

pub use collision::{
    handle_beer_fountain_collision, handle_block_collision, handle_paddle_collision,
    handle_site_collision, handle_top_collision, release_sticky_balls,
};
pub use movement::{
    check_ball_out_of_bounds, increase_speed, update_ball_position, update_ball_previous_position,
    update_falling_power_ups_position, update_held_ball_positions, update_player_position,
};
pub use power_ups::{
    handle_power_up_collision, update_ball_effects, update_beer_fountain, update_grill,
    update_rainbow_mode,
};

use crate::{BLOCKS_H, BLOCKS_W, entities::Ball, game::Game, state::GameState};
use macroquad::prelude::*;

pub fn toggle_game(game: &mut Game) {
    if is_key_pressed(KeyCode::P) {
        game.state = match game.state {
            GameState::Playing => GameState::Pause,
            GameState::Pause => {
                game.timers.next_speed_increase_time = get_time() + 10.0;
                GameState::Playing
            }
            state => state,
        };
    }
}

pub fn game_won(game: &Game) -> bool {
    for row in game.entities.blocks.iter().take(BLOCKS_H) {
        for block in row.iter().take(BLOCKS_W) {
            if block.active {
                return false;
            }
        }
    }

    true
}

pub fn game_lost(balls: &[Ball]) -> bool {
    balls.is_empty()
}
