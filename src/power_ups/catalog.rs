use crate::settings::Language;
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
    name: Localized,
    description: Localized,
    pub size: (f32, f32),
    pub centered: bool,
    pub weight: u32,
    icon: Icon,
}

#[derive(Clone, Copy)]
struct Localized(&'static str, &'static str);

impl ItemInfo {
    pub fn name(&self, lang: Language) -> &'static str {
        lang.pick(self.name.0, self.name.1)
    }

    pub fn description(&self, lang: Language) -> &'static str {
        lang.pick(self.description.0, self.description.1)
    }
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
        name: Localized("HOLY Energy", "HOLY Energy"),
        description: Localized("Bringt einen weiteren Ball ins Spiel.", "Adds another ball to the board."),
        icon: Icon::Image("assets/holy-energy.png"),
        size: (40., 35.),
        centered: false,
        weight: 1,
    },
    PaddleExpand {
        name: Localized("Monster Energy", "Monster Energy"),
        description: Localized("Verbreitert kurz deinen Schläger.", "Temporarily widens your paddle."),
        icon: Icon::Image("assets/monster.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    RainbowMode {
        name: Localized("Zauberpilz", "Magic Mushroom"),
        description: Localized("Taucht das Spiel in wechselnde Regenbogenfarben.", "Cycles the game through the colors of the rainbow."),
        icon: Icon::Image("assets/magic-mushroom-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    FireBall {
        name: Localized("Fireball", "Fireball"),
        description: Localized("Alle Bälle brennen und durchschlagen Steine.", "Sets all balls on fire so they burn through bricks."),
        icon: Icon::Image("assets/fireball-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    BeerFountain {
        name: Localized("Biertrichter", "Beer Funnel"),
        description: Localized("Stellt die Flasche auf und schießt Bälle nach oben.", "Turns the bottle upright and blasts balls upward."),
        icon: Icon::Image("assets/beer-funnel-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    StickyPaddle {
        name: Localized("Camel Balls", "Camel Balls"),
        description: Localized("Bälle kleben fest. Finger heben oder Leertaste drücken.", "Balls stick to the paddle. Lift or press Space."),
        icon: Icon::Image("assets/camel-balls-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    Grill {
        name: Localized("Grill", "Grill"),
        description: Localized("Verwandelt die Steine in glühende Kohlen.", "Turns the bricks into hot coals."),
        icon: Icon::Image("assets/grill-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    Cowbell {
        name: Localized("Kuhglocke", "Cowbell"),
        description: Localized("Drei Yachter stoßen an und schlagen Bälle nach oben.", "Three Yachter toasts knock balls upward."),
        icon: Icon::Image("assets/cowbell-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    PartyBox {
        name: Localized("JBL PartyBox 300", "JBL PartyBox 300"),
        description: Localized("Acht Basswellen bremsen getroffene Bälle kurz ab.", "Eight bass waves briefly slow balls on contact."),
        icon: Icon::Image("assets/partybox-300.png"),
        size: (28., 56.),
        centered: true,
        weight: 1,
    },
    Pool {
        name: Localized("Pool", "Pool"),
        description: Localized("Das Wasser lässt Bälle acht Sekunden lang abprallen.", "Rising water bounces balls back for eight seconds."),
        icon: Icon::Image("assets/pool-power-up.png"),
        size: (54., 24.),
        centered: true,
        weight: 1,
    },
    Beamer {
        name: Localized("Beamer", "Projector"),
        description: Localized("Spiegelt Bälle für 12 s. Fang nur die echten!", "Mirrors balls for 12 seconds. Catch only the real ones!"),
        icon: Icon::Pixel("assets/beamer-power-up.png"),
        size: (48., 30.),
        centered: true,
        weight: 1,
    },
    Kenner {
        name: Localized("KENNER!", "KENNER!"),
        description: Localized("Übernimmt die Steuerung deines Schlägers.", "Takes control of your paddle."),
        icon: Icon::Pixel("assets/kenner-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    LavaLamp {
        name: Localized("Lavalampe", "Lava Lamp"),
        description: Localized("Lava steigt vom Schläger auf und beschädigt Steine.", "Lava rises from your paddle and damages bricks."),
        icon: Icon::Pixel("assets/lava-lamp-power-up.png"),
        size: (24., 64.),
        centered: true,
        weight: 1,
    },
    ElDorado {
        name: Localized("El Dorado", "El Dorado"),
        description: Localized("Erreiche den goldenen Tempel und wähle einen Helden.", "Reach the golden temple and choose a hero."),
        icon: Icon::Pixel("assets/el-dorado.png"),
        size: (40., 50.),
        centered: true,
        weight: 1,
    },
    VerraeterAnBord {
        name: Localized("Verräter an Bord!", "Traitor on Board!"),
        description: Localized("Finde den Meuterer. Der Kraken trifft eine Steinreihe.", "Find the mutineer to unleash the Kraken on a row of bricks."),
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
