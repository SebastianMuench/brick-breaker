use crate::{
    power_ups::{ItemInfo, POWER_UP_CATALOG},
    settings::SettingsMenuState,
};

pub const GALLERY_COLUMNS: usize = 3;
pub const GALLERY_ROWS: usize = 3;
pub const PAGE_SIZE: usize = GALLERY_COLUMNS * GALLERY_ROWS;
pub const PAGE_COUNT: usize = POWER_UP_CATALOG.len().div_ceil(PAGE_SIZE);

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
    pub fn page(&self) -> usize {
        self.selected_index / PAGE_SIZE
    }

    pub fn visible(&self) -> std::ops::Range<usize> {
        let start = self.page() * PAGE_SIZE;
        start..(start + PAGE_SIZE).min(POWER_UP_CATALOG.len())
    }

    pub fn change_page(&mut self, delta: isize) {
        let page = self.page().saturating_add_signed(delta).min(PAGE_COUNT - 1);
        self.selected_index =
            (page * PAGE_SIZE + self.selected_index % PAGE_SIZE).min(POWER_UP_CATALOG.len() - 1);
    }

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PauseAction {
    Resume,
    Restart,
    Menu,
}

impl PauseAction {
    pub const ALL: [Self; 3] = [Self::Resume, Self::Restart, Self::Menu];

    pub fn offset(self, delta: isize) -> Self {
        let index = Self::ALL.iter().position(|&item| item == self).unwrap();
        Self::ALL[(index as isize + delta).rem_euclid(Self::ALL.len() as isize) as usize]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Resume => "Resume",
            Self::Restart => "Restart Level",
            Self::Menu => "Main Menu",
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
    use crate::power_ups::PowerUp;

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
    fn pages_cover_the_catalog_and_clamp_at_the_edges() {
        let mut gallery = GalleryState::default();
        gallery.change_page(-1);
        assert_eq!(gallery.page(), 0);
        let mut seen = Vec::new();
        for page in 0..PAGE_COUNT {
            assert_eq!(gallery.page(), page);
            seen.extend(gallery.visible());
            gallery.change_page(1);
        }
        assert_eq!(seen, (0..POWER_UP_CATALOG.len()).collect::<Vec<_>>());
        assert_eq!(gallery.page(), PAGE_COUNT - 1);
        gallery.selected_index = PAGE_SIZE - 1;
        gallery.change_page(1);
        assert_eq!(
            gallery.selected_index(),
            (2 * PAGE_SIZE).min(POWER_UP_CATALOG.len()) - 1
        );
    }

    #[test]
    fn arrow_keys_cross_pages() {
        let mut gallery = GalleryState {
            selected_index: PAGE_SIZE - 1,
        };
        gallery.move_down();
        assert_eq!(gallery.page(), 1);
        gallery.move_up();
        assert_eq!(gallery.page(), 0);
    }
}
