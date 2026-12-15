use super::arcade::*;
use crate::settings::Language;
use crate::{levels::LEVEL_COUNT, menu::ResultAction, world::GameEntities};
use macroquad::prelude::*;

const PLAY: Rect = Rect::new(-138., 61., 276., 52.);
const MENU: Rect = Rect::new(-138., 130., 276., 52.);
fn actions() -> (Rect, Rect) {
    if layout() == Layout::Wide {
        (
            Rect::new(-138., 2., 276., 51.),
            Rect::new(-138., 69., 276., 51.),
        )
    } else {
        (PLAY, MENU)
    }
}
pub fn action_at(point: Vec2) -> Option<ResultAction> {
    let p = camera(viewport()).screen_to_world(point);
    let (play, menu) = actions();
    if play.contains(p) {
        Some(ResultAction::Play)
    } else if menu.contains(p) {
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
    if crate::touch_layout() {
        label(title, 0., mid, 25, text);
        return;
    }
    if !key.is_empty() {
        draw_rectangle(53., mid - 12., 68., 24., Color::new(0., 0., 0., 0.14));
        label(key, 87., mid, 19, text);
    }
    label(title, -39., mid, 27, text);
}

pub fn draw_result(entities: &GameEntities, won: bool, selected: ResultAction, lang: Language) {
    let t = get_time() as f32;
    backdrop(won, t);
    let (title, action, accent, shadow) = if won {
        (
            lang.pick("SIEG!", "VICTORY!"),
            lang.pick("Nochmal", "Play again"),
            ARCADE_GOLD,
            color_u8!(193, 99, 21, 255),
        )
    } else {
        (
            lang.pick("VERLOREN", "GAME OVER"),
            lang.pick("Level neu", "Retry level"),
            CORAL,
            color_u8!(167, 41, 71, 255),
        )
    };
    let wide = layout() == Layout::Wide;
    if !wide {
        emblem(won, accent, shadow, t);
    }
    let y = if wide { -93. } else { -31. };
    let size = if crate::touch_layout() { 47 } else { 62 };
    label(title, 0., y + 4., size, shadow);
    label(title, 0., y, size, accent);
    let summary = if won {
        match lang {
            Language::German => format!("Alle {LEVEL_COUNT} Level geschafft!"),
            Language::English => format!("All {LEVEL_COUNT} levels cleared!"),
        }
    } else {
        let left = entities
            .blocks
            .iter()
            .flatten()
            .filter(|b| b.hits_left > 0)
            .count();
        let level = entities.level + 1;
        match lang {
            Language::German => {
                let noun = if left == 1 { "Stein" } else { "Steine" };
                format!("Level {level}/{LEVEL_COUNT}   /   Noch {left} {noun}")
            }
            Language::English => {
                let noun = if left == 1 { "block" } else { "blocks" };
                format!("Level {level} of {LEVEL_COUNT}   /   {left} {noun} left")
            }
        }
    };
    label(
        &summary,
        0.,
        if wide { -40. } else { 20. },
        if crate::touch_layout() { 20 } else { 23 },
        WHITE,
    );
    let hovered = action_at(mouse_position().into());
    let (play, menu) = actions();
    let focus = match selected {
        ResultAction::Play => play,
        ResultAction::Menu => menu,
    };
    cursor(focus);
    button(
        play,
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
        menu,
        lang.pick("Hauptmenü", "Main menu"),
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
