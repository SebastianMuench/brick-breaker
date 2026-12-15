use super::Action;
use crate::{
    menu::{MenuOption, PauseAction, ResultAction, UiState},
    state::GameState,
};
use macroquad::input::KeyCode;

fn return_to_menu(ui: &mut UiState) -> Action {
    ui.main_menu.selected_option = MenuOption::Play;
    Action::Show(GameState::Menu)
}

pub(super) fn pause(
    ui: &mut UiState,
    selected: PauseAction,
    level: usize,
    tapped: Option<PauseAction>,
    key: impl Fn(KeyCode) -> bool,
) -> Action {
    let action = if key(KeyCode::P) || key(KeyCode::Escape) {
        Some(PauseAction::Resume)
    } else if key(KeyCode::Space) || key(KeyCode::Enter) {
        Some(selected)
    } else {
        tapped
    };
    match action {
        Some(PauseAction::Resume) => Action::Show(GameState::Playing),
        Some(PauseAction::Restart) => Action::StartLevel(level),
        Some(PauseAction::Menu) => return_to_menu(ui),
        None if key(KeyCode::Down) => Action::Show(GameState::Pause(selected.offset(1))),
        None if key(KeyCode::Up) => Action::Show(GameState::Pause(selected.offset(-1))),
        None => Action::Stay,
    }
}

pub(super) fn result(
    ui: &mut UiState,
    restart: usize,
    tapped: Option<ResultAction>,
    key: impl Fn(KeyCode) -> bool,
) -> Action {
    if key(KeyCode::Up) || key(KeyCode::Down) {
        ui.result.toggle();
    }
    let action = if key(KeyCode::Escape) {
        Some(ResultAction::Menu)
    } else if key(KeyCode::Space) || key(KeyCode::Enter) {
        Some(ui.result)
    } else {
        tapped
    };
    match action {
        Some(ResultAction::Menu) => return_to_menu(ui),
        Some(ResultAction::Play) => Action::StartLevel(restart),
        None => Action::Stay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_and_results_respect_selection_and_restart_level() {
        let mut ui = UiState::default();
        assert!(matches!(
            pause(&mut ui, PauseAction::Resume, 2, None, |k| k == KeyCode::Up),
            Action::Show(GameState::Pause(PauseAction::Menu))
        ));
        assert!(matches!(
            pause(
                &mut ui,
                PauseAction::Menu,
                2,
                Some(PauseAction::Restart),
                |_| false
            ),
            Action::StartLevel(2)
        ));
        assert!(matches!(
            result(&mut ui, 2, None, |k| k == KeyCode::Enter),
            Action::StartLevel(2)
        ));
        assert!(matches!(
            result(&mut ui, 0, Some(ResultAction::Play), |_| false),
            Action::StartLevel(0)
        ));
        assert!(matches!(
            result(&mut ui, 2, None, |k| k == KeyCode::Escape),
            Action::Show(GameState::Menu)
        ));
    }
}
