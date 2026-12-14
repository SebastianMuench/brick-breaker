use crate::{entities::PowerUp, settings::SettingsMenuState};

pub const GALLERY_COLUMNS: usize = 3;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum MenuOption {
    Play,
    Settings,
    ItemOverview,
    #[cfg(not(target_arch = "wasm32"))]
    Exit,
}

impl MenuOption {
    // it seems you cannot iterate over enum variants in rust, so we need to define this manually
    #[cfg(target_arch = "wasm32")]
    pub const ALL: [Self; 3] = [Self::Play, Self::Settings, Self::ItemOverview];
    #[cfg(not(target_arch = "wasm32"))]
    pub const ALL: [Self; 4] = [Self::Play, Self::Settings, Self::ItemOverview, Self::Exit];

    pub fn label(self) -> &'static str {
        match self {
            MenuOption::Play => "Play",
            MenuOption::Settings => "Settings",
            MenuOption::ItemOverview => "Item Overview",
            #[cfg(not(target_arch = "wasm32"))]
            MenuOption::Exit => "Exit",
        }
    }

    fn offset(self, delta: usize) -> Self {
        let index = Self::ALL.iter().position(|&item| item == self).unwrap();
        Self::ALL[(index + delta) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy)]
pub struct ItemInfo {
    pub power_up: PowerUp,
    pub name: &'static str,
    pub description: &'static str,
}

pub const POWER_UP_CATALOG: [ItemInfo; 14] = [
    ItemInfo {
        power_up: PowerUp::ExtraBall,
        name: "Extra Ball",
        description: "Adds another ball to the playing field.",
    },
    ItemInfo {
        power_up: PowerUp::PaddleExpand,
        name: "Paddle Expand",
        description: "Temporarily gives you a much wider paddle.",
    },
    ItemInfo {
        power_up: PowerUp::RainbowMode,
        name: "Rainbow Mode",
        description: "Covers the game in a shifting rainbow of colors.",
    },
    ItemInfo {
        power_up: PowerUp::FireBall,
        name: "Fire Ball",
        description: "Sets every ball on fire so it burns through blocks.",
    },
    ItemInfo {
        power_up: PowerUp::BeerFountain,
        name: "Beer Fountain",
        description: "Turns your bottle upright and blasts balls upward.",
    },
    ItemInfo {
        power_up: PowerUp::StickyPaddle,
        name: "Sticky Paddle",
        description: "Catches balls on the paddle. Lift finger or press Space.",
    },
    ItemInfo {
        power_up: PowerUp::Grill,
        name: "Grill",
        description: "Fires up the blocks and turns them into hot charcoal.",
    },
    ItemInfo {
        power_up: PowerUp::Cowbell,
        name: "Cowbell",
        description: "Skall! Three Yachter toasts knock balls upward.",
    },
    ItemInfo {
        power_up: PowerUp::PartyBox,
        name: "JBL PartyBox 300",
        description: "Eight bass waves briefly slow the balls they touch.",
    },
    ItemInfo {
        power_up: PowerUp::Pool,
        name: "Pool",
        description: "Rising water bounces balls back for eight seconds.",
    },
    ItemInfo {
        power_up: PowerUp::Beamer,
        name: "Beamer",
        description: "Mirrors balls for 12s. Only catch the real ones.",
    },
    ItemInfo {
        power_up: PowerUp::Kenner,
        name: "KENNER!",
        description: "Wer sieht noch was? KENNER! Takes over your paddle.",
    },
    ItemInfo {
        power_up: PowerUp::LavaLamp,
        name: "Lava Lamp",
        description: "Glowing lava blobs rise from your paddle and damage bricks.",
    },
    ItemInfo {
        power_up: PowerUp::VerraeterAnBord,
        name: "Verräter an Bord!",
        description: "Pick the mutineer to unleash the Kraken on a row of bricks.",
    },
];

#[derive(Clone)]
pub struct MainMenuState {
    pub(crate) selected_option: MenuOption,
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {
            selected_option: MenuOption::Play,
        }
    }
}

impl MainMenuState {
    pub fn selected_option(&self) -> MenuOption {
        self.selected_option
    }

    pub fn select_next(&mut self) {
        self.selected_option = self.selected_option.offset(1);
    }

    pub fn select_previous(&mut self) {
        self.selected_option = self.selected_option.offset(MenuOption::ALL.len() - 1);
    }
}

#[derive(Clone, Default)]
pub struct GalleryState {
    pub(crate) selected_index: usize,
}

impl GalleryState {
    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn selected_item(&self) -> &'static ItemInfo {
        &POWER_UP_CATALOG[self.selected_index]
    }

    pub fn move_left(&mut self) {
        if !self.selected_index.is_multiple_of(GALLERY_COLUMNS) {
            self.selected_index -= 1;
        }
    }

    pub fn move_right(&mut self) {
        let next_item = self.selected_index + 1;

        if next_item < POWER_UP_CATALOG.len() && !next_item.is_multiple_of(GALLERY_COLUMNS) {
            self.selected_index = next_item;
        }
    }

    pub fn move_up(&mut self) {
        self.selected_index = self.selected_index.saturating_sub(GALLERY_COLUMNS);
    }

    pub fn move_down(&mut self) {
        let next_item = self.selected_index + GALLERY_COLUMNS;

        if self.selected_index / GALLERY_COLUMNS < (POWER_UP_CATALOG.len() - 1) / GALLERY_COLUMNS {
            self.selected_index = next_item.min(POWER_UP_CATALOG.len() - 1);
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ResultAction {
    #[default]
    Play,
    Menu,
}

impl ResultAction {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::Play => Self::Menu,
            Self::Menu => Self::Play,
        };
    }
}

#[derive(Clone, Default)]
pub struct UiState {
    pub result: ResultAction,
    pub main_menu: MainMenuState,
    pub gallery: GalleryState,
    pub settings_menu: SettingsMenuState,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_navigation_stays_inside_the_grid() {
        let mut gallery = GalleryState::default();

        gallery.move_left();
        gallery.move_up();
        assert_eq!(gallery.selected_index(), 0);

        gallery.move_right();
        gallery.move_down();
        assert_eq!(gallery.selected_index(), 4);

        gallery.move_right();
        gallery.move_down();
        gallery.move_right();
        assert_eq!(gallery.selected_index(), 8);
    }

    #[test]
    fn gallery_can_reach_the_pool_and_beamer() {
        let mut gallery = GalleryState::default();
        for _ in 0..3 {
            gallery.move_down();
        }
        assert!(matches!(gallery.selected_item().power_up, PowerUp::Pool));
        gallery.move_right();
        assert!(matches!(gallery.selected_item().power_up, PowerUp::Beamer));
    }

    #[test]
    fn gallery_can_reach_the_partybox_and_kenner() {
        let mut gallery = GalleryState::default();

        gallery.move_down();
        gallery.move_down();
        assert_eq!(gallery.selected_index(), 6);

        gallery.move_right();
        gallery.move_right();
        assert!(matches!(
            gallery.selected_item().power_up,
            PowerUp::PartyBox
        ));
        gallery.move_down();
        assert!(matches!(gallery.selected_item().power_up, PowerUp::Kenner));
    }

    #[test]
    fn last_row_has_lamp_and_pirates() {
        for selected_index in 9..12 {
            let mut gallery = GalleryState { selected_index };
            gallery.move_down();
            assert_eq!(gallery.selected_index(), (selected_index + 3).min(13));
            gallery.move_right();
            gallery.move_down();
            assert!(gallery.selected_item().power_up == PowerUp::VerraeterAnBord);
            gallery.move_left();
            assert!(gallery.selected_item().power_up == PowerUp::LavaLamp);
        }
    }
}
