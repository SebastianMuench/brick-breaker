use crate::{entities::PowerUp, power_ups::POWER_UP_CATALOG};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    German,
    English,
}

impl Language {
    pub fn pick<T>(self, german: T, english: T) -> T {
        match self {
            Self::German => german,
            Self::English => english,
        }
    }

    fn toggle(&mut self) {
        *self = self.pick(Self::English, Self::German);
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SettingOption {
    Fullscreen,
    ItemFrequency,
    Speed,
    Language,
    Music,
    Effects,
}

impl SettingOption {
    pub const ALL: [Self; 6] = [
        Self::Fullscreen,
        Self::ItemFrequency,
        Self::Speed,
        Self::Language,
        Self::Music,
        Self::Effects,
    ];

    pub fn label(self, lang: Language) -> &'static str {
        match self {
            Self::Music => lang.pick("Musik", "Music"),
            Self::Effects => lang.pick("Effekte", "Effects"),
            Self::Speed => lang.pick("Tempo", "Speed"),
            Self::Language => lang.pick("Sprache", "Language"),
            Self::Fullscreen => lang.pick("Vollbild", "Fullscreen"),
            Self::ItemFrequency => lang.pick("Item-Häufigkeit", "Item Frequency"),
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Fullscreen => Self::ItemFrequency,
            Self::ItemFrequency => Self::Speed,
            Self::Speed => Self::Language,
            Self::Language => Self::Music,
            Self::Music => Self::Effects,
            Self::Effects => Self::Fullscreen,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Self::Fullscreen => Self::Effects,
            Self::Effects => Self::Music,
            Self::Music => Self::Language,
            Self::Language => Self::Speed,
            Self::Speed => Self::ItemFrequency,
            Self::ItemFrequency => Self::Fullscreen,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ItemFrequency {
    Low,
    Normal,
    High,
}

impl ItemFrequency {
    pub fn label(self, lang: Language) -> &'static str {
        match self {
            Self::Low => lang.pick("NIEDRIG", "LOW"),
            Self::Normal => "NORMAL",
            Self::High => lang.pick("HOCH", "HIGH"),
        }
    }

    pub fn drop_chance(self) -> u32 {
        match self {
            Self::Low => 1,
            Self::Normal => 3,
            Self::High => 5,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Low => Self::Normal,
            Self::Normal => Self::High,
            Self::High => Self::Low,
        }
    }

    fn previous(self) -> Self {
        match self {
            Self::Low => Self::High,
            Self::Normal => Self::Low,
            Self::High => Self::Normal,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GameSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
}

impl GameSpeed {
    pub const ALL: [Self; 3] = [Self::Slow, Self::Normal, Self::Fast];

    pub fn multiplier(self) -> f64 {
        match self {
            Self::Slow => 0.8,
            Self::Normal => 1.,
            Self::Fast => 1.2,
        }
    }

    fn cycle(self, delta: isize) -> Self {
        Self::ALL[(self as isize + delta).rem_euclid(Self::ALL.len() as isize) as usize]
    }
}

#[derive(Clone)]
pub struct GameSettings {
    pub enabled_items: Vec<PowerUp>,
    pub language: Language,
    /// None when the host cannot enter fullscreen.
    pub fullscreen: Option<bool>,
    pub speed: GameSpeed,
    pub music_volume: u8,
    pub effects_volume: u8,
    pub item_frequency: ItemFrequency,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            enabled_items: POWER_UP_CATALOG.iter().map(|item| item.power_up).collect(),
            language: Language::default(),
            fullscreen: Some(false),
            speed: GameSpeed::default(),
            music_volume: 6,
            effects_volume: 8,
            item_frequency: ItemFrequency::Normal,
        }
    }
}

impl GameSettings {
    #[cfg(target_arch = "wasm32")]
    pub fn sync_fullscreen(&mut self) {
        unsafe extern "C" {
            fn seppong_fullscreen_state() -> i32;
        }
        // Both web hosts report the actual state, including browser exits and denials.
        self.fullscreen = match unsafe { seppong_fullscreen_state() } {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        };
    }

    pub fn toggle_item(&mut self, item: PowerUp) {
        if let Some(index) = self.enabled_items.iter().position(|&i| i == item) {
            self.enabled_items.swap_remove(index);
        } else {
            self.enabled_items.push(item);
        }
    }

    pub fn value_label(&self, option: SettingOption) -> &'static str {
        let lang = self.language;
        match option {
            SettingOption::Speed | SettingOption::Music | SettingOption::Effects => "",
            SettingOption::Language => lang.pick("Deutsch", "English"),
            SettingOption::Fullscreen => match self.fullscreen {
                Some(true) => lang.pick("AN", "ON"),
                Some(false) => lang.pick("AUS", "OFF"),
                None => lang.pick("Nicht verfügbar", "Unavailable"),
            },
            SettingOption::ItemFrequency => self.item_frequency.label(lang),
        }
    }

    pub fn select_next_value(&mut self, option: SettingOption) {
        match option {
            SettingOption::Speed => self.speed = self.speed.cycle(1),
            SettingOption::Music => self.music_volume = self.music_volume.saturating_add(1).min(10),
            SettingOption::Effects => {
                self.effects_volume = self.effects_volume.saturating_add(1).min(10)
            }
            SettingOption::Language => self.language.toggle(),
            SettingOption::Fullscreen => self.fullscreen = self.fullscreen.map(|on| !on),
            SettingOption::ItemFrequency => {
                self.item_frequency = self.item_frequency.next();
            }
        }
    }

    pub fn select_previous_value(&mut self, option: SettingOption) {
        match option {
            SettingOption::Speed => self.speed = self.speed.cycle(-1),
            SettingOption::Music => self.music_volume = self.music_volume.saturating_sub(1),
            SettingOption::Effects => self.effects_volume = self.effects_volume.saturating_sub(1),
            SettingOption::Language => self.language.toggle(),
            SettingOption::Fullscreen => self.fullscreen = self.fullscreen.map(|on| !on),
            SettingOption::ItemFrequency => {
                self.item_frequency = self.item_frequency.previous();
            }
        }
    }
}

#[derive(Clone)]
pub struct SettingsMenuState {
    pub(crate) selected_option: SettingOption,
    pub(crate) dragging: Option<SettingOption>,
}

impl Default for SettingsMenuState {
    fn default() -> Self {
        Self {
            selected_option: SettingOption::Fullscreen,
            dragging: None,
        }
    }
}

impl SettingsMenuState {
    pub fn selected_option(&self) -> SettingOption {
        self.selected_option
    }

    pub fn skip_disabled(&mut self, settings: &GameSettings, previous: bool) {
        if self.selected_option == SettingOption::Fullscreen && settings.fullscreen.is_none() {
            if previous {
                self.select_previous();
            } else {
                self.select_next();
            }
        }
    }

    pub fn select_next(&mut self) {
        self.selected_option = self.selected_option.next();
    }

    pub fn select_previous(&mut self) {
        self.selected_option = self.selected_option.previous();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_fullscreen_stays_disabled_in_both_directions() {
        let mut settings = GameSettings {
            fullscreen: None,
            ..Default::default()
        };
        let mut menu = SettingsMenuState::default();
        menu.skip_disabled(&settings, false);
        assert!(menu.selected_option() == SettingOption::ItemFrequency);
        menu.select_previous();
        menu.skip_disabled(&settings, true);
        assert!(menu.selected_option() == SettingOption::Effects);
        settings.select_next_value(SettingOption::Fullscreen);
        assert_eq!(settings.fullscreen, None);
        assert_eq!(
            settings.value_label(SettingOption::Fullscreen),
            "Nicht verfügbar"
        );
        settings.select_next_value(SettingOption::Language);
        settings.select_previous_value(SettingOption::Fullscreen);
        assert_eq!(
            settings.value_label(SettingOption::Fullscreen),
            "Unavailable"
        );
    }

    #[test]
    fn speed_defaults_to_normal_and_wraps_in_both_directions() {
        let mut settings = GameSettings::default();
        assert_eq!(settings.speed, GameSpeed::Normal);
        for expected in [GameSpeed::Fast, GameSpeed::Slow, GameSpeed::Normal] {
            settings.select_next_value(SettingOption::Speed);
            assert_eq!(settings.speed, expected);
        }
        for expected in [GameSpeed::Slow, GameSpeed::Fast, GameSpeed::Normal] {
            settings.select_previous_value(SettingOption::Speed);
            assert_eq!(settings.speed, expected);
        }
    }

    #[test]
    fn toggles_filter_board_and_grill_drops_even_when_all_are_off() {
        let mut settings = GameSettings::default();
        for item in POWER_UP_CATALOG {
            assert!(settings.enabled_items.contains(&item.power_up));
            if item.power_up != PowerUp::Kenner {
                settings.toggle_item(item.power_up);
            }
        }
        // Force a drop on every live brick so the test is deterministic.
        let mut entities = crate::world::GameEntities::new(0, 12, &settings.enabled_items);
        for block in entities.blocks.iter().flatten().filter(|b| b.hits_left > 0) {
            assert!(block.power_up == Some(PowerUp::Kenner));
        }
        settings.toggle_item(PowerUp::Kenner);
        entities.recalculate_power_ups(10, &settings.enabled_items);
        assert!(
            entities
                .blocks
                .iter()
                .flatten()
                .all(|b| b.power_up.is_none())
        );
        settings.toggle_item(PowerUp::Pool);
        entities.recalculate_power_ups(12, &settings.enabled_items);
        assert!(
            entities
                .blocks
                .iter()
                .flatten()
                .filter(|b| b.hits_left > 0)
                .all(|b| b.power_up == Some(PowerUp::Pool))
        );
    }

    #[test]
    fn language_defaults_to_german_and_switches_both_ways() {
        let mut settings = GameSettings::default();
        let option = SettingOption::Speed.next();
        assert_eq!(option, SettingOption::Language);
        assert_eq!(settings.value_label(option), "Deutsch");
        settings.select_next_value(option);
        assert_eq!(settings.value_label(option), "English");
        assert_eq!(settings.value_label(SettingOption::Fullscreen), "OFF");
        settings.select_previous_value(option);
        assert_eq!(settings.language, Language::German);
        assert_eq!(settings.value_label(SettingOption::Fullscreen), "AUS");
        assert_eq!(option.next(), SettingOption::Music);
    }

    #[test]
    fn item_frequency_cycles_in_both_directions() {
        let mut settings = GameSettings::default();

        settings.select_next_value(SettingOption::ItemFrequency);
        assert!(settings.item_frequency == ItemFrequency::High);

        settings.select_next_value(SettingOption::ItemFrequency);
        assert!(settings.item_frequency == ItemFrequency::Low);

        settings.select_previous_value(SettingOption::ItemFrequency);
        assert!(settings.item_frequency == ItemFrequency::High);
    }
}
