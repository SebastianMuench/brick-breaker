#[derive(Copy, Clone)]
pub enum GameState {
    Menu,
    ItemOverview,
    Settings,
    Playing,
    Pirates(crate::pirates::Challenge),
    Pause,
    LevelCleared,
    GameOver,
    GameWon,
}
