use super::arcade::*;
use crate::{
    BLOCKS_W,
    game::Game,
    minigames::expedition::*,
    power_ups::heroes::{Hero, targets},
};
use macroquad::prelude::*;

const PAPER: Color = color_u8!(255, 226, 164, 255);
const WOOD: Color = color_u8!(112, 54, 30, 255);
fn cell(i: usize) -> Vec2 {
    let (x, y) = CELLS[i];
    vec2(x as f32 * 32., y as f32 * 56. - 144.)
}
fn card(i: usize) -> Rect {
    Rect::new(-190. + i as f32 * 97., 122., 89., 65.)
}
fn portrait(i: usize) -> Rect {
    let s = (viewport().w / 416.).clamp(1., 1.16);
    Rect::new((-201. + i as f32 * 137.) * s, -115. * s, 128. * s, 246. * s)
}
fn brick(i: usize, g: &Game) -> Rect {
    let width = 400. / g.entities.grid.columns() as f32;
    Rect::new(
        -200. + (i % BLOCKS_W) as f32 * width,
        -155. + (i / BLOCKS_W) as f32 * 33.,
        width,
        33.,
    )
}

fn tap(c: &Challenge, g: &Game, p: Vec2) -> Input {
    let index = match c.phase {
        Phase::Travel => {
            if let Some(i) = (0..19).find(|&i| cell(i).distance(p) < 32.) {
                return Input::Move(i);
            }
            (0..4).find(|&i| card(i).contains(p))
        }
        Phase::Reveal => (0..3).find(|&i| portrait(i).contains(p)),
        Phase::Target => targets(&g.entities).find(|&i| brick(i, g).contains(p)),
        _ => None,
    };
    index.map_or(Input::None, Input::Pick)
}

pub fn input(c: &Challenge, g: &Game, press: Option<Vec2>) -> Input {
    if let Some(p) = press {
        return tap(c, g, camera(viewport()).screen_to_world(p));
    }
    for (key, action) in [
        (KeyCode::Left, Input::Horizontal(-1)),
        (KeyCode::Right, Input::Horizontal(1)),
        (KeyCode::Up, Input::Vertical(-1)),
        (KeyCode::Down, Input::Vertical(1)),
        (KeyCode::Enter, Input::Confirm),
        (KeyCode::Space, Input::Confirm),
    ] {
        if is_key_pressed(key) {
            return action;
        }
    }
    Input::None
}

fn terrain(kind: Terrain) -> (Color, &'static str, [u8; 7]) {
    match kind {
        Terrain::Jungle => (
            color_u8!(38, 136, 82, 255),
            "Dschungel",
            [3, 7, 14, 12, 4, 8, 16],
        ),
        Terrain::River => (
            color_u8!(25, 113, 179, 255),
            "Fluss",
            [1, 2, 4, 8, 28, 28, 24],
        ),
        Terrain::Village => (
            color_u8!(192, 103, 34, 255),
            "Dorf",
            [14, 31, 27, 27, 27, 31, 14],
        ),
    }
}

fn symbol(p: Vec2, bits: [u8; 7], size: f32, color: Color) {
    let a = p - vec2(2.5, 3.5) * size;
    pixels(&bits, a.x, a.y + size, size, INK);
    pixels(&bits, a.x, a.y, size, color);
}

fn island(c: Challenge) {
    pixel_title("EL DORADO", -232., 4.);
    let selected = c.selected_tile();
    for i in 0..19 {
        let p = cell(i);
        let (kind, cost) = c.trek.tile(i);
        let (fill, _, bits) = terrain(kind);
        let legal = c.trek.legal(c.focus, i);
        let edge = if !legal {
            INK
        } else if selected == Some(i) {
            WHITE
        } else {
            ARCADE_GOLD
        };
        draw_poly(p.x, p.y + 3., 6, 37., 30., INK);
        draw_poly(p.x, p.y, 6, 36., 30., edge);
        draw_poly(p.x, p.y, 6, if legal { 31. } else { 34. }, 30., fill);
        for n in 0..11 {
            let x = p.x + ((n * 17 + i * 7) % 46) as f32 - 23.;
            let y = p.y + ((n * 7 + i * 13) % 37) as f32 - 18.;
            let tint = Color { a: 0.23, ..WHITE };
            match kind {
                Terrain::Jungle => {
                    draw_rectangle(x, y, 2., 5., tint);
                    draw_rectangle(x + 2., y - 2., 2., 3., tint);
                }
                Terrain::River => draw_rectangle(x, y, 7., 2., tint),
                Terrain::Village => draw_rectangle(x, y, 5., 4., tint),
            }
        }
        if i == c.trek.pos {
            symbol(p, [14, 14, 4, 31, 14, 10, 27], 5., WOOD);
            pixels(
                &[14, 14, 4, 31, 14, 10, 27],
                p.x - 14.,
                p.y - 20.,
                5.,
                color_u8!(235, 124, 62, 255),
            );
            pixels(&[12, 8, 0, 24, 8, 8, 16], p.x - 14., p.y - 20., 5., PAPER);
        } else {
            if i == TEMPLE {
                for tier in 0..4 {
                    let w = 12. + tier as f32 * 7.;
                    let top = p.y - 24. + 5. * tier as f32;
                    draw_rectangle(p.x - w / 2., top, w, 6., WOOD);
                    draw_rectangle(p.x - w / 2., top, w, 4., ARCADE_GOLD);
                    draw_rectangle(p.x - w / 2., top, 4., 4., PAPER);
                }
                draw_rectangle(p.x - 3., p.y - 14., 6., 10., INK);
            }
            let y = p.y + if i == TEMPLE { 11. } else { 0. };
            symbol(
                vec2(p.x - 9., y),
                bits,
                3.,
                if kind == Terrain::Village {
                    ARCADE_GOLD
                } else {
                    PAPER
                },
            );
            label(&cost.to_string(), p.x + 10., y, 23, WHITE);
        }
    }
    for (i, (kind, n)) in c.trek.hand.into_iter().enumerate() {
        let r = card(i);
        let (color, name, bits) = terrain(kind);
        let x = r.center().x;
        button_face(
            r,
            if i == c.focus {
                ARCADE_GOLD
            } else if n == 0 {
                PANEL
            } else {
                PAPER
            },
            WOOD,
            false,
        );
        if n > 0 {
            draw_rectangle(r.x + 5., r.y + 5., r.w - 10., 33., color);
            symbol(
                vec2(x - 12., r.y + 20.),
                bits,
                3.,
                if kind == Terrain::Village {
                    ARCADE_GOLD
                } else {
                    PAPER
                },
            );
            label(&n.to_string(), x + 12., r.y + 21., 24, WHITE);
            label(name, x, r.y + 51., 16, INK);
        } else {
            label("-", x, r.center().y, 25, MUTED);
        }
    }
    label(
        "Karte < >    Ziel hoch/runter    Enter",
        0.,
        207.,
        18,
        WHITE,
    );
    label(
        "Tippe Karte + Feld. Wechsel kostet den Rest.",
        0.,
        226.,
        17,
        PAPER,
    );
    if c.phase == Phase::Lost {
        button_face(Rect::new(-159., -65., 318., 58.), INK, WOOD, false);
        label("Kein Zug mehr möglich", 0., -37., 24, PAPER);
    }
}

struct Face(
    &'static str,
    &'static str,
    [&'static str; 3],
    Color,
    [u8; 7],
);
fn face(hero: Hero) -> Face {
    match hero {
        Hero::Lara => Face(
            "Lara O'Malley",
            "Telekinesis",
            ["Bälle nach oben", "+ Items anziehen", "für 10 Sekunden"],
            PURPLE,
            [4, 14, 31, 4, 4, 4, 4],
        ),
        Hero::Gertrude => Face(
            "Gertrude Everdeen",
            "Unstoppable",
            ["Durchschlage", "die nächsten", "6 Steine"],
            PURPLE,
            [8, 12, 6, 31, 6, 12, 8],
        ),
        Hero::Scrooge => Face(
            "Scrooge Bly",
            "Gold Rush",
            ["6 Steine geben", "je ein normales", "Item"],
            ARCADE_GOLD,
            terrain(Terrain::Village).2,
        ),
        Hero::Mary => Face(
            "Mary Ripley",
            "Jungle Cleaver",
            ["Zerstöre die", "6 stärksten", "Steine sofort"],
            GREEN,
            terrain(Terrain::Jungle).2,
        ),
        Hero::Amelia => Face(
            "Amelia Lockheart",
            "Triple Threat",
            ["+3 Bälle, 3 s", "Feuerbälle und", "Autopilot"],
            WHITE,
            [4, 14, 4, 0, 10, 31, 10],
        ),
        Hero::Nathan => Face(
            "Nathan Cook",
            "Three Wishes",
            ["Wähle selbst", "3 Steine zum", "Zerstören"],
            PURPLE,
            [4, 14, 21, 31, 21, 14, 4],
        ),
    }
}

fn heroes(g: &Game, c: Challenge) {
    label("EL DORADO ERREICHT!", 0., -195., 32, ARCADE_GOLD);
    label("Wähle deinen Helden!", 0., -156., 23, PAPER);
    let chosen = c.phase == Phase::Chosen;
    for i in 0..54 {
        let a = i as f32 * 2.4;
        let r = if chosen {
            80. + c.age * 240.
        } else {
            190. + (a + c.age * 24.) % 80.
        };
        if (a.sin() * r * 0.78).abs() > 145. {
            continue;
        }
        draw_rectangle(
            a.cos() * r,
            a.sin() * r * 0.78,
            4.,
            4.,
            if i % 3 == 0 { WHITE } else { ARCADE_GOLD },
        );
    }
    for (i, h) in c.offer.into_iter().enumerate() {
        let selected = c.focus == i;
        if chosen && !selected {
            continue;
        }
        let t = if chosen {
            1.
        } else {
            ((c.age - i as f32 * 0.1) / 0.45).clamp(0., 1.)
        };
        let zoom = if chosen { (c.age * 3.).min(1.) } else { 0. };
        let s = portrait(i).w / 128. + 0.15 * zoom;
        let x = portrait(i).center().x * (1. - zoom);
        let rect =
            |w: f32, y: f32, height: f32| Rect::new(x - w * s / 2., y * s, w * s, height * s);
        let width = (t * 2. - 1.).abs() * 128.;
        if width < 18. {
            continue;
        }
        button_face(
            rect(width, -115., 246.),
            if selected { ARCADE_GOLD } else { WOOD },
            INK,
            false,
        );
        if t < 0.5 {
            draw_texture_ex(
                g.textures.power_up(crate::entities::PowerUp::ElDorado),
                x - width * 0.45,
                -80.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(width * 0.9, 165.)),
                    ..Default::default()
                },
            );
            continue;
        }
        if width < 123. {
            button_face(rect(width - 8., -110., 231.), PAPER, AMBER, false);
            continue;
        }
        let Face(name, ability, lines, color, bits) = face(h);
        button_face(rect(118., -110., 231.), PAPER, AMBER, false);
        button_face(rect(114., -108., 35.), color, WOOD, false);
        for (row, part) in name.split_whitespace().enumerate() {
            label(
                part,
                x,
                (-99. + row as f32 * 16.) * s,
                (18. * s) as u16,
                INK,
            );
        }
        button_face(rect(92., -66., 84.), WOOD, INK, false);
        let r = rect(84., -66., 84.);
        let k = h as usize;
        draw_texture_ex(
            &g.textures.portraits,
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(
                    (k % 3) as f32 * 96.,
                    (k / 3) as f32 * 96.,
                    96.,
                    96.,
                )),
                dest_size: Some(r.size()),
                ..Default::default()
            },
        );
        symbol(vec2(x, 26. * s), bits, 2. * s, ARCADE_GOLD);
        label(ability, x, 46. * s, (16. * s) as u16, WOOD);
        for (j, line) in lines.iter().enumerate() {
            label(line, x, (69. + j as f32 * 18.) * s, (15. * s) as u16, INK);
        }
    }
    if !chosen {
        label(
            "Links/rechts + Enter oder Karte antippen",
            0.,
            184.,
            18,
            WHITE,
        );
    }
}

pub fn draw(g: &Game, c: Challenge) {
    backdrop(true, c.age);
    match c.phase {
        Phase::Travel | Phase::Lost => island(c),
        Phase::Reveal | Phase::Chosen => heroes(g, c),
        Phase::Target => {
            label("THREE WISHES", 0., -214., 27, ARCADE_GOLD);
            label(
                &format!("Noch {} Wünsche", g.entities.heroes.wishes),
                0.,
                -181.,
                19,
                PAPER,
            );
            for i in targets(&g.entities) {
                let r = brick(i, g);
                let hp = g.entities.blocks[i / BLOCKS_W][i % BLOCKS_W].hits_left;
                draw_rectangle(
                    r.x + 1.,
                    r.y + 1.,
                    r.w - 2.,
                    r.h - 2.,
                    if c.focus == i { ARCADE_GOLD } else { PANEL },
                );
                label(
                    &hp.to_string(),
                    r.center().x,
                    r.center().y,
                    19,
                    if c.focus == i { INK } else { WHITE },
                );
            }
            label(
                "Stein antippen oder Pfeiltasten + Enter",
                0.,
                205.,
                19,
                WHITE,
            );
        }
    }
}
