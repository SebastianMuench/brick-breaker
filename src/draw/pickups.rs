use crate::{game::GameTextures, power_ups::PowerUp};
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
            let size = match display {
                Display::Gallery { .. } => {
                    texture.size() * (height / texture.height()).min(76. / texture.width())
                }
                Display::Falling { .. } => Vec2::from(kind.info().size),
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
