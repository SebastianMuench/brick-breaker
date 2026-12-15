use macroquad::prelude::*;

const NIGHT: Color = color_u8!(13, 16, 35, 255);
pub(super) const INK: Color = color_u8!(22, 21, 40, 255);
pub(super) const ARCADE_GOLD: Color = color_u8!(255, 202, 63, 255);
pub(super) const CORAL: Color = color_u8!(255, 101, 109, 255);

pub(super) use crate::menu::Layout;

pub(crate) fn layout() -> Layout {
    if !crate::touch_layout() {
        Layout::Desktop
    } else if screen_width() >= screen_height() * 1.35 {
        Layout::Wide
    } else {
        Layout::Portrait
    }
}

// Use CSS pixels on phones, scaling only when the minimum canvas would
// overflow or when a larger display can accommodate larger controls.
fn extent(size: Vec2, layout: Layout) -> Vec2 {
    let (w, h) = match layout {
        Layout::Desktop => return size * (416. / size.x).max(480. / size.y),
        Layout::Portrait => (320., 480.),
        Layout::Wide => (496., 288.),
    };
    size * (w / size.x)
        .max(h / size.y)
        .max((390. / size.min_element()).min(1.))
}
pub(super) fn viewport() -> Rect {
    let size = extent(vec2(screen_width(), screen_height()), layout());
    Rect::new(-size.x / 2., -size.y / 2., size.x, size.y)
}

pub(super) fn wrapped(text: &str, x: f32, y: f32, width: f32, size: u16, color: Color) {
    let (font_size, aspect) = typography(size);
    let mut line = String::new();
    let mut top = y;
    for word in text.split_whitespace() {
        let next = format!("{line} {word}");
        if !line.is_empty() && measure_text(&next, None, font_size, 1.).width * aspect > width {
            label(&line, x, top, size, color);
            top += size as f32 + 2.;
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    label(&line, x, top, size, color);
}

pub(super) fn camera(view: Rect) -> Camera2D {
    Camera2D {
        zoom: vec2(2. / view.w, 2. / view.h),
        ..Default::default()
    }
}

// The arcade face has a small cap height. Use taller glyphs on phones
// and measure with the same horizontal scale for wrapping and centering.
pub(super) fn typography(size: u16) -> (u16, f32) {
    if crate::touch_layout() {
        let font_size = (size as f32 * 1.3).round() as u16;
        (font_size, size as f32 / font_size as f32)
    } else {
        (size, 1.)
    }
}

pub(super) fn label(text: &str, x: f32, y: f32, size: u16, color: Color) {
    let (font_size, font_scale_aspect) = typography(size);
    let m = measure_text(text, None, font_size, 1.);
    draw_text_ex(
        text,
        x - m.width * font_scale_aspect / 2.,
        y + m.offset_y - m.height / 2.,
        TextParams {
            font_size,
            font_scale_aspect,
            color,
            ..Default::default()
        },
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
    if crate::touch_layout() {
        return;
    }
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
    let clear_area = if crate::touch_layout() {
        vec2(280., 360.)
    } else {
        vec2(190., 305.)
    };
    draw_backdrop(bright, t, |x, y| {
        x.abs() < clear_area.x && y.abs() < clear_area.y
    });
}

pub(super) fn draw_backdrop(bright: bool, t: f32, clear: impl Fn(f32, f32) -> bool) {
    let view = viewport();
    set_camera(&camera(view));
    clear_background(NIGHT);

    // Deterministic particles leave the gameplay random sequence untouched.
    for i in 0..96 {
        let n = i as f32;
        let x = view.x + (n * 0.618034).fract() * view.w;
        let y = view.y + (n * 0.7548777 + t * (0.03 + n % 5. * 0.02)).fract() * view.h;
        if clear(x, y) {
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
    pixel_title_at(title, 0., y, unit);
}

pub(super) fn pixel_title_at(title: &str, center: f32, y: f32, unit: f32) {
    let width = title
        .chars()
        .map(|b| if b == ' ' { 2 } else { 6 })
        .sum::<i32>()
        - 1;
    let mut x = center - (width as f32) * unit / 2.;
    let mut colors = (ARCADE_GOLD, AMBER);
    for letter in title.chars() {
        let glyph = match letter {
            ' ' => {
                colors = (CORAL, color_u8!(155, 40, 78, 255));
                x += 2. * unit;
                continue;
            }
            '\'' => [4, 4, 8, 0, 0, 0, 0],
            'J' => [7, 2, 2, 2, 2, 18, 12],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '1' => [4, 12, 20, 4, 4, 4, 31],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            'Ä' => [10, 0, 14, 17, 31, 17, 17],
            'Z' => [31, 1, 2, 4, 8, 16, 31],
            '!' => [4, 4, 4, 4, 4, 0, 4],
            'A' => [14, 17, 17, 31, 17, 17, 17],
            'C' => [15, 16, 16, 16, 16, 16, 15],
            'L' => [16, 16, 16, 16, 16, 16, 31],
            'U' => [17, 17, 17, 17, 17, 17, 14],
            'D' => [30, 17, 17, 17, 17, 17, 30],
            'E' => [31, 16, 16, 30, 16, 16, 31],
            'F' => [31, 16, 16, 30, 16, 16, 16],
            'H' => [17, 17, 17, 31, 17, 17, 17],
            'G' => [15, 16, 16, 23, 17, 17, 15],
            'I' => [31, 4, 4, 4, 4, 4, 31],
            'M' => [17, 27, 21, 21, 17, 17, 17],
            'N' => [17, 25, 25, 21, 19, 19, 17],
            'O' => [14, 17, 17, 17, 17, 17, 14],
            'P' => [30, 17, 17, 30, 16, 16, 16],
            'R' => [30, 17, 17, 30, 20, 18, 17],
            'S' => [15, 16, 16, 14, 1, 1, 30],
            'T' => [31, 4, 4, 4, 4, 4, 4],
            'V' => [17, 17, 17, 17, 17, 10, 4],
            'W' => [17, 17, 17, 21, 21, 27, 17],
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phone_canvas_keeps_css_pixel_minimums() {
        for (w, h, layout) in [
            (320., 516., Layout::Portrait),
            (390., 792., Layout::Portrait),
            (430., 880., Layout::Portrait),
            (516., 296., Layout::Wide),
            (792., 366., Layout::Wide),
        ] {
            let ui = extent(vec2(w, h), layout);
            assert!(ui.x <= w && ui.y <= h);
            assert!((ui.x / ui.y - w / h).abs() < 0.001);
        }
    }
}
