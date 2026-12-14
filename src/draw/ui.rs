use macroquad::{
    camera::{Camera2D, set_camera},
    color::{Color, WHITE, YELLOW},
    math::{Rect, Vec2},
    shapes::draw_rectangle,
    text::{draw_text, measure_text},
    window::{screen_height, screen_width},
};

// Scale pause and level messages to fit small canvases.
fn ui_scale() -> f32 {
    (screen_width() / 600.0)
        .min(screen_height() / 480.0)
        .clamp(0.01, 1.0)
}

fn ui_width() -> f32 {
    screen_width() / ui_scale()
}
fn ui_height() -> f32 {
    screen_height() / ui_scale()
}

pub fn set_ui_camera() {
    set_camera(&Camera2D {
        target: Vec2::new(ui_width() / 2., ui_height() / 2.),
        zoom: Vec2::new(2. / ui_width(), 2. / ui_height()),
        ..Default::default()
    });
}

pub fn pause_button() -> Rect {
    Rect::new(screen_width() - 48., 0., 48., 48.)
}

pub fn draw_pause_button() {
    let button = pause_button();
    draw_rectangle(button.x + 5., 5., 38., 38., Color::new(0., 0., 0., 0.75));
    for x in [button.x + 16., button.x + 27.] {
        draw_rectangle(x, 14., 5., 20., WHITE);
    }
}

fn draw_centered_text(text: &str, font_size: u16, color: Color) {
    // Optional: draw a semi-transparent background overlay to make the text pop
    draw_rectangle(
        0.0,
        0.0,
        ui_width(),
        ui_height(),
        Color::new(0.0, 0.0, 0.0, 0.5),
    );

    let dimensions = measure_text(text, None, font_size, 1.0);
    let x = (ui_width() - dimensions.width) / 2.0;
    let y = (ui_height() - dimensions.height) / 2.0 + dimensions.offset_y;
    draw_text(text, x, y, font_size as f32, color);
}

pub fn draw_level_cleared(level: usize) {
    draw_centered_text(
        &format!("Level {level} clear! Tap or press Space"),
        30,
        YELLOW,
    );
}

pub fn draw_pause(level: usize) {
    draw_centered_text(&format!("Level {level} paused - Tap or press P"), 30, WHITE);
}
