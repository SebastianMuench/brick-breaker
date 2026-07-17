#[derive(Copy, Clone, PartialEq, Eq)]
pub enum MenuOption {
    Play,
    Settings,
    ItemOverview,
    Exit,
}

impl MenuOption {
    // it seems you cannot iterate over enum variants in rust, so we need to define this manually
    pub const ALL: [Self; 4] = [Self::Play, Self::Settings, Self::ItemOverview, Self::Exit];

    pub fn label(self) -> &'static str {
        match self {
            MenuOption::Play => "Play",
            MenuOption::Settings => "Settings",
            MenuOption::ItemOverview => "Item Overview",
            MenuOption::Exit => "Exit",
        }
    }

    // this way we don't need to track index or some stuff like this - i kinda like it
    pub fn next(&self) -> Self {
        match self {
            MenuOption::Play => MenuOption::Settings,
            MenuOption::Settings => MenuOption::ItemOverview,
            MenuOption::ItemOverview => MenuOption::Exit,
            MenuOption::Exit => MenuOption::Play,
        }
    }

    pub fn previous(&self) -> Self {
        match self {
            MenuOption::Play => MenuOption::Exit,
            MenuOption::Settings => MenuOption::Play,
            MenuOption::ItemOverview => MenuOption::Settings,
            MenuOption::Exit => MenuOption::ItemOverview,
        }
    }
}
