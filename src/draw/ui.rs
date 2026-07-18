use macroquad::{
    color::{Color, WHITE, YELLOW},
    math::Vec2,
    shapes::{draw_rectangle, draw_rectangle_lines},
    text::{draw_text, measure_text},
    texture::{DrawTextureParams, draw_texture_ex},
    window::{screen_height, screen_width},
};

use crate::{
    game::GameTextures,
    menu::{GALLERY_COLUMNS, GalleryState, ItemInfo, MenuOption, POWER_UP_CATALOG},
    settings::{GameSettings, SettingOption, SettingsMenuState},
};

fn draw_centered_text(text: &str, font_size: u16, color: Color) {
    // Optional: draw a semi-transparent background overlay to make the text pop
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.0, 0.0, 0.0, 0.5),
    );

    let dimensions = measure_text(text, None, font_size, 1.0);
    let x = (screen_width() - dimensions.width) / 2.0;
    let y = (screen_height() - dimensions.height) / 2.0 + dimensions.offset_y;
    draw_text(text, x, y, font_size as f32, color);
}

pub fn draw_game_over() {
    draw_centered_text("Game Over! Press Space to Restart", 32, WHITE);
}

pub fn draw_game_won() {
    draw_centered_text("You Won! Press Space to Restart", 32, WHITE);
}

pub fn draw_pause() {
    draw_centered_text("Game Paused! Press P to Resume", 32, WHITE);
}

pub fn draw_menu(selected_option: MenuOption) {
    const TITLE_FONT_SIZE: u16 = 64;
    const OPTION_FONT_SIZE: u16 = 32;
    const OPTION_SPACING: f32 = 48.0;

    let title = "SEP PONG";
    let title_dimensions = measure_text(title, None, TITLE_FONT_SIZE, 1.0);

    draw_text(
        title,
        (screen_width() - title_dimensions.width) / 2.0,
        screen_height() * 0.3,
        TITLE_FONT_SIZE as f32,
        WHITE,
    );

    let start_y = screen_height() * 0.45;

    for (index, option) in MenuOption::ALL.iter().enumerate() {
        let dimensions = measure_text(option.label(), None, OPTION_FONT_SIZE, 1.0);
        let x = (screen_width() - dimensions.width) / 2.0;
        let y = start_y + index as f32 * OPTION_SPACING;
        let is_selected = *option == selected_option;

        draw_text(
            option.label(),
            x,
            y,
            OPTION_FONT_SIZE as f32,
            if is_selected { YELLOW } else { WHITE },
        );

        if is_selected {
            draw_text(
                ">",
                x - OPTION_FONT_SIZE as f32,
                y,
                OPTION_FONT_SIZE as f32,
                YELLOW,
            );
        }
    }

    let hint = "Arrow keys to select, Enter to confirm";
    let hint_dimensions = measure_text(hint, None, 20, 1.0);
    draw_text(
        hint,
        (screen_width() - hint_dimensions.width) / 2.0,
        screen_height() * 0.85,
        20.0,
        WHITE,
    );
}

const GALLERY_TITLE_FONT_SIZE: u16 = 42;
const GALLERY_ITEM_FONT_SIZE: u16 = 20;
const DESCRIPTION_TITLE_SIZE: u16 = 26;
const DESCRIPTION_FONT_SIZE: u16 = 18;
const GALLERY_HINT_FONT_SIZE: u16 = 18;

struct GalleryLayout {
    screen_width: f32,
    screen_height: f32,
    grid_top: f32,
    grid_left: f32,
    row_height: f32,
    card_width: f32,
    card_gap: f32,
    panel_x: f32,
    panel_y: f32,
    panel_width: f32,
    panel_height: f32,
}

impl GalleryLayout {
    fn new(screen_width: f32, screen_height: f32) -> Self {
        let grid_top = screen_height * 0.13;
        let grid_bottom = screen_height * 0.65;
        let rows = POWER_UP_CATALOG.len().div_ceil(GALLERY_COLUMNS);
        let row_height = (grid_bottom - grid_top) / rows as f32;
        let card_width = (screen_width * 0.78) / GALLERY_COLUMNS as f32;
        let card_gap = screen_width * 0.025;
        let grid_width = card_width * GALLERY_COLUMNS as f32
            + card_gap * (GALLERY_COLUMNS.saturating_sub(1)) as f32;

        Self {
            screen_width,
            screen_height,
            grid_top,
            grid_left: (screen_width - grid_width) / 2.0,
            row_height,
            card_width,
            card_gap,
            panel_x: screen_width * 0.08,
            panel_y: screen_height * 0.68,
            panel_width: screen_width * 0.84,
            panel_height: screen_height * 0.19,
        }
    }
}

pub fn draw_item_overview(gallery: &GalleryState, textures: &GameTextures) {
    let layout = GalleryLayout::new(screen_width(), screen_height());

    draw_gallery_title(&layout);

    for (index, item) in POWER_UP_CATALOG.iter().enumerate() {
        draw_gallery_card(
            &layout,
            index,
            item,
            index == gallery.selected_index(),
            textures,
        );
    }

    draw_item_description(&layout, gallery.selected_item());
    draw_gallery_hint(&layout);
}

pub fn draw_settings(menu: &SettingsMenuState, settings: &GameSettings) {
    const OPTION_FONT_SIZE: u16 = 30;
    const OPTION_SPACING: f32 = 58.0;

    let title = "SETTINGS";
    let dimensions = measure_text(title, None, GALLERY_TITLE_FONT_SIZE, 1.0);

    draw_text(
        title,
        (screen_width() - dimensions.width) / 2.0,
        screen_height() * 0.09,
        GALLERY_TITLE_FONT_SIZE as f32,
        WHITE,
    );

    let panel_width = (screen_width() * 0.7).min(620.0);
    let panel_height = SettingOption::ALL.len() as f32 * OPTION_SPACING + 42.0;
    let panel_x = (screen_width() - panel_width) / 2.0;
    let panel_y = screen_height() * 0.3;

    draw_rectangle(
        panel_x,
        panel_y,
        panel_width,
        panel_height,
        Color::new(0.08, 0.08, 0.10, 1.0),
    );
    draw_rectangle_lines(
        panel_x,
        panel_y,
        panel_width,
        panel_height,
        2.0,
        Color::new(0.35, 0.35, 0.38, 1.0),
    );

    for (index, option) in SettingOption::ALL.iter().enumerate() {
        let y = panel_y + 50.0 + index as f32 * OPTION_SPACING;
        let selected = *option == menu.selected_option();
        let color = if selected { YELLOW } else { WHITE };
        let value = settings.value_label(*option);
        let value_dimensions = measure_text(value, None, OPTION_FONT_SIZE, 1.0);

        draw_text(
            option.label(),
            panel_x + 62.0,
            y,
            OPTION_FONT_SIZE as f32,
            color,
        );
        draw_text(
            value,
            panel_x + panel_width - value_dimensions.width - 50.0,
            y,
            OPTION_FONT_SIZE as f32,
            color,
        );

        if selected {
            draw_text(">", panel_x + 28.0, y, OPTION_FONT_SIZE as f32, YELLOW);
        }
    }

    let hint = "Up/Down select    Left/Right change    Esc back";
    let dimensions = measure_text(hint, None, GALLERY_HINT_FONT_SIZE, 1.0);

    draw_text(
        hint,
        (screen_width() - dimensions.width) / 2.0,
        screen_height() * 0.95,
        GALLERY_HINT_FONT_SIZE as f32,
        WHITE,
    );
}

fn draw_gallery_title(layout: &GalleryLayout) {
    let title = "ITEM OVERVIEW";
    let dimensions = measure_text(title, None, GALLERY_TITLE_FONT_SIZE, 1.0);

    draw_text(
        title,
        (layout.screen_width - dimensions.width) / 2.0,
        layout.screen_height * 0.09,
        GALLERY_TITLE_FONT_SIZE as f32,
        WHITE,
    );
}

fn draw_gallery_card(
    layout: &GalleryLayout,
    index: usize,
    item: &ItemInfo,
    selected: bool,
    textures: &GameTextures,
) {
    let column = index % GALLERY_COLUMNS;
    let row = index / GALLERY_COLUMNS;
    let x = layout.grid_left + column as f32 * (layout.card_width + layout.card_gap);
    let y = layout.grid_top + row as f32 * layout.row_height;
    let height = layout.row_height * 0.88;
    let card_color = if selected {
        Color::new(0.24, 0.20, 0.08, 1.0)
    } else {
        Color::new(0.10, 0.10, 0.12, 1.0)
    };

    draw_rectangle(x, y, layout.card_width, height, card_color);
    draw_rectangle_lines(
        x,
        y,
        layout.card_width,
        height,
        if selected { 4.0 } else { 2.0 },
        if selected {
            YELLOW
        } else {
            Color::new(0.35, 0.35, 0.38, 1.0)
        },
    );

    let label_dimensions = measure_text(item.name, None, GALLERY_ITEM_FONT_SIZE, 1.0);
    let icon_size = (height * 0.58).min(layout.card_width * 0.52);
    let icon_x = x + (layout.card_width - icon_size) / 2.0;

    draw_texture_ex(
        textures.power_up(item.power_up),
        icon_x,
        y + height * 0.08,
        WHITE,
        DrawTextureParams {
            dest_size: Some(Vec2::new(icon_size, icon_size)),
            ..Default::default()
        },
    );
    draw_text(
        item.name,
        x + (layout.card_width - label_dimensions.width) / 2.0,
        y + height - height * 0.08,
        GALLERY_ITEM_FONT_SIZE as f32,
        if selected { YELLOW } else { WHITE },
    );
}

fn draw_item_description(layout: &GalleryLayout, item: &ItemInfo) {
    let name_dimensions = measure_text(item.name, None, DESCRIPTION_TITLE_SIZE, 1.0);
    let description_dimensions = measure_text(item.description, None, DESCRIPTION_FONT_SIZE, 1.0);

    draw_rectangle(
        layout.panel_x,
        layout.panel_y,
        layout.panel_width,
        layout.panel_height,
        Color::new(0.08, 0.08, 0.10, 1.0),
    );
    draw_rectangle_lines(
        layout.panel_x,
        layout.panel_y,
        layout.panel_width,
        layout.panel_height,
        2.0,
        YELLOW,
    );
    draw_text(
        item.name,
        (layout.screen_width - name_dimensions.width) / 2.0,
        layout.panel_y + layout.panel_height * 0.38,
        DESCRIPTION_TITLE_SIZE as f32,
        YELLOW,
    );
    draw_text(
        item.description,
        (layout.screen_width - description_dimensions.width) / 2.0,
        layout.panel_y + layout.panel_height * 0.72,
        DESCRIPTION_FONT_SIZE as f32,
        WHITE,
    );
}

fn draw_gallery_hint(layout: &GalleryLayout) {
    let hint = "Arrow keys to browse    Esc to go back";
    let dimensions = measure_text(hint, None, GALLERY_HINT_FONT_SIZE, 1.0);

    draw_text(
        hint,
        (layout.screen_width - dimensions.width) / 2.0,
        layout.screen_height * 0.95,
        GALLERY_HINT_FONT_SIZE as f32,
        WHITE,
    );
}
