use super::arcade::*;
use crate::menu::PauseAction;
use macroquad::prelude::*;

pub fn set_ui_camera() {
    set_camera(&camera(viewport()));
}

pub fn pause_button() -> Rect {
    Rect::new(screen_width() - 48., 0., 48., 48.)
}
pub fn draw_pause_button() {
    let x = pause_button().x + 6.;
    button_face(Rect::new(x, 5., 36., 34.), ARCADE_GOLD, AMBER, false);
    for dx in [10., 21.] {
        draw_rectangle(x + dx, 14., 5., 16., INK);
    }
}

// Include five units of padding on each side.
pub(super) const HUD_WIDTH: i32 = 142;
pub(super) const HUD_HEIGHT: i32 = 30;

pub fn hud(level: usize, remaining: usize, h: &crate::power_ups::heroes::HeroEffects) {
    let screen = vec2(screen_width(), screen_height());
    let extent = screen * (crate::WORLD_H / screen.x.min(screen.y));
    set_camera(&Camera2D {
        target: extent / 2.,
        zoom: vec2(2. / extent.x, 2. / extent.y),
        ..Default::default()
    });
    let mut x = 142.;
    for (name, value, suffix) in [
        ("PULL", h.magnet.ceil() as u8, "s"),
        ("PIERCE", h.pierce, ""),
        ("GOLD", h.gold, ""),
        ("AUTO", h.auto.ceil() as u8, "s"),
    ] {
        if value > 0 {
            draw_rectangle(x, 5., 72., 20., INK);
            label(
                &format!("{name} {value}{suffix}"),
                x + 36.,
                15.,
                14,
                ARCADE_GOLD,
            );
            x += 74.;
        }
    }
    let y = 5.;
    draw_rectangle(5., y, 132., 20., INK);
    draw_rectangle(6., y + 1., 60., 18., ARCADE_GOLD);
    label(
        &format!("LV {level} / {}", crate::levels::LEVEL_COUNT),
        36.,
        y + 10.,
        15,
        INK,
    );
    label(&format!("{remaining:02} LEFT"), 101., y + 10., 15, WHITE);
}

fn panel(level: usize, title: &str, height: f32) {
    let view = viewport();
    draw_rectangle(view.x, view.y, view.w, view.h, Color { a: 0.48, ..INK });
    let top = -height / 2.;
    button_face(Rect::new(-183., top, 366., height), INK, BLACK, false);
    label(&format!("LEVEL {level}"), 0., top + 28., 23, MUTED);
    pixel_title(title, top + 57., 5.);
}

pub fn draw_level_cleared(level: usize) {
    panel(level, "LEVEL CLEAR", 178.);
    let y = button_face(Rect::new(-139., 32., 278., 36.), ARCADE_GOLD, AMBER, false);
    label("SPACE / TAP TO CONTINUE", 0., y, 21, INK);
}

fn pause_rows() -> impl Iterator<Item = (PauseAction, Rect)> {
    PauseAction::ALL
        .into_iter()
        .enumerate()
        .map(|(i, action)| (action, Rect::new(-139., -46. + i as f32 * 62., 278., 49.)))
}

fn pause_choice(point: Vec2) -> Option<PauseAction> {
    pause_rows().find_map(|(action, rect)| rect.contains(point).then_some(action))
}

pub fn pause_at(point: Vec2) -> Option<PauseAction> {
    pause_choice(camera(viewport()).screen_to_world(point))
}

pub fn draw_pause(level: usize, selected: PauseAction) {
    panel(level, "PAUSED", 320.);
    let hover = pause_at(mouse_position().into());
    for (action, rect) in pause_rows() {
        let (y, color) = menu_button(rect, selected == action, hover == Some(action));
        label(action.label(), 0., y, 27, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PauseAction::*;

    #[test]
    fn pause_navigation_wraps_in_button_order() {
        assert_eq!(Resume.offset(-1), Menu);
        assert_eq!(Menu.offset(1), Resume);
        assert_eq!(Resume.offset(1), Restart);
        assert_eq!(Menu.offset(-1), Restart);
    }

    #[test]
    fn pause_only_accepts_presses_on_buttons() {
        assert_eq!(pause_choice(vec2(0., -22.)), Some(Resume));
        assert_eq!(pause_choice(vec2(0., 40.)), Some(Restart));
        assert_eq!(pause_choice(vec2(0., 102.)), Some(Menu));
        assert_eq!(pause_choice(vec2(0., 10.)), None);
        assert_eq!(pause_choice(vec2(150., 40.)), None);
    }
}
