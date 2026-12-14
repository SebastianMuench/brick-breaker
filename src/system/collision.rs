use crate::draw::particles::{Effects, Wall};
use macroquad::prelude::*;

use crate::{
    BLOCKS_H, BLOCKS_W, PADDLE_MOVE_DELTA, WORLD_H, WORLD_W,
    entities::{
        Ball, BallEffect, Block, BlockCoordinates, FallingPowerUp, PowerUp, Rect as EntityRect,
    },
    game::{Game, GameEntities},
};

const PADDLE_ENGLISH_STRENGTH: f32 = 0.45;
const MAX_HORIZONTAL_BOUNCE_RATIO: f32 = 0.85;
const PADDLE_STILL_EPSILON: f32 = 0.01;
const BEER_FOUNTAIN_PUSH_SPEED: f32 = WORLD_H * 0.003;

pub fn handle_block_collision(entities: &mut GameEntities, beamer: bool) {
    // Resolve every real bounce before a projection can remove its target.
    let mut projected_hits = Vec::new();
    for ball in &mut entities.balls {
        let previous = std::mem::take(&mut ball.projection_contacts);
        if ball.is_held() {
            continue;
        }
        let fire = matches!(ball.ball_effect, BallEffect::Fire { .. });

        // Sample before bounce correction pushes the ball clear of the row.
        if beamer && let Some(x) = ball.projection_x() {
            for (j, row) in entities.blocks.iter().enumerate() {
                for (i, block) in row.iter().enumerate() {
                    if block.hits_left == 0
                        || !block_collides(x, ball.y, ball.radius, &calculate_block_rect(i, j))
                    {
                        continue;
                    }
                    let bit = 1 << i;
                    ball.projection_contacts[j] |= bit;
                    if previous[j] & bit == 0 || fire {
                        projected_hits.push((i, j, fire));
                    }
                }
            }
        }

        'rows: for (j, row) in entities.blocks.iter_mut().enumerate() {
            for (i, block) in row.iter_mut().enumerate() {
                if block.hits_left == 0 {
                    continue;
                }
                let rect = calculate_block_rect(i, j);
                if block_collides(ball.x, ball.y, ball.radius, &rect) {
                    hit_block(
                        block,
                        rect,
                        fire,
                        &mut entities.effects,
                        &mut entities.falling_power_ups,
                    );
                    if !fire {
                        bounce_off_block(ball, rect);
                        break 'rows;
                    }
                }
            }
        }
    }

    for (i, j, fire) in projected_hits {
        let block = &mut entities.blocks[j][i];
        if block.hits_left > 0 {
            hit_block(
                block,
                calculate_block_rect(i, j),
                fire,
                &mut entities.effects,
                &mut entities.falling_power_ups,
            );
        }
    }
}

pub fn update_lava_lamp(entities: &mut GameEntities, dt: f32, fountain: bool) {
    use crate::lava_lamp::RADIUS;
    let paddle = entities.player.active_hitbox(fountain);
    entities.lava_lamp.advance(dt, paddle, |pos| {
        if pos.y - RADIUS >= WORLD_H / 2. {
            return false;
        }
        for (j, row) in entities.blocks.iter_mut().enumerate().rev() {
            for (i, block) in row.iter_mut().enumerate() {
                let rect = calculate_block_rect(i, j);
                if block.hits_left > 0 && block_collides(pos.x, pos.y, RADIUS, &rect) {
                    hit_block(
                        block,
                        rect,
                        false,
                        &mut entities.effects,
                        &mut entities.falling_power_ups,
                    );
                    entities.effects.lava_splash(pos);
                    return true;
                }
            }
        }
        false
    });
}

pub fn kraken_hit(entities: &mut GameEntities, row: usize, column: usize) {
    let block = &mut entities.blocks[row][column];
    if block.hits_left > 0 {
        hit_block(
            block,
            calculate_block_rect(column, row),
            true,
            &mut entities.effects,
            &mut entities.falling_power_ups,
        );
    }
}

fn hit_block(
    block: &mut Block,
    rect: BlockCoordinates,
    fire: bool,
    effects: &mut Effects,
    drops: &mut Vec<FallingPowerUp>,
) {
    effects.hit(rect, block.hits_left, fire);
    block.hits_left = if fire { 0 } else { block.hits_left - 1 };
    if block.hits_left == 0 {
        spawn_falling_power_up(drops, rect, block.power_up.take());
    }
}

fn bounce_off_block(ball: &mut Ball, block_rect: BlockCoordinates) {
    let closest_x = ball.x.clamp(block_rect.x, block_rect.x + block_rect.width);
    let closest_y = ball.y.clamp(block_rect.y, block_rect.y + block_rect.height);
    let overlap_x = ball.radius - (ball.x - closest_x).abs();
    let overlap_y = ball.radius - (ball.y - closest_y).abs();

    if overlap_x < overlap_y {
        ball.velocity_x = -ball.velocity_x;
        if ball.x < closest_x {
            ball.x = block_rect.x - ball.radius;
        } else {
            ball.x = block_rect.x + block_rect.width + ball.radius;
        }
    } else {
        ball.velocity_y = -ball.velocity_y;
        if ball.y < closest_y {
            ball.y = block_rect.y - ball.radius;
        } else {
            ball.y = block_rect.y + block_rect.height + ball.radius;
        }
    }
}

fn spawn_falling_power_up(
    falling_power_ups: &mut Vec<FallingPowerUp>,
    block_rect: BlockCoordinates,
    power_up: Option<PowerUp>,
) {
    let Some(power_up) = power_up else {
        return;
    };

    let center_x = block_rect.x + block_rect.width / 2.0;
    let center_y = block_rect.y + block_rect.height / 2.0;
    let velocity_y = WORLD_H * 0.002;

    let falling_power_up = match power_up {
        PowerUp::ExtraBall => FallingPowerUp {
            x: center_x,
            y: center_y,
            width: block_rect.width * 0.8,
            height: block_rect.height * 1.4,
            power_up,
            velocity_y,
        },
        PowerUp::PaddleExpand
        | PowerUp::RainbowMode
        | PowerUp::FireBall
        | PowerUp::StickyPaddle => FallingPowerUp {
            x: center_x,
            y: center_y,
            width: block_rect.width,
            height: block_rect.height * 2.4,
            power_up,
            velocity_y,
        },
        PowerUp::Beamer => FallingPowerUp {
            x: center_x - 24.,
            y: center_y - 15.,
            width: 48.,
            height: 30.,
            power_up,
            velocity_y,
        },
        PowerUp::Pool => FallingPowerUp {
            x: center_x - 27.,
            y: center_y - 12.,
            width: 54.,
            height: 24.,
            power_up,
            velocity_y,
        },
        PowerUp::VerraeterAnBord => FallingPowerUp {
            x: center_x - 17.,
            y: center_y - 24.,
            width: 34.,
            height: 48.,
            power_up,
            velocity_y,
        },
        PowerUp::LavaLamp => FallingPowerUp {
            x: center_x - 12.,
            y: center_y - 32.,
            width: 24.,
            height: 64.,
            power_up,
            velocity_y,
        },
        PowerUp::PartyBox => FallingPowerUp {
            x: center_x - 14.,
            y: center_y - 28.,
            width: 28.,
            height: 56.,
            power_up,
            velocity_y,
        },
        PowerUp::BeerFountain | PowerUp::Grill | PowerUp::Cowbell | PowerUp::Kenner => {
            let size = block_rect.width * 0.8;
            FallingPowerUp {
                x: center_x - size / 2.0,
                y: center_y - size / 2.0,
                width: size,
                height: size,
                power_up,
                velocity_y,
            }
        }
    };

    falling_power_ups.push(falling_power_up);
}

pub fn calculate_block_rect(i: usize, j: usize) -> BlockCoordinates {
    let block_width = WORLD_W / BLOCKS_W as f32;
    let block_height = WORLD_H / (2.0 * BLOCKS_H as f32);
    BlockCoordinates {
        x: i as f32 * block_width,
        y: j as f32 * block_height,
        width: block_width,
        height: block_height,
    }
}

fn block_collides(x: f32, y: f32, radius: f32, block: &BlockCoordinates) -> bool {
    x + radius > block.x
        && x - radius < block.x + block.width
        && y + radius > block.y
        && y - radius < block.y + block.height
}

pub fn handle_site_collision(game: &mut Game) {
    for ball in game.entities.balls.iter_mut() {
        if ball.is_held() {
            continue;
        }

        if ball.x - ball.radius <= 0.0 {
            game.entities.effects.wall(Wall::Left);
            ball.velocity_x = ball.velocity_x.abs();
            ball.x = ball.radius;
        } else if ball.x + ball.radius >= WORLD_W {
            game.entities.effects.wall(Wall::Right);
            ball.velocity_x = -ball.velocity_x.abs();
            ball.x = WORLD_W - ball.radius;
        }
    }
}

pub fn handle_top_collision(game: &mut Game) {
    for ball in game.entities.balls.iter_mut() {
        if ball.is_held() {
            continue;
        }

        if ball.y - ball.radius <= 0.0 {
            game.entities.effects.wall(Wall::Top);
            ball.velocity_y = ball.velocity_y.abs();
            ball.y = ball.radius;
        }
    }
}

fn calculate_paddle_bounce_velocity(
    ball_velocity_x: f32,
    ball_velocity_y: f32,
    paddle_velocity_x: f32,
) -> (f32, f32) {
    if paddle_velocity_x.abs() < PADDLE_STILL_EPSILON {
        return (ball_velocity_x, -ball_velocity_y);
    }

    let speed = ball_velocity_x.hypot(ball_velocity_y);
    if speed == 0.0 {
        return (0.0, 0.0);
    }

    let paddle_motion = (paddle_velocity_x / PADDLE_MOVE_DELTA).clamp(-1.0, 1.0);
    let max_horizontal_velocity = speed * MAX_HORIZONTAL_BOUNCE_RATIO;
    let new_velocity_x = (ball_velocity_x + paddle_motion * speed * PADDLE_ENGLISH_STRENGTH)
        .clamp(-max_horizontal_velocity, max_horizontal_velocity);
    let new_velocity_y = -((speed * speed - new_velocity_x * new_velocity_x)
        .max(0.0)
        .sqrt());

    (new_velocity_x, new_velocity_y)
}

fn handle_ball_paddle_collision(
    ball: &mut Ball,
    paddle_hitbox: EntityRect,
    paddle_velocity_x: f32,
    sticky_active: bool,
) -> bool {
    if ball.is_held() {
        return false;
    }

    if ball.y + ball.radius >= paddle_hitbox.y
        && ball.y - ball.radius <= paddle_hitbox.y + paddle_hitbox.height
        && ball.x >= paddle_hitbox.x
        && ball.x <= paddle_hitbox.x + paddle_hitbox.width
        && ball.velocity_y > 0.0
    {
        if sticky_active {
            ball.hold_on_paddle(paddle_hitbox);
        } else {
            (ball.velocity_x, ball.velocity_y) = calculate_paddle_bounce_velocity(
                ball.velocity_x,
                ball.velocity_y,
                paddle_velocity_x,
            );
            ball.y = paddle_hitbox.y - ball.radius;
        }

        return true;
    }

    false
}

pub fn handle_paddle_collision(game: &mut Game) {
    let paddle_hitbox = game
        .entities
        .player
        .active_hitbox(game.timers.beer_fountain_end_time > 0.0);
    let paddle_velocity_x = game.entities.player.velocity_x;
    let sticky_active = game.entities.player.has_sticky_effect();

    for ball in game.entities.balls.iter_mut() {
        if handle_ball_paddle_collision(ball, paddle_hitbox, paddle_velocity_x, sticky_active) {
            game.entities.effects.paddle(vec2(ball.x, paddle_hitbox.y));
        }
    }
}

pub fn handle_beer_fountain_collision(game: &mut Game) {
    if game.timers.beer_fountain_end_time <= 0.0 {
        return;
    }

    let fountain_hitbox = game.entities.player.beer_fountain_hitbox();

    for ball in game.entities.balls.iter_mut() {
        if ball.is_held() {
            continue;
        }

        push_ball_from_beer_fountain(ball, &fountain_hitbox);
    }
}

fn push_ball_from_beer_fountain(ball: &mut Ball, fountain_hitbox: &EntityRect) -> bool {
    if ball.is_held() || !ball_overlaps_rect(ball, fountain_hitbox) {
        return false;
    }

    ball.velocity_y = ball.velocity_y.min(-BEER_FOUNTAIN_PUSH_SPEED);
    true
}

fn ball_overlaps_rect(ball: &Ball, rect: &EntityRect) -> bool {
    let closest_x = ball.x.clamp(rect.x, rect.x + rect.width);
    let closest_y = ball.y.clamp(rect.y, rect.y + rect.height);
    let distance_x = ball.x - closest_x;
    let distance_y = ball.y - closest_y;

    distance_x * distance_x + distance_y * distance_y <= ball.radius * ball.radius
}

pub fn release_sticky_balls(game: &mut Game) {
    let paddle_velocity_x = game.entities.player.velocity_x;

    for ball in game.entities.balls.iter_mut() {
        release_sticky_ball(ball, paddle_velocity_x);
    }
}

fn release_sticky_ball(ball: &mut Ball, paddle_velocity_x: f32) -> bool {
    if let Some((release_velocity_x, release_velocity_y)) = ball.release_from_paddle() {
        (ball.velocity_x, ball.velocity_y) = calculate_paddle_bounce_velocity(
            release_velocity_x,
            release_velocity_y,
            paddle_velocity_x,
        );

        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 0.0001;

    fn assert_approx_eq(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < EPSILON,
            "expected {actual} to be close to {expected}",
        );
    }

    fn speed(velocity_x: f32, velocity_y: f32) -> f32 {
        velocity_x.hypot(velocity_y)
    }

    fn ball_at(x: f32, y: f32, velocity_x: f32, velocity_y: f32) -> Ball {
        Ball {
            x,
            y,
            prev_x: x,
            prev_y: y,
            radius: 5.0,
            velocity_x,
            velocity_y,
            ball_effect: BallEffect::Normal,
            slow_remaining: 0.,
            projection_contacts: Default::default(),
            held_by_paddle: None,
        }
    }

    fn reinforced_board() -> GameEntities {
        use crate::entities::Block;
        let mut entities = GameEntities::new(0, 0, &[]);
        entities.blocks = [[Block::new(0, 0, &[]); BLOCKS_W]; BLOCKS_H];
        entities.blocks[0][0] = Block {
            hits_left: 3,
            power_up: Some(PowerUp::Grill),
        };
        entities
    }

    #[test]
    fn each_bounce_removes_one_hit_and_only_the_last_drops_an_item() {
        let mut entities = reinforced_board();
        for remaining in [2, 1, 0] {
            entities.balls[0] = ball_at(25., 29., 0., -1.);
            handle_block_collision(&mut entities, false);
            assert_eq!(entities.balls[0].velocity_y, 1.);
            // A ball sitting flush against the brick must not hit it again.
            handle_block_collision(&mut entities, false);
            assert_eq!(entities.blocks[0][0].hits_left, remaining);
            assert_eq!(
                entities.falling_power_ups.len(),
                usize::from(remaining == 0)
            );
        }
    }

    #[test]
    fn simultaneous_balls_each_damage_the_brick() {
        let mut entities = reinforced_board();
        entities.balls = vec![ball_at(15., 29., 0., -1.), ball_at(35., 29., 0., -1.)];
        handle_block_collision(&mut entities, false);
        assert_eq!(entities.blocks[0][0].hits_left, 1);
        assert!(entities.balls.iter().all(|b| b.velocity_y > 0.));
    }

    #[test]
    fn fire_pierces_adjacent_reinforced_bricks() {
        let mut entities = reinforced_board();
        entities.blocks[0][1] = entities.blocks[0][0];
        let mut ball = ball_at(50., 29., 0., -1.);
        ball.ball_effect = BallEffect::Fire {
            expires_at: 20.,
            animation: crate::entities::Animation::new(4, 0.1),
        };
        entities.balls[0] = ball;
        handle_block_collision(&mut entities, false);
        assert_eq!(entities.blocks[0][0].hits_left, 0);
        assert_eq!(entities.blocks[0][1].hits_left, 0);
        assert_eq!(entities.balls[0].velocity_y, -1.);
        assert_eq!(entities.falling_power_ups.len(), 2);
    }

    #[test]
    fn projection_hits_once_per_contact_without_bouncing() {
        let mut game = reinforced_board();
        game.balls[0] = ball_at(WORLD_W - 25., 29., 1., -2.);
        handle_block_collision(&mut game, false);
        assert_eq!(game.blocks[0][0].hits_left, 3);
        for remaining in [2, 1, 0] {
            handle_block_collision(&mut game, true);
            handle_block_collision(&mut game, true);
            assert_eq!(game.blocks[0][0].hits_left, remaining);
            let ball = &mut game.balls[0];
            assert_eq!((ball.velocity_x, ball.velocity_y), (1., -2.));
            assert_eq!((ball.x, ball.y), (WORLD_W - 25., 29.));
            ball.y = 31.;
            handle_block_collision(&mut game, true);
            game.balls[0].y = 29.;
        }
        assert_eq!(game.falling_power_ups.len(), 1);
        assert!(matches!(game.falling_power_ups[0].power_up, PowerUp::Grill));
    }

    #[test]
    fn projection_cannot_preempt_another_balls_bounce() {
        let mut game = reinforced_board();
        game.blocks[0][0].hits_left = 1;
        game.balls = vec![
            ball_at(WORLD_W - 25., 29., 0., -1.),
            ball_at(25., 29., 0., -1.),
        ];
        handle_block_collision(&mut game, true);
        assert_eq!(game.balls[0].velocity_y, -1.);
        assert_eq!(game.balls[1].velocity_y, 1.);
        assert_eq!(game.falling_power_ups.len(), 1);
    }

    #[test]
    fn mirror_uses_position_before_real_bounce() {
        let mut game = reinforced_board();
        game.blocks[0][BLOCKS_W - 1] = game.blocks[0][0];
        game.balls[0] = ball_at(25., 29., 0., -1.);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 2);
        assert_eq!(game.blocks[0][BLOCKS_W - 1].hits_left, 2);
        assert_eq!(game.balls[0].velocity_y, 1.);
    }

    #[test]
    fn contacts_follow_each_ball_through_loss_hold_and_release() {
        let mut game = reinforced_board();
        game.balls = vec![ball_at(WORLD_W - 25., 29., 0., -1.); 2];
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 1);
        game.balls.remove(0);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 1);
        game.balls[0].hold_on_paddle(EntityRect {
            x: WORLD_W - 50.,
            y: 34.,
            width: 50.,
            height: 10.,
        });
        assert!(game.balls[0].projection_x().is_none());
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 1);
        release_sticky_ball(&mut game.balls[0], 0.);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 0);
    }

    #[test]
    fn projected_fire_burns_through_both_bricks_during_contact() {
        let mut game = reinforced_board();
        game.blocks[0][1] = game.blocks[0][0];
        game.balls[0] = ball_at(WORLD_W - 50., 29., 0., -1.);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][1].hits_left, 2);
        game.balls[0].ball_effect = BallEffect::Fire {
            expires_at: 20.,
            animation: crate::entities::Animation::new(4, 0.1),
        };
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 0);
        assert_eq!(game.blocks[0][1].hits_left, 0);
        assert_eq!(game.falling_power_ups.len(), 2);
        assert_eq!(game.balls[0].velocity_y, -1.);
    }

    #[test]
    fn still_paddle_keeps_existing_bounce_behavior() {
        let (velocity_x, velocity_y) = calculate_paddle_bounce_velocity(0.2, 0.6, 0.0);
        assert_approx_eq(velocity_x, 0.2);
        assert_approx_eq(velocity_y, -0.6);
    }

    #[test]
    fn moving_right_adds_rightward_ball_velocity() {
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.0, 1.0, PADDLE_MOVE_DELTA);
        assert!(velocity_x > 0.0);
        assert!(velocity_y < 0.0);
    }

    #[test]
    fn moving_left_adds_leftward_ball_velocity() {
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.2, 1.0, -PADDLE_MOVE_DELTA);
        assert!(velocity_x < 0.2);
        assert!(velocity_y < 0.0);
    }

    #[test]
    fn moving_paddle_preserves_total_ball_speed() {
        let before = speed(0.3, 0.8);
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.3, 0.8, PADDLE_MOVE_DELTA);
        assert_approx_eq(velocity_x.hypot(velocity_y), before);
    }

    #[test]
    fn horizontal_velocity_is_clamped() {
        let speed = speed(0.8, 0.6);
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.8, 0.6, PADDLE_MOVE_DELTA);
        assert_approx_eq(velocity_x, speed * MAX_HORIZONTAL_BOUNCE_RATIO);
        assert!(velocity_y < 0.0);
    }

    #[test]
    fn normal_paddle_collision_keeps_existing_bounce_behavior() {
        let paddle_hitbox = EntityRect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 10.0,
        };
        let mut ball = ball_at(120.0, 196.0, 0.2, 0.6);

        assert!(handle_ball_paddle_collision(
            &mut ball,
            paddle_hitbox,
            0.0,
            false
        ));
        assert!(!ball.is_held());
        assert_approx_eq(ball.velocity_x, 0.2);
        assert_approx_eq(ball.velocity_y, -0.6);
        assert_approx_eq(ball.y, paddle_hitbox.y - ball.radius);
    }

    #[test]
    fn sticky_paddle_collision_holds_downward_ball() {
        let paddle_hitbox = EntityRect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 10.0,
        };
        let mut ball = ball_at(120.0, 196.0, 0.2, 0.6);

        assert!(handle_ball_paddle_collision(
            &mut ball,
            paddle_hitbox,
            0.0,
            true
        ));

        let held = ball.held_by_paddle.unwrap();
        assert_approx_eq(held.paddle_offset_x, -5.0);
        assert_approx_eq(held.release_velocity_x, 0.2);
        assert_approx_eq(held.release_velocity_y, 0.6);
        assert_approx_eq(ball.velocity_x, 0.0);
        assert_approx_eq(ball.velocity_y, 0.0);
        assert_approx_eq(ball.y, paddle_hitbox.y - ball.radius);
    }

    #[test]
    fn sticky_release_launches_held_ball_upward() {
        let paddle_hitbox = EntityRect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 10.0,
        };
        let mut ball = ball_at(120.0, 196.0, 0.2, 0.6);
        ball.hold_on_paddle(paddle_hitbox);

        assert!(release_sticky_ball(&mut ball, 0.0));
        assert!(!ball.is_held());
        assert_approx_eq(ball.velocity_x, 0.2);
        assert_approx_eq(ball.velocity_y, -0.6);
    }

    #[test]
    fn beer_fountain_pushes_overlapping_ball_upward() {
        let hitbox = EntityRect {
            x: 100.0,
            y: 100.0,
            width: 30.0,
            height: 80.0,
        };
        let mut ball = ball_at(115.0, 170.0, 0.4, 0.8);

        assert!(push_ball_from_beer_fountain(&mut ball, &hitbox));
        assert_approx_eq(ball.velocity_x, 0.4);
        assert_approx_eq(ball.velocity_y, -BEER_FOUNTAIN_PUSH_SPEED);
    }

    #[test]
    fn beer_fountain_ignores_non_overlapping_ball() {
        let hitbox = EntityRect {
            x: 100.0,
            y: 100.0,
            width: 30.0,
            height: 80.0,
        };
        let mut ball = ball_at(180.0, 170.0, 0.4, 0.8);

        assert!(!push_ball_from_beer_fountain(&mut ball, &hitbox));
        assert_approx_eq(ball.velocity_x, 0.4);
        assert_approx_eq(ball.velocity_y, 0.8);
    }

    #[test]
    fn beer_fountain_does_not_slow_fast_upward_ball() {
        let hitbox = EntityRect {
            x: 100.0,
            y: 100.0,
            width: 30.0,
            height: 80.0,
        };
        let mut ball = ball_at(115.0, 170.0, 0.4, -BEER_FOUNTAIN_PUSH_SPEED * 2.0);

        assert!(push_ball_from_beer_fountain(&mut ball, &hitbox));
        assert_approx_eq(ball.velocity_y, -BEER_FOUNTAIN_PUSH_SPEED * 2.0);
    }

    #[test]
    fn beer_fountain_hitbox_is_centered_on_paddle() {
        let paddle = crate::entities::Paddle {
            x: 80.0,
            y: 450.0,
            width: 100.0,
            height: 25.0,
            base_width: 100.0,
            base_height: 25.0,
            velocity_x: 0.0,
            paddle_effects: vec![],
        };
        let hitbox = paddle.beer_fountain_hitbox();
        let paddle_center_x = paddle.x + paddle.width / 2.0;
        let hitbox_center_x = hitbox.x + hitbox.width / 2.0;

        assert_approx_eq(hitbox_center_x, paddle_center_x);
    }
}
