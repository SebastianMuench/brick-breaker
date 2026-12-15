mod options;
mod round;

use crate::{
    draw,
    menu::{MenuOption, UiState},
    settings::GameSettings,
    state::GameState,
};
use macroquad::{
    input::{KeyCode, is_key_pressed},
    math::Vec2,
};

pub enum Action {
    Stay,
    Show(GameState),
    StartLevel(usize),
    Fullscreen(bool),
    RefreshDrops,
    #[cfg(not(target_arch = "wasm32"))]
    Exit,
}

/// Translate screen input into an application action without borrowing the live world.
pub fn update(
    state: GameState,
    ui: &mut UiState,
    settings: &mut GameSettings,
    level: usize,
    press: Option<Vec2>,
) -> Action {
    match state {
        GameState::Menu => main_menu(ui, settings, press.and_then(draw::menu_at), is_key_pressed),
        GameState::ItemOverview | GameState::Settings => {
            #[cfg(target_arch = "wasm32")]
            if matches!(state, GameState::Settings) {
                settings.sync_fullscreen();
            }
            if press.is_some_and(draw::back_at) || is_key_pressed(KeyCode::Escape) {
                return Action::Show(GameState::Menu);
            }
            if matches!(state, GameState::Settings) {
                options::settings(
                    &mut ui.settings_menu,
                    settings,
                    press.and_then(draw::setting_at),
                    is_key_pressed,
                )
            } else {
                let item = press.and_then(|p| draw::item_at(&ui.gallery, p));
                options::gallery(
                    &mut ui.gallery,
                    settings,
                    press.and_then(draw::page_at),
                    item,
                    is_key_pressed,
                );
                Action::Stay
            }
        }
        GameState::Pause(selected) => round::pause(
            ui,
            selected,
            level,
            press.and_then(draw::pause_at),
            is_key_pressed,
        ),
        GameState::LevelCleared => {
            if press.is_some() || is_key_pressed(KeyCode::Space) {
                Action::StartLevel(level + 1)
            } else {
                Action::Stay
            }
        }
        GameState::GameOver | GameState::GameWon => {
            let restart = if matches!(state, GameState::GameWon) {
                0
            } else {
                level
            };
            round::result(
                ui,
                restart,
                press.and_then(draw::result::action_at),
                is_key_pressed,
            )
        }
        GameState::Playing | GameState::Minigame(_) => unreachable!("live play has its own update"),
    }
}

fn main_menu(
    ui: &mut UiState,
    settings: &mut GameSettings,
    tapped: Option<MenuOption>,
    key: impl Fn(KeyCode) -> bool,
) -> Action {
    if let Some(option) = tapped {
        ui.main_menu.selected_option = option;
    }
    let action = if tapped.is_some() || key(KeyCode::Space) || key(KeyCode::Enter) {
        match ui.main_menu.selected_option() {
            MenuOption::Play => Action::StartLevel(0),
            MenuOption::Settings => {
                #[cfg(target_arch = "wasm32")]
                settings.sync_fullscreen();
                ui.settings_menu.skip_disabled(settings, false);
                Action::Show(GameState::Settings)
            }
            MenuOption::ItemOverview => Action::Show(GameState::ItemOverview),
            #[cfg(not(target_arch = "wasm32"))]
            MenuOption::Exit => Action::Exit,
        }
    } else {
        Action::Stay
    };
    if key(KeyCode::Down) {
        ui.main_menu.select_next();
    }
    if key(KeyCode::Up) {
        ui.main_menu.select_previous();
    }
    action
}
