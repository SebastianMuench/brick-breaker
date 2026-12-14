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
            let (texture, source) = match (display, &textures.mobile_pickups, mobile_frame(kind)) {
                (Display::Falling { .. }, Some(sheet), Some(frame)) => (sheet, Some(frame)),
                _ => (texture, None),
            };
            draw_texture_ex(
                texture,
                pos.x,
                pos.y,
                tint,
                DrawTextureParams {
                    dest_size: Some(size),
                    source,
                    ..Default::default()
                },
            );
        }
    }
}

// Left to right in mobile-pickups.png. Animated items keep their own renderers.
fn mobile_frame(kind: PowerUp) -> Option<Rect> {
    let index = match kind {
        PowerUp::ExtraBall => 0,
        PowerUp::PaddleExpand => 1,
        PowerUp::StickyPaddle => 2,
        PowerUp::Grill => 3,
        PowerUp::BeerFountain => 4,
        PowerUp::ElDorado => 5,
        PowerUp::VerraeterAnBord => 6,
        _ => return None,
    };
    Some(Rect::new(index as f32 * 24., 0., 24., 24.))
}
