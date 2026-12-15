use crate::{
    BALL_SPEED_MULTIPLIER, PADDLE_MOVE_DELTA,
    draw::{
        self, draw_game, draw_item_overview, draw_menu, draw_pause, draw_settings, set_game_camera,
    },
    entities::{Ball, Block, FallingPowerUp, Paddle, PowerUp},
    levels::{Board, Grid, LEVEL_COUNT},
    menu::{MenuOption, PauseAction, ResultAction, UiState},
    minigames::Minigame,
    power_ups::{ActiveEffects, PickupTextures},
    settings::{GameSettings, GameSpeed, SettingOption},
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
    texture::{Texture2D, load_image, load_texture},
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
    pub grid: Grid,
    pub level: usize,
    pub falling_power_ups: Vec<FallingPowerUp>,
}

impl GameEntities {
    pub fn new(level: usize, drop_chance: u32, items: &[PowerUp]) -> Self {
        Self::for_level(level, drop_chance, items, Grid::Standard)
    }

    fn for_level(level: usize, drop_chance: u32, items: &[PowerUp], grid: Grid) -> Self {
        GameEntities {
            heroes: crate::power_ups::heroes::HeroEffects::new(items),
            lava_lamp: Default::default(),
            effects: Default::default(),
            player: if grid.mobile() {
                Paddle::mobile()
            } else {
                Paddle::new()
            },
            balls: vec![Ball::new()],
            grid,
            blocks: grid.new_board(level, drop_chance, items),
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
    pub speed_icons: [Texture2D; 3],
    pub pirates: draw::pirates::Art,
    pub rooms: draw::background::Rooms,
    pub paddle: Texture2D,
    pub paddle_outline: Option<Texture2D>,
    pub block: Texture2D,
    pub ball: Texture2D,
    pub pickups: PickupTextures,
    pub fire_ball_effects: Vec<Texture2D>,
    pub upright_beer_bottle: Texture2D,
    pub kenner_puppet: Texture2D,
    pub toast_sheet: Texture2D,
    pub charcoal_block_sheet: Texture2D,
}

impl GameTextures {
    pub async fn load() -> Self {
        let (paddle, paddle_outline, upright_beer_bottle) = if crate::touch_layout() {
            // Derive the rim and fountain from the same small sprite on phones.
            let mut image = load_image("assets/yachter-mobile.png").await.unwrap();
            let paddle = Texture2D::from_image(&image);
            let source = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                image.width() as u32,
                image.height() as u32,
                image.bytes.as_slice(),
            )
            .unwrap();
            let upright = image::imageops::rotate270(&source);
            let bottle = Texture2D::from_rgba8(image.height, image.width, &upright);
            for pixel in image.get_image_data_mut() {
                pixel[..3].fill(255);
            }
            (paddle, Some(Texture2D::from_image(&image)), bottle)
        } else {
            (
                load_texture("assets/yachter.png").await.unwrap(),
                None,
                load_texture("assets/yachter-upright.png").await.unwrap(),
            )
        };
        let portraits = load_texture("assets/expedition-heroes.png").await.unwrap();
        portraits.set_filter(macroquad::texture::FilterMode::Nearest);
        let (pirates, box_art) = draw::pirates::Art::load().await;
        let kenner_puppet = load_texture("assets/kenner-puppet.png").await.unwrap();
        kenner_puppet.set_filter(macroquad::texture::FilterMode::Nearest);
        Self {
            portraits,
            speed_icons: [
                load_texture("assets/speed-slow.png").await.unwrap(),
                load_texture("assets/speed-normal.png").await.unwrap(),
                load_texture("assets/speed-fast.png").await.unwrap(),
            ],
            pickups: PickupTextures::load(box_art).await,
            pirates,
            rooms: draw::background::Rooms::load().await,
            paddle,
            paddle_outline,
            block: load_texture("assets/block.png").await.unwrap(),
            ball: load_texture("assets/bottle-cap.png").await.unwrap(),
            fire_ball_effects: vec![
                load_texture("assets/fireball-beercap-0.png").await.unwrap(),
                load_texture("assets/fireball-beercap-1.png").await.unwrap(),
                load_texture("assets/fireball-beercap-2.png").await.unwrap(),
                load_texture("assets/fireball-beercap-3.png").await.unwrap(),
                load_texture("assets/fireball-beercap-4.png").await.unwrap(),
            ],
            upright_beer_bottle,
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

// Movement constants are distances per tick at the target arcade pace.
const TICKS_PER_SECOND: f64 = 90.;
const STEP: f32 = (1. / TICKS_PER_SECOND) as f32;

#[derive(Clone)]
pub struct GameTimers {
    fractional_ticks: f64,
    // Level clock advances only during live play.
    pub now: f64,
    pub next_speed_increase_time: f64,
}

impl GameTimers {
    // Match timed bonuses to the slowest free ball, even after the last wave.
    fn advance(&mut self, balls: &[Ball]) -> f32 {
        let factor = if balls.iter().any(|b| !b.is_held() && b.slow_remaining > 0.) {
            crate::power_ups::partybox::SLOW_FACTOR
        } else {
            1.
        };
        self.now += f64::from(factor) / TICKS_PER_SECOND;
        STEP * factor
    }

    fn ticks_due(&mut self, elapsed: f32, speed: GameSpeed) -> u32 {
        // Bound catch-up after a stall or a backgrounded tab.
        self.fractional_ticks +=
            f64::from(elapsed).clamp(0., 0.1) * TICKS_PER_SECOND * speed.multiplier();
        let ticks = self.fractional_ticks.floor();
        self.fractional_ticks -= ticks;
        ticks as u32
    }

    fn new() -> Self {
        GameTimers {
            fractional_ticks: 0.,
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
    release_pending: bool,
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
            release_pending: false,
            pointer_controls: false,
        }
    }

    fn start_level(&mut self, level: usize) {
        self.dragging = false;
        self.release_pending = false;
        let mobile = crate::touch_layout();
        let grid =
            if mobile && macroquad::window::screen_width() < macroquad::window::screen_height() {
                Grid::Portrait
            } else if mobile {
                Grid::Landscape
            } else {
                Grid::Standard
            };
        self.entities = GameEntities::for_level(
            level,
            self.settings.item_frequency.drop_chance(),
            &self.settings.enabled_items,
            grid,
        );
        self.ui.result = ResultAction::Play;
        self.state = GameState::Playing;
        self.timers = GameTimers::new();
        self.active = ActiveEffects::default();
    }

    pub fn update(&mut self) {
        self.ui.gallery.layout = draw::layout();
        // Macroquad also emits mouse presses for short touches that end within one frame.
        let press =
            is_mouse_button_pressed(MouseButton::Left).then(|| Vec2::from(mouse_position()));
        self.pointer_controls |= press.is_some();

        if matches!(self.state, GameState::LevelCleared | GameState::GameWon) {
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
                    self.release_pending = false;
                } else {
                    self.capture_input(press.is_some());
                    for _ in 0..self.timers.ticks_due(get_frame_time(), self.settings.speed) {
                        self.tick();
                        if !matches!(self.state, GameState::Playing) {
                            break;
                        }
                    }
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
                    #[cfg(target_arch = "wasm32")]
                    self.settings.sync_fullscreen();
                    self.ui.settings_menu.skip_disabled(&self.settings, false);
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
        #[cfg(target_arch = "wasm32")]
        self.settings.sync_fullscreen();
        if press.is_some_and(draw::back_at) || is_key_pressed(KeyCode::Escape) {
            self.state = GameState::Menu;
            return;
        }

        if is_key_pressed(KeyCode::Down) {
            self.ui.settings_menu.select_next();
        }

        let previous = is_key_pressed(KeyCode::Up);
        if previous {
            self.ui.settings_menu.select_previous();
        }
        self.ui
            .settings_menu
            .skip_disabled(&self.settings, previous);

        let tapped = press.and_then(draw::setting_at);
        if matches!(tapped, Some((SettingOption::Fullscreen, _)))
            && self.settings.fullscreen.is_none()
        {
            return;
        }
        if let Some((option, action)) = tapped {
            self.ui.settings_menu.selected_option = option;
            if let draw::SettingAction::Speed(speed) = action {
                self.settings.speed = speed;
                return;
            }
        }
        let selected_option = self.ui.settings_menu.selected_option();
        let select_previous = is_key_pressed(KeyCode::Left)
            || matches!(tapped, Some((_, draw::SettingAction::Previous)));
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
            SettingOption::Language | SettingOption::Speed => {}
            SettingOption::Fullscreen => {
                if let Some(on) = self.settings.fullscreen {
                    macroquad::window::set_fullscreen(on);
                }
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
        let lang = self.settings.language;
        match self.state {
            GameState::Minigame(session) => session.draw(self),
            GameState::Menu => {
                draw_menu(self.ui.main_menu.selected_option(), &self.textures, lang);
            }
            GameState::ItemOverview => {
                draw_item_overview(&self.ui.gallery, &self.textures, &self.settings);
            }
            GameState::Settings => {
                draw_settings(
                    &self.ui.settings_menu,
                    &self.settings,
                    &self.textures.speed_icons,
                );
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
                draw_pause(self.entities.level + 1, selected, lang);
            }
            GameState::GameOver | GameState::GameWon => {
                draw::result::draw_result(
                    &self.entities,
                    matches!(self.state, GameState::GameWon),
                    self.ui.result,
                    lang,
                );
                if matches!(self.state, GameState::GameWon) {
                    set_game_camera();
                    self.entities.effects.draw(true);
                }
            }
            GameState::LevelCleared => {
                self.draw_playing();
                draw::set_ui_camera();
                draw::draw_level_cleared(self.entities.level + 1, lang);
            }
        }
    }

    fn tick(&mut self) {
        self.entities.effects.advance(STEP);
        let effect_dt = self.timers.advance(&self.entities.balls);
        self.entities.advance_heroes(
            effect_dt,
            self.active.beer_fountain_end_time > self.timers.now,
        );
        self.active.before_input(effect_dt);
        self.handle_input();
        self.update_entities(effect_dt);
        let session = self.handle_collision(effect_dt);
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

    fn handle_collision(&mut self, effect_dt: f32) -> Option<Minigame> {
        handle_site_collision(self);
        handle_top_collision(self);
        handle_paddle_collision(self);
        handle_beer_fountain_collision(self);
        handle_block_collision(&mut self.entities, self.active.beamer_remaining > 0.);
        update_lava_lamp(
            &mut self.entities,
            effect_dt,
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

    fn update_entities(&mut self, effect_dt: f32) {
        self.active.before_movement(
            &mut self.entities,
            &self.settings,
            self.timers.now,
            effect_dt,
        );
        update_player_position(self);
        update_falling_power_ups_position(self);
        self.entities
            .player
            .clamp_side_boundary_inside_world(self.active.beer_fountain_end_time > 0.0);
        update_held_ball_positions(self);
        update_ball_previous_position(self);
        update_ball_position(&mut self.entities.balls, STEP);
        for ball in &self.entities.balls {
            self.entities.effects.trail(ball, STEP);
        }
        self.active
            .after_movement(&mut self.entities.balls, STEP, effect_dt);
        check_ball_out_of_bounds(self);
        increase_speed(self, BALL_SPEED_MULTIPLIER);
    }

    pub fn automatic(&self) -> bool {
        self.active.kenner.is_some() || self.entities.heroes.auto > 0.
    }

    // Browser frames can contain zero or several ticks. Latch releases
    // until the first tick so quick taps are neither lost nor replayed.
    fn capture_input(&mut self, pressed: bool) {
        self.dragging |= pressed;
        if self.dragging && touches().iter().any(|t| t.phase == TouchPhase::Cancelled) {
            self.dragging = false;
        }
        self.release_pending |= is_key_pressed(KeyCode::Space)
            || (self.dragging && is_mouse_button_released(MouseButton::Left));
        self.dragging &= is_mouse_button_down(MouseButton::Left);
    }

    fn handle_input(&mut self) {
        let beer_fountain_active = self.active.beer_fountain_end_time > self.timers.now;
        if self.automatic() {
            self.release_pending = false;
            crate::power_ups::kenner::steer(
                &mut self.entities.player,
                &self.entities.balls,
                if self.active.kenner.is_some() {
                    &self.entities.falling_power_ups
                } else {
                    &[]
                },
                beer_fountain_active,
            );
            return;
        }
        let previous_x = self.entities.player.x;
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

        if std::mem::take(&mut self.release_pending) {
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
            self.settings.language,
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
    fn partybox_stretches_bonuses_only_while_free_balls_are_slow() {
        let mut timers = GameTimers::new();
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut active = ActiveEffects {
            rainbow_mode_end_time: 0.008,
            beamer_remaining: 0.008,
            partybox: Some(Default::default()),
            ..Default::default()
        };
        entities.balls[0].slow_remaining = STEP;
        entities.balls.push(Ball::new());
        let settings = GameSettings::default();
        let dt = timers.advance(&entities.balls);
        active.before_movement(&mut entities, &settings, timers.now, dt);
        update_ball_position(&mut entities.balls, STEP);
        active.after_movement(&mut entities.balls, STEP, dt);
        assert!(active.rainbow_mode_end_time > 0. && active.beamer_remaining > 0.);
        assert_eq!(active.partybox.as_ref().unwrap().elapsed, STEP);
        let dt = timers.advance(&entities.balls);
        assert_eq!(dt, STEP);
        active.before_movement(&mut entities, &settings, timers.now, dt);
        assert_eq!(active.rainbow_mode_end_time, 0.);
        assert_eq!(active.beamer_remaining, 0.);
    }

    #[test]
    fn ball_travels_the_same_distance_per_second_at_different_refresh_rates() {
        for fps in [30, 60, 90, 120, 144, 240] {
            let mut timers = GameTimers::new();
            let mut balls = [Ball {
                x: 0.,
                y: 0.,
                velocity_x: 0.75,
                velocity_y: 0.75,
                ..Ball::new()
            }];
            for _ in 0..fps {
                for _ in 0..timers.ticks_due(1. / fps as f32, GameSpeed::Normal) {
                    update_ball_position(&mut balls, STEP);
                }
            }
            assert_eq!((balls[0].x, balls[0].y), (67.5, 67.5), "{fps} FPS");
        }
    }

    #[test]
    fn speed_scales_live_ticks_independently_of_refresh_rate() {
        for (speed, expected) in [
            (GameSpeed::Slow, 72),
            (GameSpeed::Normal, 90),
            (GameSpeed::Fast, 108),
        ] {
            for fps in [30, 60, 90, 120, 144, 240] {
                let mut timers = GameTimers::new();
                let ticks: u32 = (0..fps)
                    .map(|_| timers.ticks_due(1. / fps as f32, speed))
                    .sum();
                assert_eq!(ticks, expected, "{speed:?} at {fps} FPS");
            }
        }
    }

    #[test]
    fn clock_keeps_partial_ticks_without_replaying_long_stalls() {
        let mut timers = GameTimers::new();
        assert_eq!(timers.ticks_due(STEP / 2., GameSpeed::Normal), 0);
        assert_eq!(timers.ticks_due(30., GameSpeed::Normal), 9);
        assert_eq!(timers.ticks_due(STEP / 2., GameSpeed::Normal), 1);
        assert_eq!(timers.ticks_due(0., GameSpeed::Normal), 0);
    }

    #[test]
    fn portrait_round_uses_full_width_for_hits_and_drops() {
        let mut e = GameEntities::for_level(0, 0, &[], Grid::Portrait);
        let rect = e.grid.block_rect(7, 3);
        assert_eq!(rect.x + rect.width, crate::WORLD_W);
        e.balls[0].x = rect.x + rect.width / 2.;
        e.balls[0].y = rect.y + rect.height / 2.;
        e.blocks[3][7].power_up = Some(PowerUp::PartyBox);
        handle_block_collision(&mut e, false);
        assert_eq!(e.blocks[3][7].hits_left, 0);
        assert_eq!(e.blocks[3][6].hits_left, 1);
        assert_eq!(e.falling_power_ups.len(), 1);
        assert!(e.falling_power_ups[0].x > rect.x);
        assert_eq!(e.player.width, 105.);
        assert_eq!(e.player.y + e.player.height, crate::WORLD_H);
    }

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
