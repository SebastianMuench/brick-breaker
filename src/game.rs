use crate::{
    PADDLE_MOVE_DELTA, SPEED_MULTIPLYER,
    draw::{
        self, draw_game, draw_item_overview, draw_menu, draw_pause, draw_settings, set_game_camera,
    },
    entities::{Ball, Block, FallingPowerUp, Paddle, PowerUp},
    levels::{Board, LEVEL_COUNT, new_board},
    menu::{MenuOption, PauseAction, ResultAction, UiState},
    minigames::Minigame,
    power_ups::{ActiveEffects, PickupTextures},
    settings::{GameSettings, SettingOption},
    state::GameState::{self, Menu},
    system::*,
};

use macroquad::{
    camera::set_default_camera,
    input::{
        KeyCode, MouseButton, TouchPhase, is_key_down, is_key_pressed, is_mouse_button_down,
        is_mouse_button_pressed, is_mouse_button_released, mouse_position, touches,
    },
    math::Vec2,
    texture::{Texture2D, load_texture},
    time::get_frame_time,
};

#[derive(Clone)]
pub struct GameEntities {
    pub heroes: crate::power_ups::heroes::HeroEffects,
    pub lava_lamp: crate::power_ups::lava_lamp::LavaLamp,
    pub effects: draw::particles::Effects,
    pub player: Paddle,
    pub balls: Vec<Ball>,
    pub blocks: Board,
    pub level: usize,
    pub falling_power_ups: Vec<FallingPowerUp>,
}

impl GameEntities {
    pub fn new(level: usize, drop_chance: u32, items: &[PowerUp]) -> Self {
        GameEntities {
            heroes: crate::power_ups::heroes::HeroEffects::new(items),
            lava_lamp: Default::default(),
            effects: Default::default(),
            player: Paddle::new(),
            balls: vec![Ball::new()],
            blocks: new_board(level, drop_chance, items),
            level,
            falling_power_ups: Vec::new(),
        }
    }

    pub fn recalculate_power_ups(&mut self, drop_chance: u32, items: &[PowerUp]) {
        for block in self.blocks.iter_mut().flatten().filter(|b| b.hits_left > 0) {
            block.power_up = Block::get_random_power_up(drop_chance, items);
        }
    }

    fn round_state(&self) -> GameState {
        if self.balls.is_empty() {
            GameState::GameOver
        } else if self.blocks.iter().flatten().any(|b| b.hits_left > 0) {
            GameState::Playing
        } else if self.level + 1 < LEVEL_COUNT {
            GameState::LevelCleared
        } else {
            GameState::GameWon
        }
    }
}

#[derive(Clone)]
pub struct GameTextures {
    pub portraits: Texture2D,
    pub pirates: draw::pirates::Art,
    pub rooms: draw::background::Rooms,
    pub paddle: Texture2D,
    pub block: Texture2D,
    pub ball: Texture2D,
    pickups: PickupTextures,
    pub fire_ball_effects: Vec<Texture2D>,
    pub upright_beer_bottle: Texture2D,
    pub kenner_puppet: Texture2D,
    pub toast_sheet: Texture2D,
    pub charcoal_block_sheet: Texture2D,
}

impl GameTextures {
    pub async fn load() -> Self {
        let portraits = load_texture("assets/expedition-heroes.png").await.unwrap();
        portraits.set_filter(macroquad::texture::FilterMode::Nearest);
        let pirates = draw::pirates::Art::load().await;
        let kenner_puppet = load_texture("assets/kenner-puppet.png").await.unwrap();
        kenner_puppet.set_filter(macroquad::texture::FilterMode::Nearest);
        Self {
            portraits,
            pickups: PickupTextures::load(&pirates.box_art).await,
            pirates,
            rooms: draw::background::Rooms::load().await,
            paddle: load_texture("assets/yachter.png").await.unwrap(),
            block: load_texture("assets/block.png").await.unwrap(),
            ball: load_texture("assets/bottle-cap.png").await.unwrap(),
            fire_ball_effects: vec![
                load_texture("assets/fireball-beercap-0.png").await.unwrap(),
                load_texture("assets/fireball-beercap-1.png").await.unwrap(),
                load_texture("assets/fireball-beercap-2.png").await.unwrap(),
                load_texture("assets/fireball-beercap-3.png").await.unwrap(),
                load_texture("assets/fireball-beercap-4.png").await.unwrap(),
            ],
            upright_beer_bottle: load_texture("assets/yachter-upright.png").await.unwrap(),
            toast_sheet: load_texture("assets/yachter-toast.png").await.unwrap(),
            kenner_puppet,
            charcoal_block_sheet: load_texture("assets/charcoal-block-sheet.png")
                .await
                .unwrap(),
        }
    }

    pub fn power_up(&self, power_up: PowerUp) -> &Texture2D {
        self.pickups.get(power_up)
    }
}

#[derive(Clone)]
pub struct GameTimers {
    // Level clock advances only during live play.
    pub now: f64,
    pub next_speed_increase_time: f64,
}

impl GameTimers {
    fn new() -> Self {
        GameTimers {
            now: 0.,
            next_speed_increase_time: 10.0,
        }
    }
}

#[derive(Clone)]
pub struct Game {
    pub entities: GameEntities,
    pub textures: GameTextures,
    pub state: GameState,
    pub ui: UiState,
    pub timers: GameTimers,
    pub active: ActiveEffects,
    pub settings: GameSettings,
    dragging: bool,
    pointer_controls: bool,
}

impl Game {
    pub fn new(textures: GameTextures) -> Self {
        let settings = GameSettings::default();

        Game {
            entities: GameEntities::new(
                0,
                settings.item_frequency.drop_chance(),
                &settings.enabled_items,
            ),
            textures,
            state: Menu,
            ui: UiState::default(),
            timers: GameTimers::new(),
            active: ActiveEffects::default(),
            settings,
            dragging: false,
            pointer_controls: false,
        }
    }

    fn start_level(&mut self, level: usize) {
        self.dragging = false;
        self.entities = GameEntities::new(
            level,
            self.settings.item_frequency.drop_chance(),
            &self.settings.enabled_items,
        );
        self.ui.result = ResultAction::Play;
        self.state = GameState::Playing;
        self.timers = GameTimers::new();
        self.active = ActiveEffects::default();
    }

    pub fn update(&mut self) {
        // Macroquad also emits mouse presses for short touches that end within one frame.
        let press =
            is_mouse_button_pressed(MouseButton::Left).then(|| Vec2::from(mouse_position()));
        self.pointer_controls |= press.is_some();

        if matches!(
            self.state,
            GameState::Playing | GameState::LevelCleared | GameState::GameWon
        ) {
            self.entities
                .effects
                .advance(macroquad::time::get_frame_time());
        }
        match self.state {
            GameState::Minigame(mut session) => {
                if session.advance(self, press, get_frame_time()) {
                    self.resolve_round(None);
                } else {
                    self.state = GameState::Minigame(session);
                }
            }
            GameState::Menu => self.update_main_menu(press),
            GameState::ItemOverview => self.update_item_overview(press),
            GameState::Settings => self.update_settings(press),
            GameState::Playing => {
                if is_key_pressed(KeyCode::P)
                    || is_key_pressed(KeyCode::Escape)
                    || press.is_some_and(|p| draw::pause_button().contains(p))
                {
                    self.state = GameState::Pause(PauseAction::Resume);
                    self.dragging = false;
                } else {
                    self.dragging |= press.is_some();
                    self.update_playing();
                }
            }
            GameState::Pause(selected) => {
                let action = if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    Some(PauseAction::Resume)
                } else if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                    Some(selected)
                } else {
                    press.and_then(draw::pause_at)
                };
                match action {
                    Some(PauseAction::Resume) => self.state = GameState::Playing,
                    Some(PauseAction::Restart) => self.start_level(self.entities.level),
                    Some(PauseAction::Menu) => self.return_to_menu(),
                    None if is_key_pressed(KeyCode::Down) => {
                        self.state = GameState::Pause(selected.offset(1))
                    }
                    None if is_key_pressed(KeyCode::Up) => {
                        self.state = GameState::Pause(selected.offset(-1))
                    }
                    None => {}
                }
            }
            GameState::LevelCleared => {
                if press.is_some() || is_key_pressed(KeyCode::Space) {
                    self.start_level(self.entities.level + 1);
                }
            }
            GameState::GameOver | GameState::GameWon => {
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Down) {
                    self.ui.result.toggle();
                }
                let action = if is_key_pressed(KeyCode::Escape) {
                    Some(ResultAction::Menu)
                } else if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                    Some(self.ui.result)
                } else {
                    press.and_then(draw::result::action_at)
                };
                match action {
                    Some(ResultAction::Menu) => self.return_to_menu(),
                    Some(ResultAction::Play) => {
                        self.start_level(if matches!(self.state, GameState::GameWon) {
                            0
                        } else {
                            self.entities.level
                        });
                    }
                    None => {}
                }
            }
        }
    }

    fn return_to_menu(&mut self) {
        self.state = Menu;
        self.ui.main_menu.selected_option = MenuOption::Play;
    }

    fn update_main_menu(&mut self, press: Option<Vec2>) {
        let tapped = press.and_then(draw::menu_at);
        if let Some(option) = tapped {
            self.ui.main_menu.selected_option = option;
        }
        if tapped.is_some() || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            match self.ui.main_menu.selected_option() {
                MenuOption::Play => self.start_level(0),
                MenuOption::Settings => {
                    self.state = GameState::Settings;
                }
                MenuOption::ItemOverview => {
                    self.state = GameState::ItemOverview;
                }
                #[cfg(not(target_arch = "wasm32"))]
                MenuOption::Exit => {
                    std::process::exit(0);
                }
            }
        }

        if is_key_pressed(KeyCode::Down) {
            self.ui.main_menu.select_next();
        }

        if is_key_pressed(KeyCode::Up) {
            self.ui.main_menu.select_previous();
        }
    }

    fn update_settings(&mut self, press: Option<Vec2>) {
        if press.is_some_and(draw::back_at) || is_key_pressed(KeyCode::Escape) {
            self.state = GameState::Menu;
            return;
        }

        if is_key_pressed(KeyCode::Down) {
            self.ui.settings_menu.select_next();
        }

        if is_key_pressed(KeyCode::Up) {
            self.ui.settings_menu.select_previous();
        }

        let tapped = press.and_then(draw::setting_at);
        if let Some((option, _)) = tapped {
            self.ui.settings_menu.selected_option = option;
        }
        let selected_option = self.ui.settings_menu.selected_option();
        let select_previous =
            is_key_pressed(KeyCode::Left) || tapped.is_some_and(|(_, previous)| previous);
        let select_next =
            tapped.is_some() || is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Enter);

        if select_previous {
            self.settings.select_previous_value(selected_option);
        } else if select_next {
            self.settings.select_next_value(selected_option);
        } else {
            return;
        }

        match selected_option {
            SettingOption::Fullscreen => {
                macroquad::window::set_fullscreen(self.settings.fullscreen);
            }
            SettingOption::ItemFrequency => {
                self.entities.recalculate_power_ups(
                    self.settings.item_frequency.drop_chance(),
                    &self.settings.enabled_items,
                );
            }
        }
    }

    fn update_item_overview(&mut self, press: Option<Vec2>) {
        if press.is_some_and(draw::back_at) || is_key_pressed(KeyCode::Escape) {
            self.state = GameState::Menu;
            return;
        }

        let page = if is_key_pressed(KeyCode::PageUp) {
            Some(-1)
        } else if is_key_pressed(KeyCode::PageDown) {
            Some(1)
        } else {
            press.and_then(draw::page_at)
        };
        if let Some(delta) = page {
            self.ui.gallery.change_page(delta);
            return;
        }

        let tapped = press.and_then(|point| draw::item_at(&self.ui.gallery, point));
        if let Some(index) = tapped {
            self.ui.gallery.selected_index = index;
        }
        if tapped.is_some() || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            self.settings
                .toggle_item(self.ui.gallery.selected_item().power_up);
        }

        if is_key_pressed(KeyCode::Left) {
            self.ui.gallery.move_left();
        }

        if is_key_pressed(KeyCode::Right) {
            self.ui.gallery.move_right();
        }

        if is_key_pressed(KeyCode::Up) {
            self.ui.gallery.move_up();
        }

        if is_key_pressed(KeyCode::Down) {
            self.ui.gallery.move_down();
        }
    }

    pub fn draw(&self) {
        match self.state {
            GameState::Minigame(session) => session.draw(self),
            GameState::Menu => {
                draw_menu(self.ui.main_menu.selected_option(), &self.textures);
            }
            GameState::ItemOverview => {
                draw_item_overview(
                    &self.ui.gallery,
                    &self.textures,
                    &self.settings.enabled_items,
                );
            }
            GameState::Settings => {
                draw_settings(&self.ui.settings_menu, &self.settings);
            }
            GameState::Playing => {
                self.draw_playing();
                if self.pointer_controls || self.automatic() {
                    set_default_camera();
                    draw::draw_pause_button();
                }
            }
            GameState::Pause(selected) => {
                self.draw_playing();
                draw::set_ui_camera();
                draw_pause(self.entities.level + 1, selected);
            }
            GameState::GameOver | GameState::GameWon => {
                draw::result::draw_result(
                    &self.entities,
                    matches!(self.state, GameState::GameWon),
                    self.ui.result,
                );
                if matches!(self.state, GameState::GameWon) {
                    set_game_camera();
                    self.entities.effects.draw(true);
                }
            }
            GameState::LevelCleared => {
                self.draw_playing();
                draw::set_ui_camera();
                draw::draw_level_cleared(self.entities.level + 1);
            }
        }
    }

    pub fn update_playing(&mut self) {
        self.timers.now += f64::from(get_frame_time());
        self.entities.advance_heroes(
            get_frame_time(),
            self.active.beer_fountain_end_time > self.timers.now,
        );
        self.active.before_input(get_frame_time());
        self.handle_input();
        self.update_entities();
        let session = self.handle_collision();
        self.resolve_round(session);
    }

    fn resolve_round(&mut self, session: Option<Minigame>) {
        self.state = self.entities.round_state();
        if let Some(session) = session
            && matches!(self.state, GameState::Playing)
        {
            self.dragging = false;
            self.state = GameState::Minigame(session);
        }
        if matches!(self.state, GameState::LevelCleared | GameState::GameWon) {
            self.entities.effects.celebrate();
        }
    }

    fn handle_collision(&mut self) -> Option<Minigame> {
        handle_site_collision(self);
        handle_top_collision(self);
        handle_paddle_collision(self);
        handle_beer_fountain_collision(self);
        handle_block_collision(&mut self.entities, self.active.beamer_remaining > 0.);
        update_lava_lamp(
            &mut self.entities,
            macroquad::time::get_frame_time(),
            self.active.beer_fountain_end_time > 0.,
        );
        let session = self.active.collect(
            &mut self.entities,
            &self.settings,
            self.timers.now,
            self.textures.fire_ball_effects.len(),
        );
        if self.automatic() {
            release_sticky_balls(self);
        }
        session
    }

    fn update_entities(&mut self) {
        let dt = get_frame_time();
        self.active
            .before_movement(&mut self.entities, &self.settings, self.timers.now, dt);
        update_player_position(self);
        update_falling_power_ups_position(self);
        self.entities
            .player
            .clamp_side_boundary_inside_world(self.active.beer_fountain_end_time > 0.0);
        update_held_ball_positions(self);
        update_ball_previous_position(self);
        update_ball_position(&mut self.entities.balls, dt);
        for ball in &self.entities.balls {
            self.entities.effects.trail(ball, dt);
        }
        self.active.after_movement(&mut self.entities.balls, dt);
        check_ball_out_of_bounds(self);
        increase_speed(self, SPEED_MULTIPLYER);
    }

    pub fn automatic(&self) -> bool {
        self.active.kenner.is_some() || self.entities.heroes.auto > 0.
    }
    fn handle_input(&mut self) {
        let beer_fountain_active = self.active.beer_fountain_end_time > self.timers.now;
        if self.automatic() {
            self.dragging &= is_mouse_button_down(MouseButton::Left);
            crate::power_ups::kenner::steer(
                &mut self.entities.player,
                &self.entities.balls,
                beer_fountain_active,
            );
            return;
        }
        let previous_x = self.entities.player.x;
        if self.dragging && touches().iter().any(|t| t.phase == TouchPhase::Cancelled) {
            self.dragging = false;
        }
        let released = self.dragging && is_mouse_button_released(MouseButton::Left);
        self.dragging &= is_mouse_button_down(MouseButton::Left);

        {
            let player = &mut self.entities.player;

            if self.dragging {
                player.x = draw::paddle_target(mouse_position().0) - player.width / 2.;
            }
            if is_key_down(KeyCode::Left) {
                player.x -= PADDLE_MOVE_DELTA;
                player.clamp_side_boundary_inside_world(beer_fountain_active);
            }

            if is_key_down(KeyCode::Right) {
                player.x += PADDLE_MOVE_DELTA;
                player.clamp_side_boundary_inside_world(beer_fountain_active);
            }

            player.clamp_side_boundary_inside_world(beer_fountain_active);
            player.velocity_x = player.x - previous_x;
        }

        if released || is_key_pressed(KeyCode::Space) {
            release_sticky_balls(self);
        }
    }

    pub fn draw_playing(&self) {
        self.textures
            .rooms
            .draw(self.entities.level, self.entities.effects.time);
        set_game_camera();
        draw::background::shade();
        draw_game(self);
        draw::hud(
            self.entities.level + 1,
            self.entities
                .blocks
                .iter()
                .flatten()
                .filter(|b| b.hits_left > 0)
                .count(),
            &self.entities.heroes,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immediate_heroes_finish_short_boards() {
        use crate::power_ups::heroes::Hero;
        for hero in [Hero::Nathan, Hero::Mary] {
            for level in [0, LEVEL_COUNT - 1] {
                let mut e = GameEntities::new(level, 0, &[]);
                for b in e.blocks.iter_mut().flatten() {
                    b.hits_left = 0;
                }
                e.blocks[1][2].hits_left = 3;
                hero.apply(&mut e, 0., 5);
                if hero == Hero::Nathan {
                    e.wish(12);
                }
                assert_eq!(e.heroes.wishes, 0);
                assert!(matches!(
                    (level, e.round_state()),
                    (0, GameState::LevelCleared) | (_, GameState::GameWon)
                ));
            }
        }
    }

    #[test]
    fn kraken_can_finish_a_level_or_win_the_game() {
        use crate::minigames::pirates::{Challenge, Input};
        for level in 0..LEVEL_COUNT {
            let mut entities = GameEntities::new(level, 0, &[]);
            for block in entities.blocks.iter_mut().flatten() {
                block.hits_left = 0;
            }
            entities.blocks[2][4].hits_left = 3;
            let mut challenge = Challenge::new(0);
            challenge.advance(0., Input::Confirm, &mut entities);
            challenge.advance(1.5, Input::None, &mut entities);
            assert!(challenge.advance(1.5, Input::None, &mut entities));
            if level + 1 == LEVEL_COUNT {
                assert!(matches!(entities.round_state(), GameState::GameWon));
            } else {
                assert!(matches!(entities.round_state(), GameState::LevelCleared));
            }
        }
    }

    #[test]
    fn only_the_last_board_ends_the_game() {
        for level in 0..LEVEL_COUNT {
            let mut entities = GameEntities::new(level, 0, &[]);
            for block in entities.blocks.iter_mut().flatten() {
                block.hits_left = 0;
            }
            entities.blocks[0][0].hits_left = 1;
            assert!(matches!(entities.round_state(), GameState::Playing));
            entities.blocks[0][0].hits_left = 0;
            if level + 1 == LEVEL_COUNT {
                assert!(matches!(entities.round_state(), GameState::GameWon));
            } else {
                assert!(matches!(entities.round_state(), GameState::LevelCleared));
            }
        }
    }

    #[test]
    fn losing_the_last_ball_ends_the_round() {
        let mut entities = GameEntities::new(1, 0, &[]);
        entities.balls.clear();
        assert!(matches!(entities.round_state(), GameState::GameOver));
    }

    #[test]
    fn lava_breaks_the_last_brick_one_hit_at_a_time_and_drops_its_item() {
        for level in [0, LEVEL_COUNT - 1] {
            let mut entities = GameEntities::new(level, 0, &[]);
            for block in entities.blocks.iter_mut().flatten() {
                block.hits_left = 0;
            }
            entities.blocks[9][5] = Block {
                hits_left: 2,
                power_up: Some(PowerUp::LavaLamp),
            };
            entities.balls[0].ball_effect = crate::entities::BallEffect::Fire {
                expires_at: 20.,
                animation: crate::entities::Animation::new(4, 0.1),
            };
            entities
                .lava_lamp
                .collect(entities.player.active_hitbox(false));
            update_lava_lamp(&mut entities, 2.5, false);
            assert_eq!(entities.blocks[9][5].hits_left, 1);
            assert!(entities.falling_power_ups.is_empty());
            update_lava_lamp(&mut entities, 1., false);
            assert_eq!(entities.falling_power_ups.len(), 1);
            assert!(entities.falling_power_ups[0].power_up == PowerUp::LavaLamp);
            assert!(matches!(
                (level, entities.round_state()),
                (0, GameState::LevelCleared) | (_, GameState::GameWon)
            ));
        }
    }
}
