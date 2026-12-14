use macroquad::{
    camera::{Camera2D, set_camera},
    color::{Color, WHITE, YELLOW},
    math::{Rect, Vec2},
    shapes::{draw_rectangle, draw_rectangle_lines},
    text::{draw_text, measure_text},
    texture::{DrawTextureParams, draw_texture_ex},
    window::{screen_height, screen_width},
};

use crate::{
    entities::PowerUp,
    game::GameTextures,
    menu::{GALLERY_COLUMNS, GalleryState, ItemInfo, MenuOption, POWER_UP_CATALOG},
    settings::{GameSettings, SettingOption, SettingsMenuState},
};

// Keep menu text and hit targets in the same coordinate system on small canvases.
fn ui_scale() -> f32 {
    (screen_width() / 600.0)
        .min(screen_height() / 480.0)
        .clamp(0.01, 1.0)
}

fn ui_width() -> f32 {
    screen_width() / ui_scale()
}
fn ui_height() -> f32 {
    screen_height() / ui_scale()
}

pub fn set_ui_camera() {
    set_camera(&Camera2D {
        target: Vec2::new(ui_width() / 2., ui_height() / 2.),
        zoom: Vec2::new(2. / ui_width(), 2. / ui_height()),
        ..Default::default()
    });
}

fn menu_baseline(index: usize) -> f32 {
    ui_height() * 0.45 + index as f32 * menu_spacing()
}

fn menu_spacing() -> f32 {
    (ui_height() * 0.1).clamp(48., 84.)
}
const SETTING_SPACING: f32 = 58.;
fn setting_baseline(index: usize) -> f32 {
    ui_height() * 0.3 + 50. + index as f32 * SETTING_SPACING
}

fn settings_width() -> f32 {
    (ui_width() * 0.94).min(620.)
}

pub fn menu_at(point: Vec2) -> Option<MenuOption> {
    let point = point / ui_scale();
    let spacing = menu_spacing();
    MenuOption::ALL
        .into_iter()
        .enumerate()
        .find_map(|(i, option)| {
            let baseline = menu_baseline(i);
            Rect::new(
                ui_width() / 2. - 175.,
                baseline - 12. - spacing / 2.,
                350.,
                spacing,
            )
            .contains(point)
            .then_some(option)
        })
}

pub fn setting_at(point: Vec2) -> Option<SettingOption> {
    let point = point / ui_scale();
    let width = settings_width();
    SettingOption::ALL
        .into_iter()
        .enumerate()
        .find_map(|(i, option)| {
            let top = setting_baseline(i) - 40.;
            Rect::new((ui_width() - width) / 2., top, width, SETTING_SPACING)
                .contains(point)
                .then_some(option)
        })
}

pub fn item_at(point: Vec2) -> Option<usize> {
    let layout = GalleryLayout::new(ui_width(), ui_height());
    (0..POWER_UP_CATALOG.len()).find(|&i| layout.card(i).contains(point / ui_scale()))
}

pub fn back_at(point: Vec2) -> bool {
    point.y >= screen_height() * 0.88
}

pub fn pause_button() -> Rect {
    Rect::new(screen_width() - 48., 0., 48., 48.)
}

pub fn draw_pause_button() {
    let button = pause_button();
    draw_rectangle(button.x + 5., 5., 38., 38., Color::new(0., 0., 0., 0.75));
    for x in [button.x + 16., button.x + 27.] {
        draw_rectangle(x, 14., 5., 20., WHITE);
    }
}

fn draw_centered_text(text: &str, font_size: u16, color: Color) {
    // Optional: draw a semi-transparent background overlay to make the text pop
    draw_rectangle(
        0.0,
        0.0,
        ui_width(),
        ui_height(),
        Color::new(0.0, 0.0, 0.0, 0.5),
    );

    let dimensions = measure_text(text, None, font_size, 1.0);
    let x = (ui_width() - dimensions.width) / 2.0;
    let y = (ui_height() - dimensions.height) / 2.0 + dimensions.offset_y;
    draw_text(text, x, y, font_size as f32, color);
}

pub fn draw_level_cleared(level: usize) {
    draw_centered_text(
        &format!("Level {level} clear! Tap or press Space"),
        30,
        YELLOW,
    );
}

pub fn draw_pause(level: usize) {
    draw_centered_text(&format!("Level {level} paused - Tap or press P"), 30, WHITE);
}

pub fn draw_menu(selected_option: MenuOption) {
    const TITLE_FONT_SIZE: u16 = 64;
    const OPTION_FONT_SIZE: u16 = 32;

    let title = "SEP PONG";
    let title_dimensions = measure_text(title, None, TITLE_FONT_SIZE, 1.0);

    draw_text(
        title,
        (ui_width() - title_dimensions.width) / 2.0,
        ui_height() * 0.3,
        TITLE_FONT_SIZE as f32,
        WHITE,
    );

    for (index, option) in MenuOption::ALL.iter().enumerate() {
        let dimensions = measure_text(option.label(), None, OPTION_FONT_SIZE, 1.0);
        let x = (ui_width() - dimensions.width) / 2.0;
        let y = menu_baseline(index);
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

    let hint = "Tap an option or use arrows and Enter";
    let movement = "Drag to move, lift to release sticky balls";
    let movement_width = measure_text(movement, None, 20, 1.0).width;
    draw_text(
        movement,
        (ui_width() - movement_width) / 2.,
        ui_height() * 0.92,
        20.,
        WHITE,
    );
    let hint_dimensions = measure_text(hint, None, 20, 1.0);
    draw_text(
        hint,
        (ui_width() - hint_dimensions.width) / 2.0,
        ui_height() * 0.85,
        20.0,
        WHITE,
    );
}

const GALLERY_TITLE_FONT_SIZE: u16 = 42;
const GALLERY_ITEM_FONT_SIZE: u16 = 17;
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
    fn card(&self, index: usize) -> Rect {
        let column = index % GALLERY_COLUMNS;
        let row = index / GALLERY_COLUMNS;
        let x = self.grid_left + column as f32 * (self.card_width + self.card_gap);
        let y = self.grid_top + row as f32 * self.row_height;
        let height = self.row_height * 0.88;
        Rect::new(x, y, self.card_width, height)
    }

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

pub fn draw_item_overview(gallery: &GalleryState, textures: &GameTextures, enabled: &[PowerUp]) {
    let layout = GalleryLayout::new(ui_width(), ui_height());

    // Cache labels before drawing so a growing font atlas cannot invalidate
    // earlier cards in the same WebGL frame.
    for item in POWER_UP_CATALOG {
        measure_text(item.name, None, GALLERY_ITEM_FONT_SIZE, 1.);
    }
    measure_text("ON OFF", None, GALLERY_HINT_FONT_SIZE, 1.);
    draw_gallery_title(&layout);

    for (index, item) in POWER_UP_CATALOG.iter().enumerate() {
        draw_gallery_card(
            &layout,
            index,
            item,
            index == gallery.selected_index(),
            enabled.contains(&item.power_up),
            textures,
        );
    }

    draw_item_description(&layout, gallery.selected_item());
    draw_gallery_hint(&layout);
}

pub fn draw_settings(menu: &SettingsMenuState, settings: &GameSettings) {
    const OPTION_FONT_SIZE: u16 = 30;

    let title = "SETTINGS";
    let dimensions = measure_text(title, None, GALLERY_TITLE_FONT_SIZE, 1.0);

    draw_text(
        title,
        (ui_width() - dimensions.width) / 2.0,
        ui_height() * 0.09,
        GALLERY_TITLE_FONT_SIZE as f32,
        WHITE,
    );

    let panel_width = settings_width();
    let panel_height = SettingOption::ALL.len() as f32 * SETTING_SPACING + 42.0;
    let panel_x = (ui_width() - panel_width) / 2.0;
    let panel_y = ui_height() * 0.3;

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
        let y = setting_baseline(index);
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

    let hint = "Tap a row to change    |    Tap here or Esc to go back";
    let dimensions = measure_text(hint, None, GALLERY_HINT_FONT_SIZE, 1.0);

    draw_text(
        hint,
        (ui_width() - dimensions.width) / 2.0,
        ui_height() * 0.95,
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
    enabled: bool,
    textures: &GameTextures,
) {
    let Rect {
        x, y, h: height, ..
    } = layout.card(index);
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

    if matches!(item.power_up, PowerUp::Pool | PowerUp::Beamer) {
        let texture = textures.power_up(item.power_up);
        let width = (icon_size * texture.width() / texture.height()).min(layout.card_width * 0.9);
        let size = Vec2::new(width, width * texture.height() / texture.width());
        draw_texture_ex(
            texture,
            x + (layout.card_width - width) / 2.,
            y + height * 0.08 + (icon_size - size.y) / 2.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
    } else if matches!(item.power_up, PowerUp::PartyBox) {
        super::partybox::draw_speaker(
            &textures.partybox,
            Vec2::new(
                x + layout.card_width / 2.,
                y + height * 0.08 + icon_size / 2.,
            ),
            icon_size,
            macroquad::time::get_time() as f32,
        );
    } else {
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
    }
    if !enabled {
        draw_rectangle(
            x + 3.,
            y + 3.,
            layout.card_width - 6.,
            height - 6.,
            Color::new(0., 0., 0., 0.66),
        );
    }
    draw_text(
        if enabled { "ON" } else { "OFF" },
        x + 7.,
        y + 20.,
        GALLERY_HINT_FONT_SIZE as f32,
        if enabled {
            Color::from_rgba(104, 235, 173, 255)
        } else {
            Color::from_rgba(255, 123, 118, 255)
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
    let hint = "Tap or Space to toggle    |    Tap here or Esc to go back";
    let dimensions = measure_text(hint, None, GALLERY_HINT_FONT_SIZE, 1.0);

    draw_text(
        hint,
        (layout.screen_width - dimensions.width) / 2.0,
        layout.screen_height * 0.95,
        GALLERY_HINT_FONT_SIZE as f32,
        WHITE,
    );
}
