use super::Action;
use crate::{
    draw::SettingAction,
    menu::GalleryState,
    settings::{GameSettings, SettingOption, SettingsMenuState},
};
use macroquad::input::KeyCode;

pub(super) fn settings(
    menu: &mut SettingsMenuState,
    settings: &mut GameSettings,
    tapped: Option<(SettingOption, SettingAction)>,
    key: impl Fn(KeyCode) -> bool,
) -> Action {
    if key(KeyCode::Down) {
        menu.select_next();
    }

    let previous = key(KeyCode::Up);
    if previous {
        menu.select_previous();
    }
    menu.skip_disabled(settings, previous);

    if matches!(tapped, Some((SettingOption::Fullscreen, _))) && settings.fullscreen.is_none() {
        return Action::Stay;
    }
    if let Some((option, action)) = tapped {
        menu.selected_option = option;
        if let SettingAction::Volume(value) = action {
            match option {
                SettingOption::Music => settings.music_volume = value,
                SettingOption::Effects => settings.effects_volume = value,
                _ => unreachable!(),
            }
            return Action::Stay;
        }
        if let SettingAction::Speed(speed) = action {
            settings.speed = speed;
            return Action::Stay;
        }
    }
    let selected_option = menu.selected_option();
    let select_previous =
        key(KeyCode::Left) || matches!(tapped, Some((_, SettingAction::Previous)));
    let select_next = tapped.is_some() || key(KeyCode::Right) || key(KeyCode::Enter);

    if select_previous {
        settings.select_previous_value(selected_option);
    } else if select_next {
        settings.select_next_value(selected_option);
    } else {
        return Action::Stay;
    }

    match selected_option {
        SettingOption::Language
        | SettingOption::Speed
        | SettingOption::Music
        | SettingOption::Effects => Action::Stay,
        SettingOption::Fullscreen => settings.fullscreen.map_or(Action::Stay, Action::Fullscreen),
        SettingOption::ItemFrequency => Action::RefreshDrops,
    }
}

pub(super) fn gallery(
    gallery: &mut GalleryState,
    settings: &mut GameSettings,
    page_tap: Option<isize>,
    tapped: Option<usize>,
    key: impl Fn(KeyCode) -> bool,
) {
    let page = if key(KeyCode::PageUp) {
        Some(-1)
    } else if key(KeyCode::PageDown) {
        Some(1)
    } else {
        page_tap
    };
    if let Some(delta) = page {
        gallery.change_page(delta);
        return;
    }

    if let Some(index) = tapped {
        gallery.selected_index = index;
    }
    if tapped.is_some() || key(KeyCode::Space) || key(KeyCode::Enter) {
        settings.toggle_item(gallery.selected_item().power_up);
    }

    if key(KeyCode::Left) {
        gallery.move_left();
    }

    if key(KeyCode::Right) {
        gallery.move_right();
    }

    if key(KeyCode::Up) {
        gallery.move_up();
    }

    if key(KeyCode::Down) {
        gallery.move_down();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        menu::Layout,
        settings::{GameSpeed, Language},
    };

    #[test]
    fn tap_and_keyboard_toggle_the_same_last_page_card_in_each_layout() {
        for layout in [Layout::Desktop, Layout::Wide, Layout::Portrait] {
            let mut state = GalleryState {
                layout,
                ..Default::default()
            };
            let mut settings = GameSettings::default();
            for _ in 1..layout.page_count() {
                gallery(&mut state, &mut settings, None, None, |key| {
                    key == KeyCode::PageDown
                });
            }
            assert_eq!(state.page(), layout.page_count() - 1);
            let last = state.visible().next_back().unwrap();
            gallery(&mut state, &mut settings, None, Some(last), |_| false);
            let item = state.selected_item().power_up;
            assert!(!settings.enabled_items.contains(&item));
            gallery(&mut state, &mut settings, None, None, |key| {
                key == KeyCode::Space
            });
            assert!(settings.enabled_items.contains(&item));
        }
    }

    #[test]
    fn keyboard_and_slider_volumes_are_independent_and_bounded() {
        let mut prefs = GameSettings::default();
        let mut menu = SettingsMenuState::default();
        for (option, value) in [(SettingOption::Music, 0), (SettingOption::Effects, 10)] {
            settings(
                &mut menu,
                &mut prefs,
                Some((option, SettingAction::Volume(value))),
                |_| false,
            );
            settings(&mut menu, &mut prefs, None, |key| {
                key == if value == 0 {
                    KeyCode::Left
                } else {
                    KeyCode::Right
                }
            });
        }
        assert_eq!((prefs.music_volume, prefs.effects_volume), (0, 10));
        settings(&mut menu, &mut prefs, None, |key| key == KeyCode::Left);
        assert_eq!((prefs.music_volume, prefs.effects_volume), (0, 9));
    }

    #[test]
    fn settings_respect_disabled_fullscreen_and_direct_speed_selection() {
        let mut menu = SettingsMenuState::default();
        let mut prefs = GameSettings {
            fullscreen: None,
            ..Default::default()
        };
        let tap = Some((SettingOption::Fullscreen, SettingAction::Next));
        assert!(matches!(
            settings(&mut menu, &mut prefs, tap, |_| false),
            Action::Stay
        ));
        assert_eq!(prefs.fullscreen, None);
        let speed = Some((SettingOption::Speed, SettingAction::Speed(GameSpeed::Fast)));
        settings(&mut menu, &mut prefs, speed, |_| false);
        assert_eq!(prefs.speed, GameSpeed::Fast);
        settings(&mut menu, &mut prefs, None, |key| key == KeyCode::Down);
        settings(&mut menu, &mut prefs, None, |key| key == KeyCode::Enter);
        assert_eq!(prefs.language, Language::English);
    }
}
