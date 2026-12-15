use crate::{
    assets::GameTextures,
    draw::{
        self, draw_game, draw_item_overview, draw_menu, draw_pause, draw_settings, set_game_camera,
    },
    input::PlayerControls,
    levels::Grid,
    menu::{MenuOption, PauseAction, ResultAction, UiState},
    settings::{GameSettings, SettingOption},
    state::GameState::{self, Menu},
    world::{RoundOutcome, STEP, World},
};
use macroquad::{
    camera::set_default_camera,
    input::{KeyCode, MouseButton, is_key_pressed, is_mouse_button_pressed, mouse_position},
    math::Vec2,
    time::get_frame_time,
};

#[derive(Clone)]
pub struct Game {
    pub world: World,
    pub effects: draw::particles::Effects,
    pub textures: GameTextures,
    pub state: GameState,
    pub ui: UiState,
    pub settings: GameSettings,
    controls: PlayerControls,
    pointer_controls: bool,
}

impl Game {
    pub fn new(textures: GameTextures) -> Self {
        let settings = GameSettings::default();

        Game {
            world: World::new(0, Grid::Standard, &settings),
            effects: Default::default(),
            textures,
            state: Menu,
            ui: UiState::default(),
            settings,
            controls: PlayerControls::default(),
            pointer_controls: false,
        }
    }

    fn start_level(&mut self, level: usize) {
        self.controls = PlayerControls::default();
        let mobile = crate::touch_layout();
        let grid =
            if mobile && macroquad::window::screen_width() < macroquad::window::screen_height() {
                Grid::Portrait
            } else if mobile {
                Grid::Landscape
            } else {
                Grid::Standard
            };
        self.world = World::new(level, grid, &self.settings);
        self.effects.reset();
        self.ui.result = ResultAction::Play;
        self.state = GameState::Playing;
    }

    pub fn update(&mut self) {
        self.ui.gallery.layout = draw::layout();
        // Macroquad also emits mouse presses for short touches that end within one frame.
        let press =
            is_mouse_button_pressed(MouseButton::Left).then(|| Vec2::from(mouse_position()));
        self.pointer_controls |= press.is_some();

        if matches!(self.state, GameState::LevelCleared | GameState::GameWon) {
            self.effects.advance(get_frame_time());
        }
        match self.state {
            GameState::Minigame(mut session) => {
                self.world.entities.events.clear();
                let result = session.advance(self, press, get_frame_time());
                let outcome = self.world.resolve_minigame(session, result);
                self.apply_outcome(outcome);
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
                    self.controls = PlayerControls::default();
                } else {
                    self.controls.capture(press.is_some());
                    let aspect = draw::board_aspect();
                    for _ in 0..self
                        .world
                        .timers
                        .ticks_due(get_frame_time(), self.settings.speed)
                    {
                        self.effects.advance(STEP);
                        let outcome =
                            self.world
                                .tick(self.controls.next_tick(), aspect, &self.settings);
                        self.apply_outcome(outcome);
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
                    Some(PauseAction::Restart) => self.start_level(self.world.entities.level),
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
                    self.start_level(self.world.entities.level + 1);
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
                            self.world.entities.level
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
                self.world.entities.recalculate_power_ups(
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
                if self.pointer_controls || self.world.automatic() {
                    set_default_camera();
                    draw::draw_pause_button();
                }
            }
            GameState::Pause(selected) => {
                self.draw_playing();
                draw::set_ui_camera();
                draw_pause(self.world.entities.level + 1, selected, lang);
            }
            GameState::GameOver | GameState::GameWon => {
                draw::result::draw_result(
                    &self.world.entities,
                    matches!(self.state, GameState::GameWon),
                    self.ui.result,
                    lang,
                );
                if matches!(self.state, GameState::GameWon) {
                    set_game_camera();
                    self.effects.draw(true);
                }
            }
            GameState::LevelCleared => {
                self.draw_playing();
                draw::set_ui_camera();
                draw::draw_level_cleared(self.world.entities.level + 1, lang);
            }
        }
    }

    fn apply_outcome(&mut self, outcome: RoundOutcome) {
        for &event in &self.world.entities.events {
            self.effects.on_event(event);
        }
        self.state = match outcome {
            RoundOutcome::Playing => GameState::Playing,
            RoundOutcome::Minigame(session) => {
                self.controls = PlayerControls::default();
                GameState::Minigame(session)
            }
            RoundOutcome::LevelCleared => GameState::LevelCleared,
            RoundOutcome::GameOver => GameState::GameOver,
            RoundOutcome::GameWon => GameState::GameWon,
        };
    }

    pub fn draw_playing(&self) {
        self.textures
            .rooms
            .draw(self.world.entities.level, self.effects.time);
        set_game_camera();
        draw::background::shade();
        draw_game(self);
        draw::hud(
            self.settings.language,
            self.world.entities.level + 1,
            self.world
                .entities
                .blocks
                .iter()
                .flatten()
                .filter(|b| b.hits_left > 0)
                .count(),
            &self.world.entities.heroes,
        );
    }
}
