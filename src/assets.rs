use crate::{
    draw,
    entities::{FIRE_BALL_FRAMES, PowerUp},
    power_ups::PickupTextures,
};
use macroquad::texture::{Texture2D, load_image, load_texture};

#[derive(Clone)]
pub struct GameTextures {
    pub clubhouse: [Texture2D; 2],
    pub portraits: Texture2D,
    pub speed_icons: [Texture2D; 3],
    pub pirates: draw::pirates::Art,
    pub rooms: draw::background::Rooms,
    pub paddle: Texture2D,
    pub paddle_outline: Option<Texture2D>,
    pub block: Texture2D,
    pub spider_pig: Texture2D,
    pub sauna_eyes: Texture2D,
    pub ball: Texture2D,
    pub pickups: PickupTextures,
    pub fire_ball_effects: [Texture2D; FIRE_BALL_FRAMES],
    pub upright_beer_bottle: Texture2D,
    pub kenner_puppet: Texture2D,
    pub toast_sheet: Texture2D,
    pub charcoal_block_sheet: Texture2D,
}

impl GameTextures {
    pub async fn load() -> Self {
        let (paddle, paddle_outline, upright_beer_bottle) = if crate::touch_layout() {
            // Derive the rim and fountain from the same small sprite on phones.
            let mut image = load_image("assets/yachter-mobile.png").await.unwrap();
            let paddle = Texture2D::from_image(&image);
            let source = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                image.width() as u32,
                image.height() as u32,
                image.bytes.as_slice(),
            )
            .unwrap();
            let upright = image::imageops::rotate270(&source);
            let bottle = Texture2D::from_rgba8(image.height, image.width, &upright);
            for pixel in image.get_image_data_mut() {
                pixel[..3].fill(255);
            }
            (paddle, Some(Texture2D::from_image(&image)), bottle)
        } else {
            (
                load_texture("assets/yachter.png").await.unwrap(),
                None,
                load_texture("assets/yachter-upright.png").await.unwrap(),
            )
        };
        let sauna_eyes = load_texture("assets/sauna-eyes.png").await.unwrap();
        sauna_eyes.set_filter(macroquad::texture::FilterMode::Nearest);
        let portraits = load_texture("assets/expedition-heroes.png").await.unwrap();
        portraits.set_filter(macroquad::texture::FilterMode::Nearest);
        let (pirates, box_art) = draw::pirates::Art::load().await;
        let kenner_puppet = load_texture("assets/kenner-puppet.png").await.unwrap();
        kenner_puppet.set_filter(macroquad::texture::FilterMode::Nearest);
        let clubhouse = [
            load_texture("assets/clubhouse.png").await.unwrap(),
            load_texture("assets/clubhouse-open.png").await.unwrap(),
        ];
        for scene in &clubhouse {
            scene.set_filter(macroquad::texture::FilterMode::Nearest);
        }
        Self {
            clubhouse,
            portraits,
            speed_icons: [
                load_texture("assets/speed-slow.png").await.unwrap(),
                load_texture("assets/speed-normal.png").await.unwrap(),
                load_texture("assets/speed-fast.png").await.unwrap(),
            ],
            pickups: PickupTextures::load(box_art).await,
            pirates,
            rooms: draw::background::Rooms::load().await,
            paddle,
            paddle_outline,
            spider_pig: load_texture("assets/spider-pig.png").await.unwrap(),
            sauna_eyes,
            block: load_texture("assets/block.png").await.unwrap(),
            ball: load_texture("assets/bottle-cap.png").await.unwrap(),
            fire_ball_effects: [
                load_texture("assets/fireball-beercap-0.png").await.unwrap(),
                load_texture("assets/fireball-beercap-1.png").await.unwrap(),
                load_texture("assets/fireball-beercap-2.png").await.unwrap(),
                load_texture("assets/fireball-beercap-3.png").await.unwrap(),
                load_texture("assets/fireball-beercap-4.png").await.unwrap(),
            ],
            upright_beer_bottle,
            toast_sheet: load_texture("assets/yachter-toast.png").await.unwrap(),
            kenner_puppet,
            charcoal_block_sheet: load_texture("assets/charcoal-block-sheet.png")
                .await
                .unwrap(),
        }
    }

    pub fn power_up(&self, power_up: PowerUp) -> &Texture2D {
        self.pickups.get(power_up)
    }
}
