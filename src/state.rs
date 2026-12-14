#[derive(Copy, Clone)]
pub enum GameState {
    Menu,
    ItemOverview,
    Settings,
    Playing,
    Minigame(crate::minigames::Minigame),
    Pause,
    LevelCleared,
    GameOver,
    GameWon,
}
