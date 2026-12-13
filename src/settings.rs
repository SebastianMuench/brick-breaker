#[derive(Copy, Clone, PartialEq, Eq)]
pub enum SettingOption {
    Fullscreen,
    ItemFrequency,
}

impl SettingOption {
    pub const ALL: [Self; 2] = [Self::Fullscreen, Self::ItemFrequency];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fullscreen => "Fullscreen",
            Self::ItemFrequency => "Item Frequency",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Fullscreen => Self::ItemFrequency,
            Self::ItemFrequency => Self::Fullscreen,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Self::Fullscreen => Self::ItemFrequency,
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
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Normal => "NORMAL",
            Self::High => "HIGH",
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

#[derive(Clone)]
pub struct GameSettings {
    pub fullscreen: bool,
    pub item_frequency: ItemFrequency,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            item_frequency: ItemFrequency::Normal,
        }
    }
}

impl GameSettings {
    pub fn value_label(&self, option: SettingOption) -> &'static str {
        match option {
            SettingOption::Fullscreen => {
                if self.fullscreen {
                    "ON"
                } else {
                    "OFF"
                }
            }
            SettingOption::ItemFrequency => self.item_frequency.label(),
        }
    }

    pub fn select_next_value(&mut self, option: SettingOption) {
        match option {
            SettingOption::Fullscreen => self.fullscreen = !self.fullscreen,
            SettingOption::ItemFrequency => {
                self.item_frequency = self.item_frequency.next();
            }
        }
    }

    pub fn select_previous_value(&mut self, option: SettingOption) {
        match option {
            SettingOption::Fullscreen => self.fullscreen = !self.fullscreen,
            SettingOption::ItemFrequency => {
                self.item_frequency = self.item_frequency.previous();
            }
        }
    }
}

#[derive(Clone)]
pub struct SettingsMenuState {
    pub(crate) selected_option: SettingOption,
}

impl Default for SettingsMenuState {
    fn default() -> Self {
        Self {
            selected_option: SettingOption::Fullscreen,
        }
    }
}

impl SettingsMenuState {
    pub fn selected_option(&self) -> SettingOption {
        self.selected_option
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
