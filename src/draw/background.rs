use crate::{WORLD_H, WORLD_W, levels::LEVEL_COUNT};
use macroquad::prelude::*;

// Repeated paths share a single GPU texture.
const COUCHES: &str = "assets/room-couches.png";
const ROOMS: [&str; LEVEL_COUNT] = [COUCHES, COUCHES, COUCHES];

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
    pub fn draw(&self, level: usize, time: f32) {
        set_default_camera();
        let t = &self.0[level];
        let screen = vec2(screen_width(), screen_height());
        let size = t.size() * (screen.x / t.width()).max(screen.y / t.height());
        let origin = (screen - size) * 0.5;
        draw_texture_ex(
            t,
            origin.x,
            origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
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
