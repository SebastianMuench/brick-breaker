#[derive(Copy, Clone)]
pub enum GameState {
    Menu,
    ItemOverview,
    Playing,
    Pause,
    GameOver,
    GameWon,
}
