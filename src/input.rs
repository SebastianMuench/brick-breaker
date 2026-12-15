use macroquad::input::{
    KeyCode, MouseButton, TouchPhase, is_key_down, is_key_pressed, is_mouse_button_down,
    is_mouse_button_released, mouse_position, touches,
};

#[derive(Clone, Copy, Default)]
pub struct PlayerInput {
    pub left: bool,
    pub right: bool,
    /// Paddle center in world coordinates.
    pub target_x: Option<f32>,
    pub release_ball: bool,
}

#[derive(Clone, Default)]
pub struct PlayerControls {
    dragging: bool,
    input: PlayerInput,
}

impl PlayerControls {
    pub fn capture(&mut self, pressed: bool) {
        self.dragging |= pressed;
        if self.dragging && touches().iter().any(|t| t.phase == TouchPhase::Cancelled) {
            self.dragging = false;
        }
        let release = is_key_pressed(KeyCode::Space)
            || (self.dragging && is_mouse_button_released(MouseButton::Left));
        self.dragging &= is_mouse_button_down(MouseButton::Left);
        self.record(PlayerInput {
            left: is_key_down(KeyCode::Left),
            right: is_key_down(KeyCode::Right),
            target_x: self
                .dragging
                .then(|| crate::draw::paddle_target(mouse_position().0)),
            release_ball: release,
        });
    }

    // A browser frame can span zero or multiple simulation ticks.
    fn record(&mut self, mut input: PlayerInput) {
        input.release_ball |= self.input.release_ball;
        self.input = input;
    }

    pub fn next_tick(&mut self) -> PlayerInput {
        let input = self.input;
        self.input.release_ball = false;
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_survives_frames_without_ticks_and_fires_only_once() {
        let mut controls = PlayerControls::default();
        controls.record(PlayerInput {
            release_ball: true,
            left: true,
            ..Default::default()
        });
        controls.record(PlayerInput {
            right: true,
            ..Default::default()
        });
        let first = controls.next_tick();
        assert!(first.release_ball && first.right && !first.left);
        let second = controls.next_tick();
        assert!(!second.release_ball && second.right);
    }
}
