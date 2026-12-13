#[derive(Copy, Clone)]
pub enum GameState {
    Menu,
    ItemOverview,
    Settings,
    Playing,
    Pause,
    LevelCleared,
    GameOver,
    GameWon,
}
