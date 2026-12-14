use super::arcade::*;
use crate::{game::GameEntities, levels::LEVEL_COUNT, menu::ResultAction};
use macroquad::prelude::*;

const PLAY: Rect = Rect::new(-138., 61., 276., 52.);
const MENU: Rect = Rect::new(-138., 130., 276., 52.);
pub fn action_at(point: Vec2) -> Option<ResultAction> {
    let p = camera(viewport()).screen_to_world(point);
    if PLAY.contains(p) {
        Some(ResultAction::Play)
    } else if MENU.contains(p) {
        Some(ResultAction::Menu)
    } else {
        None
    }
}

const CUP: &[&str] = &[
    "   ++++++++++++   ",
    "   #oooooooooo#   ",
    "####o+ooooooox####",
    "o  #o+ooooooox#  o",
    "o  #o+oo++ooox#  o",
    "xo #ooo++++oox# ox",
    " xo#oooo++ooox#ox ",
    "  xx#ooooooox#xx  ",
    "    x#ooooox#x    ",
    "     xx###xxx     ",
    "       #ox        ",
    "       #ox        ",
    "      ##oox       ",
    "    +++++#####    ",
    "   xxxxxxxxxxxx   ",
    "   xoo++++++oox   ",
    "   xxxxxxxxxxxx   ",
];

const HEART: &[&str] = &[
    "  ####     ####  ",
    " #oooo#   #oooo# ",
    "#o++ooo# #oooooo#",
    "#o+oooo# #oooooox",
    "#ooooo# #ooooooox",
    "#oooo# #oooooooox",
    "xooooo# #ooooooxx",
    " xooooo# #ooooxx ",
    "  xoooo# #oooxx  ",
    "   xoo# #oooxx   ",
    "    x# #oooxx    ",
    "     x# #oxx     ",
    "      x# xx      ",
    "       x x       ",
];

fn emblem(won: bool, accent: Color, shadow: Color, t: f32) {
    let sprite = if won { CUP } else { HEART };
    let y = -132. + (t * 2.8).sin() * 3.;
    for (row, line) in sprite.iter().enumerate() {
        for (col, pixel) in line.bytes().enumerate() {
            let color = match pixel {
                b'+' => WHITE,
                b'#' => {
                    if won {
                        color_u8!(255, 237, 142, 255)
                    } else {
                        color_u8!(255, 161, 152, 255)
                    }
                }
                b'o' => accent,
                b'x' => shadow,
                _ => continue,
            };
            draw_rectangle(
                (col as f32 - line.len() as f32 / 2.) * 6.,
                y + (row as f32 - sprite.len() as f32 / 2.) * 6.,
                6.,
                6.,
                color,
            );
        }
    }
    for (dx, dy) in [(-84., -20.), (74., 4.), (-63., 29.), (91., -39.)] {
        let r = 5. + 2. * (t * 4. + dx).sin();
        draw_rectangle(dx - r, y + dy - 1.5, 2. * r, 3., accent);
        draw_rectangle(dx - 1.5, y + dy - r, 3., 2. * r, accent);
    }
}

fn button(
    rect: Rect,
    title: &str,
    key: &str,
    fill: Color,
    shadow: Color,
    text: Color,
    hover: bool,
) {
    let mid = button_face(rect, fill, shadow, hover);
    if !key.is_empty() {
        draw_rectangle(53., mid - 12., 68., 24., Color::new(0., 0., 0., 0.14));
        label(key, 87., mid, 19, text);
    }
    label(title, -39., mid, 27, text);
}

pub fn draw_result(entities: &GameEntities, won: bool, selected: ResultAction) {
    let t = get_time() as f32;
    backdrop(won, t);
    let (title, action, accent, shadow) = if won {
        (
            "VICTORY!",
            "Play again",
            ARCADE_GOLD,
            color_u8!(193, 99, 21, 255),
        )
    } else {
        (
            "GAME OVER",
            "Retry level",
            CORAL,
            color_u8!(167, 41, 71, 255),
        )
    };
    emblem(won, accent, shadow, t);
    label(title, 0., -27., 62, shadow);
    label(title, 0., -31., 62, accent);
    let summary = if won {
        format!("All {LEVEL_COUNT} levels cleared!")
    } else {
        let left = entities
            .blocks
            .iter()
            .flatten()
            .filter(|b| b.hits_left > 0)
            .count();
        let noun = if left == 1 { "block" } else { "blocks" };
        format!(
            "Level {} of {LEVEL_COUNT}   /   {left} {noun} left",
            entities.level + 1
        )
    };
    label(&summary, 0., 20., 23, WHITE);
    let hovered = action_at(mouse_position().into());
    let focus = match selected {
        ResultAction::Play => PLAY,
        ResultAction::Menu => MENU,
    };
    cursor(focus);
    button(
        PLAY,
        action,
        if selected == ResultAction::Play {
            "ENTER"
        } else {
            ""
        },
        accent,
        shadow,
        INK,
        hovered == Some(ResultAction::Play),
    );
    button(
        MENU,
        "Main menu",
        if selected == ResultAction::Menu {
            "ENTER"
        } else {
            "ESC"
        },
        color_u8!(51, 57, 90, 255),
        BLACK,
        WHITE,
        hovered == Some(ResultAction::Menu),
    );
}
