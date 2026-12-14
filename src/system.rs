mod collision;
mod movement;
mod power_ups;

pub use collision::{
    handle_beer_fountain_collision, handle_block_collision, handle_paddle_collision,
    handle_site_collision, handle_top_collision, kraken_hit, release_sticky_balls,
    update_lava_lamp,
};
pub use movement::{
    check_ball_out_of_bounds, increase_speed, update_ball_position, update_ball_previous_position,
    update_falling_power_ups_position, update_held_ball_positions, update_player_position,
};
pub use power_ups::{
    handle_power_up_collision, update_ball_effects, update_beer_fountain, update_grill,
    update_rainbow_mode,
};
