use macroquad::prelude::*;

use crate::{
    WORLD_H,
    entities::{
        BEER_FOUNTAIN_DURATION_SECONDS, Ball, BallEffect, FallingPowerUp, GRILL_DURATION_SECONDS,
        PaddleEffect, PowerUp, Rect as EntityRect,
    },
    game::GameEntities,
    minigames::Minigame,
    settings::GameSettings,
};

use super::{
    partybox::PartyBox,
    pool::Pool,
    toast::{DURATION, Toast},
};

#[derive(Clone, Default)]
pub struct ActiveEffects {
    pub rainbow_mode_end_time: f64,
    pub beer_fountain_end_time: f64,
    pub grill_end_time: f64,
    pub kenner: Option<crate::power_ups::kenner::Kenner>,
    pub toast: Option<Toast>,
    pub pool: Option<Pool>,
    pub beamer_remaining: f32,
    pub partybox: Option<PartyBox>,
}

impl ActiveEffects {
    pub fn before_input(&mut self, dt: f32) {
        if let Some(effect) = &mut self.kenner
            && effect.advance(dt)
        {
            self.kenner = None;
        }
    }

    pub fn after_movement(&mut self, balls: &mut [Ball], step: f32, dt: f32) {
        if let Some(partybox) = &mut self.partybox {
            partybox.advance(step, balls);
            if partybox.finished() {
                self.partybox = None;
            }
        }
        if let Some(toast) = &mut self.toast {
            toast.advance(dt, balls);
            if toast.elapsed >= DURATION {
                self.toast = None;
            }
        }
        if let Some(pool) = &mut self.pool {
            pool.advance(dt, balls);
            if pool.finished() {
                self.pool = None;
            }
        }
    }

    pub fn collect(
        &mut self,
        entities: &mut GameEntities,
        settings: &GameSettings,
        now: f64,
        fire_ball_effect_frame_count: usize,
    ) -> Option<Minigame> {
        let paddle_hitbox = entities
            .player
            .active_hitbox(self.beer_fountain_end_time > 0.0);

        let mut collected_power_ups = Vec::new();

        entities.falling_power_ups.retain(|power_up| {
            if power_up_collides_with_paddle(power_up, paddle_hitbox) {
                entities
                    .effects
                    .pickup(vec2(power_up.x + power_up.width / 2., paddle_hitbox.y));
                collected_power_ups.push(power_up.power_up);
                false
            } else {
                power_up.y <= WORLD_H
            }
        });

        let mut session = None;
        for power_up in collected_power_ups {
            // Apply ordinary pickups even when several boxes land in the same frame.
            let request = self.activate(
                entities,
                settings,
                now,
                power_up,
                fire_ball_effect_frame_count,
            );
            session = session.or(request);
        }
        session
    }

    fn activate(
        &mut self,
        entities: &mut GameEntities,
        settings: &GameSettings,
        now: f64,
        power_up: PowerUp,
        fire_ball_effect_frame_count: usize,
    ) -> Option<Minigame> {
        match power_up {
            PowerUp::VerraeterAnBord => return Some(Minigame::pirates()),
            PowerUp::ExtraBall => entities.balls.push(Ball::new()),
            PowerUp::PaddleExpand => {
                entities.player.paddle_effects.push(PaddleEffect::Expanded {
                    expires_at: now + 30.0,
                });
            }
            PowerUp::RainbowMode => {
                self.rainbow_mode_end_time = now + 30.0;
            }
            PowerUp::FireBall => {
                super::heroes::ignite(&mut entities.balls, now + 5., fire_ball_effect_frame_count)
            }
            PowerUp::ElDorado => {
                return Some(Minigame::Expedition(
                    crate::minigames::expedition::Challenge::new(),
                ));
            }
            PowerUp::BeerFountain => {
                self.beer_fountain_end_time = now + BEER_FOUNTAIN_DURATION_SECONDS;
            }
            PowerUp::StickyPaddle => {
                entities.player.paddle_effects.push(PaddleEffect::Sticky {
                    expires_at: now + 30.0,
                });
            }
            PowerUp::LavaLamp => entities.lava_lamp.collect(
                entities
                    .player
                    .active_hitbox(self.beer_fountain_end_time > 0.),
            ),
            PowerUp::Kenner => self.kenner = Some(Default::default()),
            PowerUp::Beamer => self.beamer_remaining = 12.,
            PowerUp::Pool => self.pool.get_or_insert_default().refresh(),
            PowerUp::PartyBox => self.partybox = Some(Default::default()),
            PowerUp::Cowbell => self.toast = Some(Default::default()),
            PowerUp::Grill => {
                self.grill_end_time = now + GRILL_DURATION_SECONDS;
                entities.recalculate_power_ups(10, &settings.enabled_items);
            }
        }
        None
    }

    pub fn before_movement(
        &mut self,
        entities: &mut GameEntities,
        settings: &GameSettings,
        now: f64,
        dt: f32,
    ) {
        self.beamer_remaining = (self.beamer_remaining - dt).max(0.);
        entities.player.update_paddle_effects(now);
        if now > self.rainbow_mode_end_time {
            self.rainbow_mode_end_time = 0.0;
        }

        if now > self.beer_fountain_end_time {
            self.beer_fountain_end_time = 0.0;
        }

        if self.grill_end_time > 0.0 && now > self.grill_end_time {
            self.grill_end_time = 0.0;
            entities.recalculate_power_ups(
                settings.item_frequency.drop_chance(),
                &settings.enabled_items,
            );
        }

        for ball in entities.balls.iter_mut() {
            match &mut ball.ball_effect {
                BallEffect::Normal => {}
                BallEffect::Fire {
                    expires_at,
                    animation,
                } => {
                    if now > *expires_at {
                        ball.ball_effect = BallEffect::Normal;
                    } else {
                        animation.update(dt);
                    }
                }
            }
        }
    }
}

fn power_up_collides_with_paddle(power_up: &FallingPowerUp, paddle_hitbox: EntityRect) -> bool {
    power_up.y + power_up.height >= paddle_hitbox.y
        && power_up.y <= paddle_hitbox.y + paddle_hitbox.height
        && power_up.x + power_up.width >= paddle_hitbox.x
        && power_up.x <= paddle_hitbox.x + paddle_hitbox.width
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_boxes_allow_other_items_to_apply_in_order() {
        for expedition_first in [true, false] {
            let (first, last) = if expedition_first {
                (PowerUp::ElDorado, PowerUp::VerraeterAnBord)
            } else {
                (PowerUp::VerraeterAnBord, PowerUp::ElDorado)
            };
            let mut entities = GameEntities::new(0, 0, &[]);
            let mut active = ActiveEffects::default();
            let hitbox = entities.player.hitbox();
            for power_up in [first, PowerUp::ExtraBall, PowerUp::FireBall, last] {
                let (width, height) = power_up.info().size;
                entities.falling_power_ups.push(FallingPowerUp {
                    x: hitbox.x,
                    y: hitbox.y,
                    width,
                    height,
                    power_up,
                    velocity_y: 1.,
                });
            }
            let settings = GameSettings::default();
            assert!(matches!(
                (
                    expedition_first,
                    active.collect(&mut entities, &settings, 2., 5)
                ),
                (false, Some(Minigame::Pirates(_))) | (true, Some(Minigame::Expedition(_)))
            ));
            assert_eq!(entities.balls.len(), 2);
            assert!(
                entities
                    .balls
                    .iter()
                    .all(|b| matches!(b.ball_effect, BallEffect::Fire { expires_at: 7., .. }))
            );
            assert!(active.collect(&mut entities, &settings, 2., 5).is_none());
            active.before_movement(&mut entities, &settings, 7.1, 0.1);
            assert!(
                entities
                    .balls
                    .iter()
                    .all(|b| matches!(b.ball_effect, BallEffect::Normal))
            );
        }
    }

    #[test]
    fn kenner_skips_an_unreachable_drop_and_catches_the_next_one() {
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut active = ActiveEffects {
            kenner: Some(Default::default()),
            ..Default::default()
        };
        let settings = GameSettings::default();
        let paddle = entities.player.hitbox();
        entities.balls[0].x = 30.;
        entities.balls[0].velocity_y = 1.;
        entities.balls[0].velocity_x = 0.;
        let item = FallingPowerUp {
            x: 420.,
            y: paddle.y - 60.,
            width: 20.,
            height: 20.,
            velocity_y: 1.,
            power_up: PowerUp::ExtraBall,
        };
        entities.falling_power_ups.extend([
            FallingPowerUp {
                x: 0.,
                y: paddle.y + paddle.height - 1.,
                ..item
            },
            item,
        ]);
        for _ in 0..40 {
            crate::power_ups::kenner::steer(
                &mut entities.player,
                &entities.balls,
                &entities.falling_power_ups,
                false,
            );
            for drop in &mut entities.falling_power_ups {
                drop.y += drop.velocity_y;
            }
            active.collect(&mut entities, &settings, 0., 5);
        }
        assert_eq!(entities.balls.len(), 2);
        assert!(entities.player.x > paddle.x);
    }

    #[test]
    fn beamer_refreshes_and_expires() {
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut active = ActiveEffects::default();
        let settings = GameSettings::default();
        for now in [0., 5.] {
            active.activate(&mut entities, &settings, now, PowerUp::Beamer, 5);
            active.before_movement(&mut entities, &settings, now + 5., 5.);
            assert_eq!(active.beamer_remaining, 7.);
        }
        active.before_movement(&mut entities, &settings, 18., 8.);
        assert_eq!(active.beamer_remaining, 0.);
    }
}
