use crate::{WORLD_H, WORLD_W, levels::LEVEL_COUNT};
use macroquad::prelude::*;

// Repeated paths share a single GPU texture.
const COUCHES: &str = "assets/room-couches.png";
const ROOMS: [&str; LEVEL_COUNT] = [COUCHES; LEVEL_COUNT];

#[derive(Clone)]
pub struct Rooms(Vec<Texture2D>);
impl Rooms {
    pub async fn load() -> Self {
        let mut rooms: Vec<Texture2D> = Vec::new();
        for (i, path) in ROOMS.iter().enumerate() {
            let texture = if let Some(index) = ROOMS[..i].iter().position(|p| p == path) {
                rooms[index].clone()
            } else {
                let t = load_texture(path).await.unwrap();
                t.set_filter(FilterMode::Nearest);
                t
            };
            rooms.push(texture);
        }
        Self(rooms)
    }
    pub fn draw(&self, level: usize, time: f32, heat: f32) {
        set_default_camera();
        let t = &self.0[level];
        let screen = vec2(screen_width(), screen_height());
        let size = t.size() * (screen.x / t.width()).max(screen.y / t.height());
        let origin = (screen - size) * 0.5;
        // Shift only the room texture. All gameplay stays in board coordinates.
        let strips = if heat > 0. { 96 } else { 1 };
        for i in 0..strips {
            let f = i as f32 / strips as f32;
            let shift = heat * screen.y * 0.003 * (f * 52. + time * 5.).sin();
            let top = (screen.y * f).round();
            let bottom = (screen.y * (i + 1) as f32 / strips as f32).round();
            let scale = t.height() / size.y;
            draw_texture_ex(
                t,
                0.,
                top,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(
                        (-origin.x + shift) * scale,
                        (top - origin.y) * scale,
                        screen.x * scale,
                        (bottom - top) * scale,
                    )),
                    dest_size: Some(vec2(screen.x, bottom - top)),
                    ..Default::default()
                },
            );
        }
        if heat > 0. {
            draw_rectangle(
                0.,
                0.,
                screen.x,
                screen.y,
                Color::new(1., 0.35, 0.04, 0.24 * heat),
            );
        }
        if ROOMS[level] == COUCHES {
            for (i, (x, y)) in [
                (0.427, 0.055),
                (0.258, 0.738),
                (0.671, 0.566),
                (0.445, 0.10),
                (0.365, 0.694),
            ]
            .into_iter()
            .enumerate()
            {
                let alpha =
                    (1. - ((time - i as f32 * 1.63).rem_euclid(8.15) - 0.25).abs() * 4.).max(0.);
                if alpha > 0. {
                    let p = origin + size * vec2(x, y);
                    let s = (size.y / 460.).max(1.);
                    let c = Color::new(1., 0.92, 0.65, alpha);
                    draw_rectangle(p.x - 3. * s, p.y - s, 7. * s, s, c);
                    draw_rectangle(p.x, p.y - 4. * s, s, 7. * s, c);
                }
            }
        }
    }
}
pub fn shade() {
    draw_rectangle(
        0.,
        0.,
        WORLD_W,
        WORLD_H,
        Color::new(0.035, 0.035, 0.1, 0.65),
    );
    draw_rectangle_lines(
        0.,
        0.,
        WORLD_W,
        WORLD_H,
        2.,
        Color::new(1., 0.78, 0.4, 0.45),
    );
}
