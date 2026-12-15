use crate::{assets::GameTextures, power_ups::PowerUp};
use macroquad::prelude::*;

pub enum Display {
    Gallery { lit: bool },
    Falling { tint: Color },
}

/// Gallery previews and falling pickups share the same animation dispatch.
pub fn draw(
    textures: &GameTextures,
    kind: PowerUp,
    center: Vec2,
    height: f32,
    time: f32,
    display: Display,
) {
    let texture = textures.power_up(kind);
    let tint = match display {
        Display::Gallery { lit: false } => Color::new(0.65, 0.65, 0.75, 0.6),
        Display::Gallery { lit: true } => WHITE,
        Display::Falling { tint } => tint,
    };
    match kind {
        PowerUp::PartyBox if !matches!(display, Display::Gallery { lit: false }) => {
            super::partybox::draw_speaker(texture, center, height, time);
        }
        PowerUp::LavaLamp => {
            let lamp_tint = if matches!(display, Display::Falling { .. }) {
                WHITE
            } else {
                tint
            };
            super::lava_lamp::draw_lamp(texture, center, height, time, lamp_tint);
        }
        _ => {
            let (texture, size) = match display {
                Display::Gallery { .. } => (
                    texture,
                    texture.size() * (height / texture.height()).min(76. / texture.width()),
                ),
                Display::Falling { .. } => match textures.pickups.mobile(kind) {
                    Some(icon) => (icon, mobile_size(icon.size(), super::board_aspect())),
                    None => (texture, Vec2::from(kind.info().size)),
                },
            };
            let pos = center - size / 2.;
            draw_texture_ex(
                texture,
                pos.x,
                pos.y,
                tint,
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
        }
    }
}

// Keep the artwork proportional on a stretched board without changing
// its area in world units or the catalog's collision bounds.
fn mobile_size(size: Vec2, aspect: f32) -> Vec2 {
    let scale = aspect.sqrt();
    vec2(size.x / scale, size.y * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_art_keeps_its_proportions_in_both_orientations() {
        let art = vec2(42., 53.);
        for aspect in [320. / 416., 1., 548. / 358.] {
            let size = mobile_size(art, aspect);
            assert!((size.x * aspect / size.y - art.x / art.y).abs() < 0.001);
            assert!((size.x * size.y - art.x * art.y).abs() < 0.001);
        }
    }
}
