use super::arcade::*;
use crate::{
    entities::PowerUp,
    game::GameTextures,
    menu::{GALLERY_COLUMNS, GALLERY_ROWS, GalleryState, PAGE_COUNT, PAGE_SIZE},
    power_ups::{ItemInfo, POWER_UP_CATALOG},
    settings::{GameSettings, SettingOption, SettingsMenuState},
};
use macroquad::prelude::*;

fn setting_row(index: usize) -> Rect {
    Rect::new(-164., -43. + index as f32 * 73., 328., 56.)
}

fn back_button(view: Rect) -> Rect {
    Rect::new(-77., view.h.min(600.) * 0.5 - 58., 154., 42.)
}

fn card(view: Rect, index: usize) -> Rect {
    let width = (view.w - 36.).min(528.);
    let height = view.h.min(600.);
    let step_x = (width + 10.) / GALLERY_COLUMNS as f32;
    let index = index % PAGE_SIZE;
    let step_y = (height - 202.) / GALLERY_ROWS as f32;
    Rect::new(
        -width / 2. + (index % GALLERY_COLUMNS) as f32 * step_x,
        -height / 2. + 63. + (index / GALLERY_COLUMNS) as f32 * step_y,
        step_x - 10.,
        step_y - 9.,
    )
}

pub fn setting_at(point: Vec2) -> Option<(SettingOption, bool)> {
    let point = camera(viewport()).screen_to_world(point);
    SettingOption::ALL
        .into_iter()
        .enumerate()
        .find_map(|(i, option)| {
            setting_row(i)
                .contains(point)
                .then_some((option, (40. ..65.).contains(&point.x)))
        })
}

fn page_button(view: Rect, delta: isize) -> Rect {
    Rect::new(141. * delta as f32 - 36., back_button(view).y, 72., 42.)
}

pub fn page_at(point: Vec2) -> Option<isize> {
    let view = viewport();
    let point = camera(view).screen_to_world(point);
    [-1, 1]
        .into_iter()
        .find(|&delta| page_button(view, delta).contains(point))
}

pub fn item_at(gallery: &GalleryState, point: Vec2) -> Option<usize> {
    let view = viewport();
    let point = camera(view).screen_to_world(point);
    gallery.visible().find(|&i| card(view, i).contains(point))
}

pub fn back_at(point: Vec2) -> bool {
    let view = viewport();
    back_button(view).contains(camera(view).screen_to_world(point))
}

fn draw_back() {
    let rect = back_button(viewport());
    let mid = button_face(rect, PANEL, BLACK, back_at(mouse_position().into()));
    pixels(&[0, 4, 8, 31, 8, 4, 0], rect.x + 13., mid - 10.5, 3., WHITE);
    label("Back", -15., mid, 22, WHITE);
    draw_rectangle(19., mid - 11., 47., 22., INK);
    label("ESC", 42., mid, 16, MUTED);
}

pub fn draw_settings(menu: &SettingsMenuState, settings: &GameSettings) {
    let t = get_time() as f32;
    backdrop(true, t);
    pixel_title("SETTINGS", -208., 7.);
    // Three moving faders echo the option controls below.
    for (i, color) in [CORAL, ARCADE_GOLD, SKYBLUE].into_iter().enumerate() {
        let y = -129. + i as f32 * 26.;
        let x = 43. * (t * 1.6 + i as f32 * 2.1).sin();
        draw_rectangle(-71., y - 3., 142., 6., PANEL);
        draw_rectangle(-71., y - 3., 71. + x, 6., color);
        draw_rectangle(x - 7., y - 9., 14., 20., INK);
        draw_rectangle(x - 7., y - 9., 14., 17., WHITE);
        draw_rectangle(x - 3., y - 5., 6., 9., color);
    }
    let hover = setting_at(mouse_position().into()).map(|(option, _)| option);
    for (i, option) in SettingOption::ALL.into_iter().enumerate() {
        let rect = setting_row(i);
        let (mid, text) = menu_button(
            rect,
            option == menu.selected_option(),
            hover == Some(option),
        );
        draw_text(option.label(), rect.x + 14., mid + 7., 22., text);
        draw_rectangle(40., mid - 15., 110., 30., INK);
        label(settings.value_label(option), 95., mid, 19, WHITE);
        label("<", 51., mid, 16, CORAL);
        label(">", 139., mid, 16, CORAL);
    }
    label("Tap a row or use Left and Right", 0., 123., 17, MUTED);
    draw_back();
}

pub fn draw_item_overview(gallery: &GalleryState, textures: &GameTextures, enabled: &[PowerUp]) {
    let view = viewport();
    let half = view.h.min(600.) / 2.;
    let t = get_time() as f32;
    backdrop(true, t);
    pixel_title("ITEM OVERVIEW", -half + 12., 4.5);
    // Populate the font atlas before any cards are submitted to WebGL.
    let font_size = if card(view, 0).w >= 150. { 17 } else { 15 };
    for item in &POWER_UP_CATALOG[gallery.visible()] {
        measure_text(item.name, None, font_size, 1.);
    }
    let hover = item_at(gallery, mouse_position().into());
    for i in gallery.visible() {
        let item = &POWER_UP_CATALOG[i];
        let rect = card(view, i);
        let selected = i == gallery.selected_index();
        let active = enabled.contains(&item.power_up);
        let (face, shadow, text) = if selected {
            (ARCADE_GOLD, AMBER, INK)
        } else if active {
            (PANEL, BLACK, WHITE)
        } else {
            (color_u8!(34, 38, 61, 255), BLACK, MUTED)
        };
        let mid = button_face(rect, face, shadow, hover == Some(i));
        let center = vec2(rect.center().x, mid - 8.);
        let size = (rect.h - 20.).min(55.);
        super::pickups::draw(
            textures,
            item.power_up,
            center,
            size,
            t,
            super::pickups::Display::Gallery {
                lit: active || selected,
            },
        );
        let status = vec2(rect.right() - 19., mid - rect.h / 2. + 12.);
        draw_rectangle(status.x - 15., status.y - 8., 30., 16., INK);
        let (state, color) = if active {
            ("ON", color_u8!(104, 235, 173, 255))
        } else {
            ("OFF", CORAL)
        };
        label(state, status.x, status.y, 13, color);
        label(
            item.name,
            center.x,
            mid + rect.h / 2. - 11.,
            font_size,
            text,
        );
    }
    description(gallery.selected_item(), half - 132.);
    label(
        &format!(
            "Tap or Space to toggle    |    Page {} / {}",
            gallery.page() + 1,
            PAGE_COUNT
        ),
        0.,
        half - 79.,
        16,
        MUTED,
    );
    let hover = page_at(mouse_position().into());
    for (delta, text, enabled) in [
        (-1, "<", gallery.page() > 0),
        (1, ">", gallery.page() + 1 < PAGE_COUNT),
    ] {
        let rect = page_button(view, delta);
        let mid = button_face(
            rect,
            if enabled { ARCADE_GOLD } else { PANEL },
            BLACK,
            enabled && hover == Some(delta),
        );
        label(
            text,
            rect.center().x,
            mid,
            28,
            if enabled { INK } else { MUTED },
        );
    }
    draw_back();
}

fn description(item: &ItemInfo, y: f32) {
    let text = item.description;
    if measure_text(text, None, 17, 1.).width <= 366. {
        label(text, 0., y + 9., 17, WHITE);
    } else {
        let split = text
            .match_indices(' ')
            .map(|(i, _)| i)
            .min_by_key(|i| i.abs_diff(text.len() / 2))
            .unwrap_or(text.len());
        label(&text[..split], 0., y, 17, WHITE);
        label(text[split..].trim_start(), 0., y + 19., 17, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cards_and_back_button_have_separate_hit_targets() {
        for (w, h) in [(416., 480.), (416., 900.), (1024., 480.)] {
            let view = Rect::new(-w / 2., -h / 2., w, h);
            for i in 0..POWER_UP_CATALOG.len() {
                let rect = card(view, i);
                assert!(
                    view.contains(rect.point()) && view.contains(vec2(rect.right(), rect.bottom()))
                );
                assert!(!rect.overlaps(&back_button(view)));
                for delta in [-1, 1] {
                    assert!(!rect.overlaps(&page_button(view, delta)));
                    assert!(!back_button(view).overlaps(&page_button(view, delta)));
                }
                for j in i / PAGE_SIZE * PAGE_SIZE..i {
                    assert!(!rect.overlaps(&card(view, j)));
                }
            }
        }
    }
}
