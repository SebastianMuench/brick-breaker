use super::arcade::*;
use crate::settings::Language;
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
// Keep the hexes and their input circles in the original board coordinates.
fn board_camera() -> Camera2D {
    let view = viewport();
    let (center, scale) = match layout() {
        Layout::Desktop => return camera(view),
        Layout::Portrait => (vec2(0., -58.), 0.95),
        Layout::Wide => (vec2(-92., 0.), 0.92),
    };
    let mut cam = camera(view);
    cam.zoom *= scale;
    cam.target = vec2(0., -32.) - center / scale;
    cam
}
fn card(i: usize) -> Rect {
    if layout() == Layout::Portrait {
        return Rect::new(
            -154. + (i % 2) as f32 * 158.,
            90. + (i / 2) as f32 * 54.,
            150.,
            45.,
        );
    }
    if layout() == Layout::Wide {
        return Rect::new(67., -107. + i as f32 * 53., 174., 44.);
    }
    Rect::new(-190. + i as f32 * 97., 122., 89., 65.)
}
fn portrait(i: usize) -> Rect {
    if layout() == Layout::Portrait {
        let w = (viewport().w - 16.).min(392.);
        return Rect::new(-w / 2., -156. + i as f32 * 128., w, 117.);
    }
    if layout() == Layout::Wide {
        return Rect::new(-239. + i as f32 * 163., -94., 152., 219.);
    }
    let s = (viewport().w / 416.).clamp(1., 1.16);
    Rect::new((-201. + i as f32 * 137.) * s, -115. * s, 128. * s, 246. * s)
}
fn brick(i: usize, g: &Game) -> Rect {
    let view = viewport();
    let w = if crate::touch_layout() {
        (view.w - 16.).min(520.)
    } else {
        400.
    };
    let width = w / g.world.entities.grid.columns() as f32;
    let (top, h) = match layout() {
        Layout::Desktop => (-155., 33.),
        Layout::Portrait => (-view.h / 2. + 75., (view.h - 122.) / 10.),
        Layout::Wide => (-view.h / 2. + 48., (view.h - 76.) / 10.),
    };
    Rect::new(
        -w / 2. + (i % BLOCKS_W) as f32 * width,
        top + (i / BLOCKS_W) as f32 * h,
        width,
        h,
    )
}

fn rules_button() -> Rect {
    match layout() {
        Layout::Portrait => Rect::new(108., -239., 44., 40.),
        Layout::Wide => Rect::new(-243., -140., 44., 40.),
        Layout::Desktop => Rect::new(122., -236., 76., 34.),
    }
}

fn rules(lang: Language) {
    let wide = layout() == Layout::Wide;
    let gap = if wide { 21. } else { 27. };
    let top = if wide { -122. } else { -170. };
    let size = if wide { 17 } else { 19 };
    let w = (viewport().w - 12.).min(410.);
    button_face(
        Rect::new(-w / 2., top - 20., w, 40. - 2. * top),
        PANEL,
        INK,
        false,
    );
    label(
        lang.pick("Zum goldenen Tempel!", "Reach the golden temple!"),
        0.,
        top,
        25,
        ARCADE_GOLD,
    );
    let lines = lang.pick(
        [
            "Wähle eine Karte und dann ein",
            "Nachbarfeld mit gleichem Symbol.",
            "Die Zahl auf dem Feld zeigt,",
            "wie viele Punkte der Zug kostet.",
        ],
        [
            "Choose a card, then a neighboring",
            "tile with the same symbol.",
            "The number on the tile is the",
            "cost of the move in card points.",
        ],
    );
    for (i, line) in lines.into_iter().enumerate() {
        label(line, 0., top + (i as f32 + 1.35) * gap, size, WHITE);
    }

    // Show one move with the same terrain symbol and colors as the board.
    let y = if wide { 8. } else { 0. };
    let (green, _, bits) = terrain(Terrain::Jungle, lang);
    for (x, n, caption) in [
        (-98., "2", lang.pick("Karte", "Card")),
        (0., "1", lang.pick("Feld", "Tile")),
        (98., "1", lang.pick("Übrig", "Left")),
    ] {
        if x == 0. {
            draw_poly(x, y, 6, 25., 30., WHITE);
            draw_poly(x, y, 6, 22., 30., green);
        } else {
            button_face(Rect::new(x - 29., y - 17., 58., 34.), PAPER, WOOD, false);
            draw_rectangle(x - 25., y - 13., 50., 26., green);
        }
        symbol(vec2(x - 9., y), bits, 2., PAPER);
        label(n, x + 9., y, 21, WHITE);
        label(caption, x, y + 34., 16, PAPER);
    }
    label("-", -49., y, 25, ARCADE_GOLD);
    label("=", 49., y, 25, ARCADE_GOLD);
    label(
        lang.pick(
            "Ziehst du mit einer anderen Karte,",
            "If you use a different card,",
        ),
        0.,
        y + gap + 33.,
        size,
        WHITE,
    );
    label(
        lang.pick(
            "verfällt der Rest der alten Karte.",
            "you lose the old card's points.",
        ),
        0.,
        y + gap * 2. + 33.,
        size,
        WHITE,
    );
    let mid = button_face(
        Rect::new(-98., -top - 24., 196., 34.),
        ARCADE_GOLD,
        WOOD,
        false,
    );
    label(
        if crate::touch_layout() {
            lang.pick("Zum Spiel", "Back to game")
        } else {
            lang.pick("Zurück  [Enter]", "Back  [Enter]")
        },
        0.,
        mid,
        20,
        INK,
    );
}

fn tap(c: &Challenge, g: &Game, screen: Vec2) -> Input {
    let p = camera(viewport()).screen_to_world(screen);
    let index = match c.phase {
        Phase::Rules => return Input::Confirm,
        Phase::Travel if rules_button().contains(p) => return Input::Rules,
        Phase::Travel => {
            let board_point = board_camera().screen_to_world(screen);
            if let Some(i) = (0..CELLS.len()).find(|&i| cell(i).distance(board_point) < 32.) {
                return Input::Move(i);
            }
            (0..4).find(|&i| card(i).contains(p))
        }
        Phase::Reveal => (0..3).find(|&i| portrait(i).contains(p)),
        Phase::Target => targets(&g.world.entities).find(|&i| brick(i, g).contains(p)),
        _ => None,
    };
    index.map_or(Input::None, Input::Pick)
}

pub fn input(c: &Challenge, g: &Game, press: Option<Vec2>) -> Input {
    if let Some(p) = press {
        return tap(c, g, p);
    }
    for (key, action) in [
        (KeyCode::H, Input::Rules),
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

fn terrain(kind: Terrain, lang: Language) -> (Color, &'static str, [u8; 7]) {
    match kind {
        Terrain::Jungle => (
            color_u8!(38, 136, 82, 255),
            lang.pick("Dschungel", "Jungle"),
            [3, 7, 14, 12, 4, 8, 16],
        ),
        Terrain::River => (
            color_u8!(25, 113, 179, 255),
            lang.pick("Fluss", "River"),
            [1, 2, 4, 8, 28, 28, 24],
        ),
        Terrain::Desert => (
            color_u8!(192, 103, 34, 255),
            lang.pick("Wüste", "Desert"),
            [14, 31, 27, 27, 27, 31, 14],
        ),
    }
}

fn symbol(p: Vec2, bits: [u8; 7], size: f32, color: Color) {
    let a = p - vec2(2.5, 3.5) * size;
    pixels(&bits, a.x, a.y + size, size, INK);
    pixels(&bits, a.x, a.y, size, color);
}

fn island(c: Challenge, lang: Language) {
    match layout() {
        Layout::Desktop => pixel_title("EL DORADO", -232., 4.),
        Layout::Portrait => pixel_title("EL DORADO", -237., 4.),
        Layout::Wide => label("EL DORADO", 154., -128., 22, ARCADE_GOLD),
    }
    if c.phase == Phase::Travel {
        let r = rules_button();
        let mid = button_face(r, PAPER, WOOD, false);
        label(
            if crate::touch_layout() {
                "?"
            } else {
                lang.pick("Hilfe H", "Help H")
            },
            r.center().x,
            mid,
            if crate::touch_layout() { 22 } else { 18 },
            INK,
        );
    }
    set_camera(&board_camera());
    let selected = c.selected_tile();
    for i in 0..19 {
        let p = cell(i);
        let (kind, cost) = c.trek.tile(i);
        let (fill, _, bits) = terrain(kind, lang);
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
                Terrain::Desert => draw_rectangle(x, y, 5., 4., tint),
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
                if kind == Terrain::Desert {
                    ARCADE_GOLD
                } else {
                    PAPER
                },
            );
            if crate::touch_layout() {
                draw_rectangle(p.x + 1., y - 11., 19., 23., INK);
            }
            label(&cost.to_string(), p.x + 10., y, 23, WHITE);
        }
    }
    set_camera(&camera(viewport()));
    for (i, (kind, n)) in c.trek.hand.into_iter().enumerate() {
        let r = card(i);
        let (color, name, bits) = terrain(kind, lang);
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
        if n > 0 && crate::touch_layout() {
            let y = r.center().y;
            draw_rectangle(r.x + 4., r.y + 4., 30., r.h - 8., color);
            symbol(vec2(r.x + 19., y), bits, 3., PAPER);
            label(name, x + 3., y, 17, INK);
            draw_rectangle(r.right() - 27., y - 15., 23., 30., INK);
            label(&n.to_string(), r.right() - 16., y, 22, WHITE);
        } else if n > 0 {
            draw_rectangle(r.x + 5., r.y + 5., r.w - 10., 33., color);
            symbol(
                vec2(x - 12., r.y + 20.),
                bits,
                3.,
                if kind == Terrain::Desert {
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
    if crate::touch_layout() {
        let (x, y) = if layout() == Layout::Wide {
            (154., 113.)
        } else {
            (0., 211.)
        };
        label(
            lang.pick("Zum goldenen Tempel!", "Reach the golden temple!"),
            x,
            y,
            16,
            ARCADE_GOLD,
        );
        label(
            if selected.is_some() {
                lang.pick("Markiertes Feld antippen", "Tap a highlighted tile")
            } else {
                lang.pick("Andere Karte wählen", "Choose another card")
            },
            x,
            y + 19.,
            16,
            PAPER,
        );
    } else {
        label(
            lang.pick(
                "Karte < >    Ziel hoch/runter    Enter",
                "Card < >    Target up/down    Enter",
            ),
            0.,
            207.,
            18,
            WHITE,
        );
        label(
            lang.pick(
                "Zum Tempel! Karte und markiertes Feld wählen.",
                "Reach the temple! Pick a card and a lit tile.",
            ),
            0.,
            226.,
            17,
            PAPER,
        );
    }
    if c.phase == Phase::Lost {
        button_face(Rect::new(-159., -65., 318., 58.), INK, WOOD, false);
        label(
            lang.pick("Kein Zug mehr möglich", "No moves left"),
            0.,
            -37.,
            24,
            PAPER,
        );
    }
}

struct Face(
    &'static str,
    &'static str,
    [&'static str; 3],
    Color,
    [u8; 7],
);
fn face(hero: Hero, lang: Language) -> Face {
    match hero {
        Hero::Lara => Face(
            "Lara O'Malley",
            lang.pick("Telekinese", "Telekinesis"),
            lang.pick(
                ["Bälle nach oben", "+ Items anziehen", "für 10 Sekunden"],
                ["Launch balls", "+ attract items", "for 10 seconds"],
            ),
            PURPLE,
            [4, 14, 31, 4, 4, 4, 4],
        ),
        Hero::Gertrude => Face(
            "Gertrude Everdeen",
            lang.pick("Unaufhaltsam", "Unstoppable"),
            lang.pick(
                ["Durchschlage", "die nächsten", "6 Steine"],
                ["Pierce through", "the next", "6 bricks"],
            ),
            PURPLE,
            [8, 12, 6, 31, 6, 12, 8],
        ),
        Hero::Scrooge => Face(
            "Scrooge Bly",
            lang.pick("Goldrausch", "Gold Rush"),
            lang.pick(
                ["6 Steine geben", "je ein normales", "Item"],
                ["6 bricks drop", "one regular", "item each"],
            ),
            ARCADE_GOLD,
            terrain(Terrain::Desert, lang).2,
        ),
        Hero::Mary => Face(
            "Mary Ripley",
            lang.pick("Buschmesser", "Jungle Cleaver"),
            lang.pick(
                ["Zerstöre die", "6 stärksten", "Steine sofort"],
                ["Destroy the", "6 toughest", "bricks at once"],
            ),
            GREEN,
            terrain(Terrain::Jungle, lang).2,
        ),
        Hero::Amelia => Face(
            "Amelia Lockheart",
            lang.pick("Dreifachschlag", "Triple Threat"),
            lang.pick(
                ["+3 Bälle, 3 s", "Feuerbälle und", "Autopilot"],
                ["+3 balls, 3 s", "of fireballs", "and autopilot"],
            ),
            WHITE,
            [4, 14, 4, 0, 10, 31, 10],
        ),
        Hero::Nathan => Face(
            "Nathan Cook",
            lang.pick("Drei Wünsche", "Three Wishes"),
            lang.pick(
                ["Wähle selbst", "3 Steine zum", "Zerstören"],
                ["Choose", "3 bricks", "to destroy"],
            ),
            PURPLE,
            [4, 14, 21, 31, 21, 14, 4],
        ),
    }
}

fn mobile_heroes(g: &Game, c: Challenge) {
    let lang = g.settings.language;
    let wide = layout() == Layout::Wide;
    let y = if wide { -129. } else { -214. };
    label(
        lang.pick("EL DORADO ERREICHT!", "EL DORADO REACHED!"),
        0.,
        y,
        23,
        ARCADE_GOLD,
    );
    if c.phase == Phase::Reveal {
        label(
            lang.pick("Wähle deinen Helden!", "Choose your hero!"),
            0.,
            y + 23.,
            18,
            PAPER,
        );
    }
    for (i, hero) in c.offer.into_iter().enumerate() {
        let selected = c.focus == i;
        let chosen = c.phase == Phase::Chosen;
        if chosen && !selected {
            continue;
        }
        let mut r = portrait(i);
        if chosen {
            r.x -= r.center().x * (c.age * 3.).min(1.);
            r.y -= r.center().y * (c.age * 3.).min(1.);
        }
        // Match the reveal delay before the challenge accepts a choice.
        if !chosen && c.age < 0.65 {
            let progress = ((c.age - i as f32 * 0.1) / 0.45).clamp(0., 1.);
            if progress < 1. {
                let w = r.w * (2. * progress - 1.).abs();
                if w > 8. {
                    let back = Rect::new(r.center().x - w / 2., r.y, w, r.h);
                    button_face(back, WOOD, INK, false);
                    let size = vec2(76. * w / r.w, 96.);
                    let p = back.center() - size / 2.;
                    draw_texture_ex(
                        g.textures.power_up(crate::entities::PowerUp::ElDorado),
                        p.x,
                        p.y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(size),
                            ..Default::default()
                        },
                    );
                }
                continue;
            }
        }
        let Face(name, ability, lines, _, bits) = face(hero, lang);
        button_face(r, if selected { ARCADE_GOLD } else { PANEL }, WOOD, false);
        draw_rectangle(r.x + 4., r.y + 4., r.w - 8., r.h - 8., INK);
        let x = if wide { r.center().x } else { r.x + 54. };
        let y = if wide { r.y + 12. } else { r.y + 13. };
        let k = hero as usize;
        draw_texture_ex(
            &g.textures.portraits,
            x - 45.,
            y,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(
                    (k % 3) as f32 * 96.,
                    (k / 3) as f32 * 96.,
                    96.,
                    96.,
                )),
                dest_size: Some(Vec2::splat(90.)),
                ..Default::default()
            },
        );
        symbol(vec2(x + 37., y + 78.), bits, 2.5, ARCADE_GOLD);
        let x = if wide { x } else { r.center().x + 48. };
        let y = if wide { r.y + 117. } else { r.y + 21. };
        label(name, x, y, if wide { 16 } else { 19 }, WHITE);
        label(ability, x, y + 21., 17, ARCADE_GOLD);
        wrapped(
            &lines.join(" "),
            x,
            y + 45.,
            if wide { 139. } else { r.w - 117. },
            16,
            PAPER,
        );
    }
}

fn heroes(g: &Game, c: Challenge) {
    let lang = g.settings.language;
    if crate::touch_layout() {
        mobile_heroes(g, c);
        return;
    }
    label(
        lang.pick("EL DORADO ERREICHT!", "EL DORADO REACHED!"),
        0.,
        -195.,
        32,
        ARCADE_GOLD,
    );
    label(
        lang.pick("Wähle deinen Helden!", "Choose your hero!"),
        0.,
        -156.,
        23,
        PAPER,
    );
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
        let Face(name, ability, lines, color, bits) = face(h, lang);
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
            lang.pick(
                "Links/rechts + Enter oder Karte antippen",
                "Left/right + Enter or tap a card",
            ),
            0.,
            184.,
            18,
            WHITE,
        );
    }
}

pub fn draw(g: &Game, c: Challenge) {
    let lang = g.settings.language;
    backdrop(true, c.age);
    match c.phase {
        Phase::Travel | Phase::Lost => island(c, lang),
        Phase::Rules => rules(lang),
        Phase::Reveal | Phase::Chosen => heroes(g, c),
        Phase::Target => {
            let top = if crate::touch_layout() {
                viewport().y + 14.
            } else {
                -214.
            };
            label(
                lang.pick("DREI WÜNSCHE", "THREE WISHES"),
                0.,
                top,
                if crate::touch_layout() { 21 } else { 27 },
                ARCADE_GOLD,
            );
            label(
                &format!(
                    "{} {}",
                    lang.pick("Wünsche übrig", "Wishes left"),
                    g.world.entities.heroes.wishes
                ),
                0.,
                top + if crate::touch_layout() { 21. } else { 33. },
                19,
                PAPER,
            );
            for i in targets(&g.world.entities) {
                let r = brick(i, g);
                let hp = g.world.entities.blocks[i / BLOCKS_W][i % BLOCKS_W].hits_left;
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
                if crate::touch_layout() {
                    lang.pick("Stein antippen", "Tap a brick")
                } else {
                    lang.pick(
                        "Stein antippen oder Pfeiltasten + Enter",
                        "Tap a brick or use arrows + Enter",
                    )
                },
                0.,
                if crate::touch_layout() {
                    viewport().h / 2. - 14.
                } else {
                    205.
                },
                19,
                WHITE,
            );
        }
    }
}
