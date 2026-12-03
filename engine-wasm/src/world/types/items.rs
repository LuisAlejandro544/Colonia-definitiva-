// world/types/items.rs — Tipos de objetos físicos en el suelo o almacenados,
// sus códigos de sprite, categorías, durabilidad base y textos del Manual.

use crate::pixel_art::ToolKind;

use super::structures::CropKind;

/// Tipos de objetos físicos tirados en el suelo o depositados en zonas de almacenamiento.
/// Sus códigos 0..=26 coinciden directamente con `carry_kind` en `pixel_art::generate_colonist_frame`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorItemKind {
    Wood = 0,          // Madera de Roble
    Stone = 1,
    Berries = 2,
    Shovel = 3,        // Pala
    Pickaxe = 4,       // Pico
    Sword = 5,         // Espada
    Axe = 6,           // Hacha
    Hoe = 7,           // Azada
    Potato = 8,        // Papas
    Carrot = 9,        // Zanahorias
    Sticks = 10,       // Palos (al cortar arbustos)
    WoodPine = 11,     // Madera de Pino
    WoodWillow = 12,   // Madera de Sauce
    WoodPalm = 13,     // Madera de Palma
    Plank = 14,        // Tablones de madera
    WoodenCup = 15,    // Vaso de madera
    WoodenBucket = 16, // Cubo de madera
    WoodenDoor = 17,   // Puerta de madera portátil
    WoodenBarrel = 18, // Barril artesanal
    PotatoSeed = 19,   // Semillas de Papa
    CarrotSeed = 20,   // Semillas de Zanahoria
    Coal = 21,         // Carbón mineral
    Chisel = 22,       // Cincel de masón
    StoneBrick = 23,   // Ladrillos de piedra
    FurnaceItem = 24,  // Horno de piedra portátil
    StatueItem = 25,   // Estatua tallada portátil
    TreeSapling = 26,  // Brote de árbol plantable
}

impl FloorItemKind {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => FloorItemKind::Wood,
            1 => FloorItemKind::Stone,
            2 => FloorItemKind::Berries,
            3 => FloorItemKind::Shovel,
            4 => FloorItemKind::Pickaxe,
            5 => FloorItemKind::Sword,
            6 => FloorItemKind::Axe,
            7 => FloorItemKind::Hoe,
            8 => FloorItemKind::Potato,
            9 => FloorItemKind::Carrot,
            10 => FloorItemKind::Sticks,
            11 => FloorItemKind::WoodPine,
            12 => FloorItemKind::WoodWillow,
            13 => FloorItemKind::WoodPalm,
            14 => FloorItemKind::Plank,
            15 => FloorItemKind::WoodenCup,
            16 => FloorItemKind::WoodenBucket,
            17 => FloorItemKind::WoodenDoor,
            18 => FloorItemKind::WoodenBarrel,
            19 => FloorItemKind::PotatoSeed,
            20 => FloorItemKind::CarrotSeed,
            21 => FloorItemKind::Coal,
            22 => FloorItemKind::Chisel,
            23 => FloorItemKind::StoneBrick,
            24 => FloorItemKind::FurnaceItem,
            25 => FloorItemKind::StatueItem,
            _ => FloorItemKind::TreeSapling,
        }
    }

    pub fn is_wood(self) -> bool {
        matches!(
            self,
            FloorItemKind::Wood
                | FloorItemKind::WoodPine
                | FloorItemKind::WoodWillow
                | FloorItemKind::WoodPalm
        )
    }

    pub fn is_plank(self) -> bool {
        self == FloorItemKind::Plank
    }

    pub fn is_seed_for(self, crop: CropKind) -> bool {
        matches!(
            (self, crop),
            (FloorItemKind::PotatoSeed, CropKind::Potato)
                | (FloorItemKind::CarrotSeed, CropKind::Carrot)
        )
    }

    pub fn wood_from_tree_species(species: u8) -> Self {
        match species % 4 {
            0 => FloorItemKind::Wood,
            1 => FloorItemKind::WoodPine,
            2 => FloorItemKind::WoodWillow,
            _ => FloorItemKind::WoodPalm,
        }
    }

    pub fn from_tool(t: ToolKind) -> Option<Self> {
        match t {
            ToolKind::None => None,
            ToolKind::Shovel => Some(FloorItemKind::Shovel),
            ToolKind::Pickaxe => Some(FloorItemKind::Pickaxe),
            ToolKind::Sword => Some(FloorItemKind::Sword),
            ToolKind::Axe => Some(FloorItemKind::Axe),
            ToolKind::Hoe => Some(FloorItemKind::Hoe),
            ToolKind::Chisel => Some(FloorItemKind::Chisel),
        }
    }

    pub fn to_tool(self) -> Option<ToolKind> {
        match self {
            FloorItemKind::Shovel => Some(ToolKind::Shovel),
            FloorItemKind::Pickaxe => Some(ToolKind::Pickaxe),
            FloorItemKind::Sword => Some(ToolKind::Sword),
            FloorItemKind::Axe => Some(ToolKind::Axe),
            FloorItemKind::Hoe => Some(ToolKind::Hoe),
            FloorItemKind::Chisel => Some(ToolKind::Chisel),
            _ => None,
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            FloorItemKind::Wood => "Madera de Roble",
            FloorItemKind::Stone => "Piedra",
            FloorItemKind::Berries => "Bayas",
            FloorItemKind::Shovel => "Pala",
            FloorItemKind::Pickaxe => "Pico",
            FloorItemKind::Sword => "Espada",
            FloorItemKind::Axe => "Hacha",
            FloorItemKind::Hoe => "Azada",
            FloorItemKind::Potato => "Papas",
            FloorItemKind::Carrot => "Zanahorias",
            FloorItemKind::Sticks => "Palos",
            FloorItemKind::WoodPine => "Madera de Pino",
            FloorItemKind::WoodWillow => "Madera de Sauce",
            FloorItemKind::WoodPalm => "Madera de Palma",
            FloorItemKind::Plank => "Tablones",
            FloorItemKind::WoodenCup => "Vaso de madera",
            FloorItemKind::WoodenBucket => "Cubo de madera",
            FloorItemKind::WoodenDoor => "Puerta de madera",
            FloorItemKind::WoodenBarrel => "Barril de madera",
            FloorItemKind::PotatoSeed => "Semillas de Papa",
            FloorItemKind::CarrotSeed => "Semillas de Zanahoria",
            FloorItemKind::Coal => "Carbón",
            FloorItemKind::Chisel => "Cincel",
            FloorItemKind::StoneBrick => "Ladrillos de piedra",
            FloorItemKind::FurnaceItem => "Horno portátil",
            FloorItemKind::StatueItem => "Estatua portátil",
            FloorItemKind::TreeSapling => "Brote de árbol",
        }
    }

    /// Categoría de manual del objeto para inspección en el juego.
    pub fn category_es(self) -> &'static str {
        match self {
            FloorItemKind::Wood
            | FloorItemKind::WoodPine
            | FloorItemKind::WoodWillow
            | FloorItemKind::WoodPalm
            | FloorItemKind::Sticks => "Material de madera",
            FloorItemKind::Stone | FloorItemKind::Coal => "Mineral y combustible",
            FloorItemKind::Plank | FloorItemKind::StoneBrick => "Material procesado",
            FloorItemKind::Berries | FloorItemKind::Potato | FloorItemKind::Carrot => "Alimento",
            FloorItemKind::Shovel
            | FloorItemKind::Pickaxe
            | FloorItemKind::Axe
            | FloorItemKind::Hoe
            | FloorItemKind::Chisel => "Herramienta",
            FloorItemKind::Sword => "Arma",
            FloorItemKind::PotatoSeed | FloorItemKind::CarrotSeed | FloorItemKind::TreeSapling => {
                "Semilla y brote"
            }
            FloorItemKind::WoodenCup
            | FloorItemKind::WoodenBucket
            | FloorItemKind::WoodenDoor
            | FloorItemKind::WoodenBarrel
            | FloorItemKind::FurnaceItem
            | FloorItemKind::StatueItem => "Mobiliario y estructura",
        }
    }

    /// Durabilidad máxima base del objeto al crearse o aparecer en el mundo.
    pub fn default_durability(self) -> u16 {
        match self {
            FloorItemKind::Sword => 150,
            FloorItemKind::Shovel
            | FloorItemKind::Pickaxe
            | FloorItemKind::Axe
            | FloorItemKind::Hoe
            | FloorItemKind::Chisel => 120,
            FloorItemKind::WoodenCup => 80,
            FloorItemKind::WoodenBucket => 140,
            FloorItemKind::WoodenBarrel => 200,
            FloorItemKind::WoodenDoor => 220,
            FloorItemKind::FurnaceItem => 400,
            FloorItemKind::StatueItem => 500,
            FloorItemKind::StoneBrick | FloorItemKind::Stone | FloorItemKind::Coal => 160,
            FloorItemKind::Berries | FloorItemKind::Potato | FloorItemKind::Carrot => 60,
            _ => 100,
        }
    }

    /// Explicación clara en el Manual sobre para qué se utiliza el objeto.
    pub fn usage_es(self) -> &'static str {
        match self {
            FloorItemKind::Wood
            | FloorItemKind::WoodPine
            | FloorItemKind::WoodWillow
            | FloorItemKind::WoodPalm => {
                "Sirve para levantar paredes de troncos (3), construir mesas de carpintero (6) o aserrar tablones en el taller."
            }
            FloorItemKind::Sticks => {
                "Ramas ligeras obtenidas al limpiar arbustos; útiles como leña seca y reserva rápida del almacén."
            }
            FloorItemKind::Stone => {
                "Materia prima extraída de rocas y menas. Se usa para construir Mesas de Cantero (5) y tallar ladrillos."
            }
            FloorItemKind::Coal => {
                "Combustible mineral denso extraído de vetas oscuras; sirve de reserva energética y futura fundición."
            }
            FloorItemKind::Berries | FloorItemKind::Potato | FloorItemKind::Carrot => {
                "Alimento almacenado de la colonia obtenido al recolectar arbustos o cosechar cultivos."
            }
            FloorItemKind::Shovel => {
                "Acelera el plantado de brotes forestales y las tareas de movimiento de tierra."
            }
            FloorItemKind::Pickaxe => {
                "Herramienta indispensable para minar piedra y vetas de carbón (+50% velocidad)."
            }
            FloorItemKind::Sword => {
                "Arma de defensa básica que también ayuda a despejar maleza y arbustos densos."
            }
            FloorItemKind::Axe => {
                "Herramienta principal del leñador para talar árboles maduros y cortar arbustos (+50% velocidad)."
            }
            FloorItemKind::Hoe => {
                "Herramienta agrícola para sembrar semillas y cosechar papas o zanahorias (+50% velocidad)."
            }
            FloorItemKind::Chisel => {
                "Herramienta del masón que acelera el tallado en la Mesa de Cantero (+45%) y mampostería."
            }
            FloorItemKind::Plank => {
                "Madera aserrada en carpintería. Sirve para colocar suelos (2), fabricar puertas (3), vasos, cubos y barriles."
            }
            FloorItemKind::WoodenCup => {
                "Utensilio doméstico que mejora el confort y la recuperación de energía al descansar o dormir."
            }
            FloorItemKind::WoodenBucket => {
                "Acelera el riego y crecimiento de los cultivos hasta +40% (máximo 4 cubos efectivos)."
            }
            FloorItemKind::WoodenDoor => {
                "Hoja de puerta lista para instalarse al instante al colocar un plano de Puerta."
            }
            FloorItemKind::WoodenBarrel => {
                "Contenedor artesanal que aporta mayor confort en la colonia y refuerza el descanso."
            }
            FloorItemKind::PotatoSeed => {
                "Se siembra en zonas de Cultivo marcadas como Papas para producir alimento y más semillas."
            }
            FloorItemKind::CarrotSeed => {
                "Se siembra en zonas de Cultivo marcadas como Zanahorias para cosechas rápidas."
            }
            FloorItemKind::StoneBrick => {
                "Bloques tallados en la Mesa de Cantero. Sirven para fabricar Hornos portátiles (4) y Estatuas (5)."
            }
            FloorItemKind::FurnaceItem => {
                "Horno portátil fabricado en cantería. Colócalo con la herramienta Horno para calentar el asentamiento."
            }
            FloorItemKind::StatueItem => {
                "Escultura portátil tallada en cantería. Colócala con la herramienta Estatua para dar aura moral (+12%)."
            }
            FloorItemKind::TreeSapling => {
                "Brote replantable que los colonos siembran en zonas de Plantar para regenerar árboles."
            }
        }
    }

    /// Origen o receta breve mostrada en el Manual del objeto.
    pub fn recipe_hint_es(self) -> &'static str {
        match self {
            FloorItemKind::Plank => "Mesa de Carpintero: 2 Madera → 4 Tablones",
            FloorItemKind::WoodenCup => "Mesa de Carpintero: 1 Tablón → 2 Vasos",
            FloorItemKind::WoodenBucket => "Mesa de Carpintero: 2 Tablones → 1 Cubo",
            FloorItemKind::WoodenDoor => "Mesa de Carpintero: 3 Tablones → 1 Puerta",
            FloorItemKind::WoodenBarrel => "Mesa de Carpintero: 3 Tablones → 1 Barril",
            FloorItemKind::StoneBrick => "Mesa de Cantero: 2 Piedra → 4 Ladrillos",
            FloorItemKind::FurnaceItem => "Mesa de Cantero: 4 Ladrillos → 1 Horno",
            FloorItemKind::StatueItem => "Mesa de Cantero: 5 Ladrillos → 1 Estatua",
            FloorItemKind::Coal => "Extracción: minar vetas oscuras de carbón",
            FloorItemKind::Stone => "Extracción: minar rocas o vetas grises",
            FloorItemKind::TreeSapling => "Origen: tala de árboles o corte de arbustos",
            FloorItemKind::PotatoSeed | FloorItemKind::CarrotSeed => {
                "Origen: cosecha de parcelas o corte de arbustos"
            }
            _ => "Recurso / equipo inicial de la colonia",
        }
    }
}

/// Instancia física de un objeto en el mundo.
#[derive(Clone)]
pub struct FloorItem {
    pub id: u32,
    pub kind: FloorItemKind,
    pub x: f32,
    pub y: f32,
    pub amount: i32,
    pub durability: u16,
    pub max_durability: u16,
    pub in_storage: bool,
    pub reserved_by: Option<u32>,
}
