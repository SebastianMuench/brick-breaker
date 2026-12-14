#[derive(Copy, Clone)]
pub enum GameState {
    Menu,
    ItemOverview,
    Settings,
    Playing,
    Minigame(crate::minigames::Minigame),
    Pause(crate::menu::PauseAction),
    LevelCleared,
    GameOver,
    GameWon,
}
