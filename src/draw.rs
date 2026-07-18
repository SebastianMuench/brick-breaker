use macroquad::{
    camera::{Camera2D, set_camera},
    color::{Color, WHITE, YELLOW},
    math::{Rect as TextureRect, Vec2, vec2},
    shapes::{draw_rectangle, draw_rectangle_lines},
    text::{draw_text, measure_text},
    texture::{DrawTextureParams, draw_texture_ex},
    time::get_time,
    window::{screen_height, screen_width},
};

use crate::{
    BLOCKS_H, BLOCKS_W, WORLD_H, WORLD_W,
    entities::{
        BEER_FOUNTAIN_FRAME_COUNT, BEER_FOUNTAIN_FRAME_TIME, BallEffect,
        CHARCOAL_BLOCK_FRAME_COUNT, CHARCOAL_BLOCK_FRAME_TIME, FallingPowerUp,
    },
    game::{Game, GameTextures},
    menu::{GALLERY_COLUMNS, GalleryState, ItemInfo, MenuOption, POWER_UP_CATALOG},
    settings::{GameSettings, SettingOption, SettingsMenuState},
};

const FIRE_BALL_EFFECT_SCALE: f32 = 1.4;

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

pub fn draw_game(game: &Game) {
    let color = get_color(game);

    draw_player(game, color);

    for ball in game.entities.balls.iter() {
        match ball.ball_effect {
            BallEffect::Normal => {
                draw_texture_ex(
                    &game.textures.ball,
                    ball.x - ball.radius,
                    ball.y - ball.radius,
                    color,
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(ball.radius * 2.0, ball.radius * 2.0)),
                        ..Default::default()
                    },
                );
            }
            BallEffect::Fire { animation, .. } => {
                let fire_ball_effect_texture = &game.textures.fire_ball_effects[animation.frame];
                let effect_size = ball.radius * 2.0 * FIRE_BALL_EFFECT_SCALE;
                let effect_offset = effect_size / 2.0;

                draw_texture_ex(
                    fire_ball_effect_texture,
                    ball.x - effect_offset,
                    ball.y - effect_offset,
                    color,
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(effect_size, effect_size)),
                        ..Default::default()
                    },
                );
            }
        }
    }

    for (j, row) in game.entities.blocks.iter().enumerate().take(BLOCKS_H) {
        for (i, block) in row.iter().enumerate().take(BLOCKS_W) {
            if block.active {
                let block_width = WORLD_W / BLOCKS_W as f32;
                let block_height = WORLD_H / (2.0 * BLOCKS_H as f32);
                let grill_active = game.timers.grill_end_time > 0.0;
                let texture = if grill_active {
                    &game.textures.charcoal_block_sheet
                } else {
                    &game.textures.block
                };
                let source = if grill_active {
                    let frame_width = game.textures.charcoal_block_sheet.width()
                        / CHARCOAL_BLOCK_FRAME_COUNT as f32;
                    let frame_height = game.textures.charcoal_block_sheet.height();
                    let frame = ((get_time() / CHARCOAL_BLOCK_FRAME_TIME) as usize + i + j)
                        % CHARCOAL_BLOCK_FRAME_COUNT;

                    Some(TextureRect::new(
                        frame as f32 * frame_width,
                        0.0,
                        frame_width,
                        frame_height,
                    ))
                } else {
                    None
                };

                draw_texture_ex(
                    texture,
                    i as f32 * block_width,
                    j as f32 * block_height,
                    color,
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(block_width, block_height)),
                        source,
                        ..Default::default()
                    },
                );
            }
        }
    }

    // falling power ups
    for power_up in game.entities.falling_power_ups.iter() {
        draw_power_up(game, power_up, color);
    }
}

fn draw_player(game: &Game, color: Color) {
    if game.timers.beer_fountain_end_time > 0.0 {
        draw_beer_fountain(game, color);
    } else {
        draw_texture_ex(
            &game.textures.paddle,
            game.entities.player.x,
            game.entities.player.y,
            color,
            DrawTextureParams {
                dest_size: Some(Vec2::new(
                    game.entities.player.width,
                    game.entities.player.height,
                )),
                ..Default::default()
            },
        );
    }
}

fn draw_power_up(game: &Game, power_up: &FallingPowerUp, color: Color) {
    let texture = game.textures.power_up(power_up.power_up);

    draw_texture_ex(
        texture,
        power_up.x,
        power_up.y,
        color,
        DrawTextureParams {
            dest_size: Some(Vec2::new(power_up.width, power_up.height)),
            ..Default::default()
        },
    );
}

fn draw_beer_fountain(game: &Game, color: Color) {
    let fountain = game.entities.player.beer_fountain_rect();
    let bottle = game.entities.player.upright_beer_bottle_rect();
    let splash = game.entities.player.beer_fountain_splash_rect();
    let frame_width = game.textures.beer_fountain_sheet.width() / BEER_FOUNTAIN_FRAME_COUNT as f32;
    let frame_height = game.textures.beer_fountain_sheet.height();
    let frame = ((get_time() / BEER_FOUNTAIN_FRAME_TIME) as usize) % BEER_FOUNTAIN_FRAME_COUNT;

    draw_texture_ex(
        &game.textures.beer_fountain_sheet,
        fountain.x,
        fountain.y,
        color,
        DrawTextureParams {
            dest_size: Some(Vec2::new(fountain.width, fountain.height)),
            source: Some(TextureRect::new(
                frame as f32 * frame_width,
                0.0,
                frame_width,
                frame_height,
            )),
            ..Default::default()
        },
    );

    draw_texture_ex(
        &game.textures.upright_beer_bottle,
        bottle.x,
        bottle.y,
        color,
        DrawTextureParams {
            dest_size: Some(Vec2::new(bottle.width, bottle.height)),
            ..Default::default()
        },
    );

    if game.timers.beer_fountain_splash_end_time > 0.0 {
        draw_texture_ex(
            &game.textures.beer_fountain_splash,
            splash.x,
            splash.y,
            color,
            DrawTextureParams {
                dest_size: Some(Vec2::new(splash.width, splash.height)),
                ..Default::default()
            },
        );
    }
}

pub fn set_game_camera() {
    set_camera(&Camera2D {
        zoom: vec2(2.0 / WORLD_W, 2.0 / WORLD_H),
        target: vec2(WORLD_W / 2.0, WORLD_H / 2.0),
        ..Default::default()
    });
}

fn get_color(game: &Game) -> Color {
    if game.timers.rainbow_mode_end_time > 0.0 {
        let t = get_time() as f32;
        Color::new(
            (t * 2.0).sin() * 0.5 + 0.5,
            (t * 2.0 + 2.0).sin() * 0.5 + 0.5,
            (t * 2.0 + 4.0).sin() * 0.5 + 0.5,
            1.0,
        )
    } else {
        WHITE
    }
}
