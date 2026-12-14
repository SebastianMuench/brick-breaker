use macroquad::prelude::*;

#[derive(Clone, Copy)]
enum Icon {
    Image(&'static str),
    Pixel(&'static str),
    PirateBox,
}

#[derive(Clone, Copy)]
pub struct ItemInfo {
    pub power_up: PowerUp,
    pub name: &'static str,
    pub description: &'static str,
    pub size: (f32, f32),
    pub centered: bool,
    pub weight: u32,
    icon: Icon,
}

// Generate the enum and its lookup table together so their indexes always agree.
macro_rules! catalog {
    ($($kind:ident { $($fields:tt)* }),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum PowerUp { $($kind),+ }
        pub const POWER_UP_CATALOG: &[ItemInfo] = &[
            $(ItemInfo { power_up: PowerUp::$kind, $($fields)* }),+
        ];
    };
}

catalog! {
    ExtraBall {
        name: "Extra Ball",
        description: "Adds another ball to the playing field.",
        icon: Icon::Image("assets/holy-energy.png"),
        size: (40., 35.),
        centered: false,
        weight: 1,
    },
    PaddleExpand {
        name: "Paddle Expand",
        description: "Temporarily gives you a much wider paddle.",
        icon: Icon::Image("assets/monster.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    RainbowMode {
        name: "Rainbow Mode",
        description: "Covers the game in a shifting rainbow of colors.",
        icon: Icon::Image("assets/magic-mushroom-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    FireBall {
        name: "Fire Ball",
        description: "Sets every ball on fire so it burns through blocks.",
        icon: Icon::Image("assets/fireball-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    BeerFountain {
        name: "Beer Fountain",
        description: "Turns your bottle upright and blasts balls upward.",
        icon: Icon::Image("assets/beer-funnel-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    StickyPaddle {
        name: "Sticky Paddle",
        description: "Catches balls on the paddle. Lift finger or press Space.",
        icon: Icon::Image("assets/camel-balls-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    Grill {
        name: "Grill",
        description: "Fires up the blocks and turns them into hot charcoal.",
        icon: Icon::Image("assets/grill-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    Cowbell {
        name: "Cowbell",
        description: "Skall! Three Yachter toasts knock balls upward.",
        icon: Icon::Image("assets/cowbell-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    PartyBox {
        name: "JBL PartyBox 300",
        description: "Eight bass waves briefly slow the balls they touch.",
        icon: Icon::Image("assets/partybox-300.png"),
        size: (28., 56.),
        centered: true,
        weight: 1,
    },
    Pool {
        name: "Pool",
        description: "Rising water bounces balls back for eight seconds.",
        icon: Icon::Image("assets/pool-power-up.png"),
        size: (54., 24.),
        centered: true,
        weight: 1,
    },
    Beamer {
        name: "Beamer",
        description: "Mirrors balls for 12s. Only catch the real ones.",
        icon: Icon::Pixel("assets/beamer-power-up.png"),
        size: (48., 30.),
        centered: true,
        weight: 1,
    },
    Kenner {
        name: "KENNER!",
        description: "Wer sieht noch was? KENNER! Takes over your paddle.",
        icon: Icon::Pixel("assets/kenner-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    LavaLamp {
        name: "Lava Lamp",
        description: "Glowing lava blobs rise from your paddle and damage bricks.",
        icon: Icon::Pixel("assets/lava-lamp-power-up.png"),
        size: (24., 64.),
        centered: true,
        weight: 1,
    },
    ElDorado {
        name: "El Dorado",
        description: "Reach the golden temple and choose an expedition hero.",
        icon: Icon::Pixel("assets/el-dorado.png"),
        size: (40., 50.),
        centered: true,
        weight: 1,
    },
    VerraeterAnBord {
        name: "Verräter an Bord!",
        description: "Pick the mutineer to unleash the Kraken on a row of bricks.",
        icon: Icon::PirateBox,
        size: (34., 48.),
        centered: true,
        weight: 1,
    },
}
impl PowerUp {
    pub fn info(self) -> &'static ItemInfo {
        &POWER_UP_CATALOG[self as usize]
    }

    pub fn choose(items: &[Self]) -> Option<Self> {
        let total: u32 = items.iter().map(|p| p.info().weight).sum();
        if total == 0 {
            return None;
        }
        let mut ticket = rand::gen_range(0, total);
        items.iter().copied().find(|p| {
            let weight = p.info().weight;
            if ticket < weight {
                true
            } else {
                ticket -= weight;
                false
            }
        })
    }
}

#[derive(Clone)]
pub struct PickupTextures(Vec<Texture2D>);

impl PickupTextures {
    pub async fn load(pirate_box: &Texture2D) -> Self {
        let mut textures = Vec::with_capacity(POWER_UP_CATALOG.len());
        for item in POWER_UP_CATALOG {
            let texture = match item.icon {
                Icon::PirateBox => pirate_box.clone(),
                Icon::Image(path) | Icon::Pixel(path) => {
                    let texture = load_texture(path).await.unwrap();
                    if matches!(item.icon, Icon::Pixel(_)) {
                        texture.set_filter(FilterMode::Nearest);
                    }
                    texture
                }
            };
            textures.push(texture);
        }
        Self(textures)
    }
    pub fn get(&self, kind: PowerUp) -> &Texture2D {
        &self.0[kind as usize]
    }
}
