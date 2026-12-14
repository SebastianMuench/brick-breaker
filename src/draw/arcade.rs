use macroquad::prelude::*;

const NIGHT: Color = color_u8!(13, 16, 35, 255);
pub(super) const INK: Color = color_u8!(22, 21, 40, 255);
pub(super) const ARCADE_GOLD: Color = color_u8!(255, 202, 63, 255);
pub(super) const CORAL: Color = color_u8!(255, 101, 109, 255);

// Render and hit-test in a centered area at least 416 by 480 units.
pub(super) fn viewport() -> Rect {
    let size = vec2(screen_width(), screen_height());
    let extent = size * (416. / size.x).max(480. / size.y);
    Rect::new(-extent.x / 2., -extent.y / 2., extent.x, extent.y)
}

pub(super) fn camera(view: Rect) -> Camera2D {
    Camera2D {
        zoom: vec2(2. / view.w, 2. / view.h),
        ..Default::default()
    }
}

pub(super) fn label(text: &str, x: f32, y: f32, size: u16, color: Color) {
    let m = measure_text(text, None, size, 1.);
    draw_text(
        text,
        x - m.width / 2.,
        y + m.offset_y - m.height / 2.,
        size as f32,
        color,
    );
}

pub(super) fn button_face(rect: Rect, fill: Color, shadow: Color, hover: bool) -> f32 {
    let y = rect.y - if hover { 2. } else { 0. };
    for (top, color) in [(rect.y + 5., shadow), (y, fill)] {
        draw_rectangle(rect.x + 4., top, rect.w - 8., rect.h, color);
        draw_rectangle(rect.x, top + 4., rect.w, rect.h - 8., color);
    }
    let mid = y + rect.h / 2.;
    draw_rectangle(
        rect.x + 4.,
        y,
        rect.w - 8.,
        3.,
        Color::new(1., 1., 1., 0.22),
    );
    mid
}

pub(super) fn cursor(focus: Rect) {
    let mid = focus.y + focus.h / 2.;
    for i in 0..4 {
        let step = i as f32 * 4.;
        draw_rectangle(
            focus.x - 26. + step,
            mid - 14. + step,
            4.,
            28. - 2. * step,
            WHITE,
        );
    }
}

pub(super) fn backdrop(bright: bool, t: f32) {
    let view = viewport();
    set_camera(&camera(view));
    clear_background(NIGHT);

    // Deterministic particles leave the gameplay random sequence untouched.
    for i in 0..96 {
        let n = i as f32;
        let x = view.x + (n * 0.618034).fract() * view.w;
        let y = view.y + (n * 0.7548777 + t * (0.03 + n % 5. * 0.02)).fract() * view.h;
        if x.abs() < 190. && y.abs() < 305. {
            continue;
        }
        if bright {
            let color = [ARCADE_GOLD, CORAL, SKYBLUE, WHITE][i % 4];
            draw_rectangle(x, y, 4., 4. + 4. * (t * 3. + n).sin(), color);
        } else {
            draw_rectangle(x, y, 3., 3., color_u8!(72, 66, 100, 255));
        }
    }
}

pub(super) const PANEL: Color = color_u8!(51, 57, 90, 255);
pub(super) const AMBER: Color = color_u8!(193, 99, 21, 255);
pub(super) const MUTED: Color = color_u8!(172, 186, 219, 255);

pub(super) fn menu_button(rect: Rect, selected: bool, hover: bool) -> (f32, Color) {
    if selected {
        cursor(rect);
        (button_face(rect, ARCADE_GOLD, AMBER, hover), INK)
    } else {
        (button_face(rect, PANEL, BLACK, hover), WHITE)
    }
}

// Each row encodes five pixels, most significant bit first.
pub(super) fn pixels(rows: &[u8; 7], x: f32, y: f32, unit: f32, color: Color) {
    for (j, bits) in rows.iter().enumerate() {
        for i in 0..5 {
            if bits & (16 >> i) != 0 {
                draw_rectangle(x + i as f32 * unit, y + j as f32 * unit, unit, unit, color);
            }
        }
    }
}

pub(super) fn pixel_title(title: &str, y: f32, unit: f32) {
    let width = title
        .bytes()
        .map(|b| if b == b' ' { 2 } else { 6 })
        .sum::<i32>()
        - 1;
    let mut x = -(width as f32) * unit / 2.;
    let mut colors = (ARCADE_GOLD, AMBER);
    for letter in title.bytes() {
        let glyph = match letter {
            b' ' => {
                colors = (CORAL, color_u8!(155, 40, 78, 255));
                x += 2. * unit;
                continue;
            }
            b'A' => [14, 17, 17, 31, 17, 17, 17],
            b'C' => [15, 16, 16, 16, 16, 16, 15],
            b'L' => [16, 16, 16, 16, 16, 16, 31],
            b'U' => [17, 17, 17, 17, 17, 17, 14],
            b'D' => [30, 17, 17, 17, 17, 17, 30],
            b'E' => [31, 16, 16, 30, 16, 16, 31],
            b'G' => [15, 16, 16, 23, 17, 17, 15],
            b'I' => [31, 4, 4, 4, 4, 4, 31],
            b'M' => [17, 27, 21, 21, 17, 17, 17],
            b'N' => [17, 25, 25, 21, 19, 19, 17],
            b'O' => [14, 17, 17, 17, 17, 17, 14],
            b'P' => [30, 17, 17, 30, 16, 16, 16],
            b'R' => [30, 17, 17, 30, 20, 18, 17],
            b'S' => [15, 16, 16, 14, 1, 1, 30],
            b'T' => [31, 4, 4, 4, 4, 4, 4],
            b'V' => [17, 17, 17, 17, 17, 10, 4],
            b'W' => [17, 17, 17, 21, 21, 27, 17],
            _ => unreachable!("missing title glyph"),
        };
        pixels(&glyph, x, y + unit * 0.75, unit, colors.1);
        pixels(&glyph, x, y, unit, colors.0);
        for col in 0..5 {
            if glyph[0] & (16 >> col) != 0 {
                draw_rectangle(
                    x + col as f32 * unit,
                    y,
                    unit,
                    unit / 4.,
                    color_u8!(255, 235, 194, 255),
                );
            }
        }
        x += 6. * unit;
    }
}
