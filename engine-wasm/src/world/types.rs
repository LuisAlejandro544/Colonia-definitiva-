// world/types.rs — Tipos de dominio, constantes de construcción, recetas de carpintería,
// estadísticas individuales de los colonos y estados de simulación del mundo.

use crate::pixel_art::{generate_colonist_frame, ColonistAnim, ColonistAppearance, Sprite, ToolKind};

pub const DEFAULT_GRID_SIZE: usize = 44;
pub const TILE_SIZE: i32 = 64;

/// Coste de construcción en materiales almacenados o cargados.
pub const WOOD_WALL_COST: i32 = 3;
pub const WOOD_BENCH_COST: i32 = 6;
pub const MASON_BENCH_STONE_COST: i32 = 5;
pub const PLANK_FLOOR_COST: i32 = 2;
pub const WOOD_DOOR_PLANK_COST: i32 = 3;
pub const FURNACE_BRICK_COST: i32 = 4;
pub const FURNACE_COAL_COST: i32 = 0;
pub const STATUE_BRICK_COST: i32 = 5;

pub const COLONIST_WANDER_RADIUS: f32 = 175.0;
pub const COLONIST_HOME_LEASH_RADIUS: f32 = 250.0;
pub const COLONIST_AUTONOMOUS_SEARCH_RADIUS: f32 = 480.0;
pub const MAX_COLONIST_PROFESSIONS: usize = 5;

/// Retorna dimensiones (ancho, alto) y etiqueta en español según el código de tamaño:
/// 0 = Pequeño (32x32), 1 = Mediano (44x44), 2 = Grande (64x64), 3 = Coloso (88x88)
pub fn map_dimensions_for_code(code: u8) -> (usize, usize, &'static str) {
    match code {
        0 => (32, 32, "Pequeño (32×32)"),
        1 => (44, 44, "Mediano (44×44)"),
        2 => (64, 64, "Grande (64×64)"),
        _ => (88, 88, "Coloso (88×88)"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileKind {
    Sea = 0,
    Earth = 1,
    Stone = 2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileBiome {
    OakForest = 0,     // Bosque de Roble -> Madera de Roble
    PineTaiga = 1,     // Taiga de Pinos -> Madera de Pino
    WillowSwamp = 2,   // Pantano de Sauces -> Madera de Sauce
    PalmCoast = 3,     // Costa de Palmas -> Madera de Palma
    RockyHighland = 4, // Sierra Rocosa -> Menas y Pino
    DeepSea = 5,       // Mar
}

impl TileBiome {
    pub fn label_es(self) -> &'static str {
        match self {
            TileBiome::OakForest => "Bosque de Roble",
            TileBiome::PineTaiga => "Taiga de Pinos",
            TileBiome::WillowSwamp => "Pantano de Sauces",
            TileBiome::PalmCoast => "Costa de Palmas",
            TileBiome::RockyHighland => "Sierra Rocosa",
            TileBiome::DeepSea => "Mar Abierto",
        }
    }
}

#[derive(Clone, Copy)]
pub struct TileCell {
    pub kind: TileKind,
    pub biome: TileBiome,
    pub variant: u8,
    pub elevation: f32,
    pub moisture: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BiomeArchetype {
    TemperateContinent = 0,
    MountainRidge = 1,
    Archipelago = 2,
    CoastalPeninsula = 3,
    LushWetland = 4,
    AridPlateau = 5,
}

impl BiomeArchetype {
    pub fn from_seed(seed: u64) -> Self {
        match (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) % 6 {
            0 => BiomeArchetype::TemperateContinent,
            1 => BiomeArchetype::MountainRidge,
            2 => BiomeArchetype::Archipelago,
            3 => BiomeArchetype::CoastalPeninsula,
            4 => BiomeArchetype::LushWetland,
            _ => BiomeArchetype::AridPlateau,
        }
    }

    /// Selecciona el arquetipo según una guía elegida por el jugador (`0 = Aleatorio por semilla`, `1..=6 = específico`).
    pub fn from_seed_and_guide(seed: u64, guide_code: u8) -> Self {
        match guide_code {
            1 => BiomeArchetype::TemperateContinent,
            2 => BiomeArchetype::MountainRidge,
            3 => BiomeArchetype::Archipelago,
            4 => BiomeArchetype::CoastalPeninsula,
            5 => BiomeArchetype::LushWetland,
            6 => BiomeArchetype::AridPlateau,
            _ => Self::from_seed(seed),
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            BiomeArchetype::TemperateContinent => "Continente Templado",
            BiomeArchetype::MountainRidge => "Cordillera Mineral",
            BiomeArchetype::Archipelago => "Archipiélago Costero",
            BiomeArchetype::CoastalPeninsula => "Península Salvaje",
            BiomeArchetype::LushWetland => "Cuenca Húmeda",
            BiomeArchetype::AridPlateau => "Meseta Árida",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProfessionKind {
    Lumberjack = 0, // Leñador
    Miner = 1,      // Minero
    Farmer = 2,     // Granjero
    Doctor = 3,     // Médico
    Hauler = 4,     // Transportador
    Builder = 5,    // Constructor
    Cook = 6,       // Cocinero (incluye oficios de carpintería)
    Mason = 7,      // Masón (cantería, ladrillos, hornos y estatuas)
}

impl ProfessionKind {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(ProfessionKind::Lumberjack),
            1 => Some(ProfessionKind::Miner),
            2 => Some(ProfessionKind::Farmer),
            3 => Some(ProfessionKind::Doctor),
            4 => Some(ProfessionKind::Hauler),
            5 => Some(ProfessionKind::Builder),
            6 => Some(ProfessionKind::Cook),
            7 => Some(ProfessionKind::Mason),
            _ => None,
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            ProfessionKind::Lumberjack => "Leñador",
            ProfessionKind::Miner => "Minero",
            ProfessionKind::Farmer => "Granjero",
            ProfessionKind::Doctor => "Médico",
            ProfessionKind::Hauler => "Transportador",
            ProfessionKind::Builder => "Constructor",
            ProfessionKind::Cook => "Cocinero",
            ProfessionKind::Mason => "Masón",
        }
    }

    pub fn all() -> [ProfessionKind; 8] {
        [
            ProfessionKind::Lumberjack,
            ProfessionKind::Miner,
            ProfessionKind::Farmer,
            ProfessionKind::Doctor,
            ProfessionKind::Hauler,
            ProfessionKind::Builder,
            ProfessionKind::Cook,
            ProfessionKind::Mason,
        ]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ProfessionEntry {
    pub kind: ProfessionKind,
    pub level: u8,
    pub xp: u32,
}

impl ProfessionEntry {
    pub fn xp_to_next(level: u8) -> u32 {
        60 + (level.saturating_sub(1) as u32) * 40
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Tree = 0,     // 64x64 (especie 0..4)
    Shrub = 1,    // 48x48 (especie 0..3)
    Resource = 2, // 48x48 (tipo 0..3)
    Refuge = 3,   // 64x64
    OreVein = 4,  // 48x48 (menas de roca 0..3)
}

#[derive(Clone)]
pub struct WorldProp {
    pub id: u32,
    pub kind: PropKind,
    pub subtype: u8,
    pub x: f32,
    pub y: f32,
    pub amount: i32,
    pub sway_phase: f32,
    pub designated: bool,
}

/// Estado de pared o puerta en una celda del mapa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WallState {
    None = 0,
    WoodBlueprint = 1,
    WoodWall = 2,
    DoorBlueprint = 3,
    WoodDoor = 4,
}

#[derive(Clone, Copy, Debug)]
pub struct WallCell {
    pub state: WallState,
    pub progress: f32,
    pub durability: u16,
    pub max_durability: u16,
    pub reserved_by: Option<u32>,
}

impl Default for WallCell {
    fn default() -> Self {
        Self {
            state: WallState::None,
            progress: 0.0,
            durability: 0,
            max_durability: 0,
            reserved_by: None,
        }
    }
}

impl WallCell {
    /// Devuelve verdadero si la celda participa visualmente en la red de muros/puertas.
    pub fn connects_wall(self, include_blueprints: bool) -> bool {
        if include_blueprints {
            self.state != WallState::None
        } else {
            matches!(self.state, WallState::WoodWall | WallState::WoodDoor)
        }
    }
}

/// Estado del suelo de tablones de madera construido sobre la tierra o piedra.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorState {
    None = 0,
    WoodPlankBlueprint = 1,
    WoodPlank = 2,
}

#[derive(Clone, Copy, Debug)]
pub struct FloorCell {
    pub state: FloorState,
    pub progress: f32,
    pub durability: u16,
    pub max_durability: u16,
    pub reserved_by: Option<u32>,
}

impl Default for FloorCell {
    fn default() -> Self {
        Self {
            state: FloorState::None,
            progress: 0.0,
            durability: 0,
            max_durability: 0,
            reserved_by: None,
        }
    }
}

/// Tipo de taller artesanal colocable en el mapa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BenchKind {
    Carpenter = 0, // Mesa del Carpintero (madera -> tablones, vasos, cubos, puertas, barriles)
    Mason = 1,     // Mesa de Cantero (piedra + carbón -> ladrillos, hornos, estatuas)
}

/// Recetas disponibles en las mesas artesanales (Carpintero 0..=4 y Cantero 5..=7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CraftRecipe {
    Planks = 0,      // 2 Madera -> 4 Tablones
    Cup = 1,         // 1 Tablón -> 2 Vasos
    Bucket = 2,      // 2 Tablones -> 1 Cubo
    Door = 3,        // 3 Tablones -> 1 Puerta portátil
    Barrel = 4,      // 3 Tablones -> 1 Barril artesanal
    StoneBricks = 5, // 2 Piedra -> 4 Ladrillos de piedra
    Furnace = 6,     // 4 Ladrillos -> 1 Horno portátil (sin carbón)
    Statue = 7,      // 5 Ladrillos -> 1 Estatua portátil
}

impl CraftRecipe {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => CraftRecipe::Cup,
            2 => CraftRecipe::Bucket,
            3 => CraftRecipe::Door,
            4 => CraftRecipe::Barrel,
            5 => CraftRecipe::StoneBricks,
            6 => CraftRecipe::Furnace,
            7 => CraftRecipe::Statue,
            _ => CraftRecipe::Planks,
        }
    }

    pub fn bench_kind(self) -> BenchKind {
        match self {
            CraftRecipe::StoneBricks | CraftRecipe::Furnace | CraftRecipe::Statue => BenchKind::Mason,
            _ => BenchKind::Carpenter,
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            CraftRecipe::Planks => "Tablones de madera",
            CraftRecipe::Cup => "Vasos de madera",
            CraftRecipe::Bucket => "Cubo de riego",
            CraftRecipe::Door => "Puerta de madera",
            CraftRecipe::Barrel => "Barril artesanal",
            CraftRecipe::StoneBricks => "Ladrillos de piedra",
            CraftRecipe::Furnace => "Horno de piedra",
            CraftRecipe::Statue => "Estatua tallada",
        }
    }

    pub fn uses_raw_wood(self) -> bool {
        self == CraftRecipe::Planks
    }

    pub fn ingredient_cost(self) -> i32 {
        match self {
            CraftRecipe::Planks => 2,      // Madera
            CraftRecipe::Cup => 1,         // Tablón
            CraftRecipe::Bucket => 2,      // Tablones
            CraftRecipe::Door => 3,        // Tablones
            CraftRecipe::Barrel => 3,      // Tablones
            CraftRecipe::StoneBricks => 2, // Piedra
            CraftRecipe::Furnace => 4,     // Ladrillos de piedra
            CraftRecipe::Statue => 5,      // Ladrillos de piedra
        }
    }

    pub fn coal_cost(self) -> i32 {
        0
    }

    pub fn output_item(self) -> FloorItemKind {
        match self {
            CraftRecipe::Planks => FloorItemKind::Plank,
            CraftRecipe::Cup => FloorItemKind::WoodenCup,
            CraftRecipe::Bucket => FloorItemKind::WoodenBucket,
            CraftRecipe::Door => FloorItemKind::WoodenDoor,
            CraftRecipe::Barrel => FloorItemKind::WoodenBarrel,
            CraftRecipe::StoneBricks => FloorItemKind::StoneBrick,
            CraftRecipe::Furnace => FloorItemKind::FurnaceItem,
            CraftRecipe::Statue => FloorItemKind::StatueItem,
        }
    }

    pub fn output_qty(self) -> i32 {
        match self {
            CraftRecipe::Planks | CraftRecipe::StoneBricks => 4,
            CraftRecipe::Cup => 2,
            CraftRecipe::Bucket
            | CraftRecipe::Door
            | CraftRecipe::Barrel
            | CraftRecipe::Furnace
            | CraftRecipe::Statue => 1,
        }
    }

    pub fn work_time(self) -> f32 {
        match self {
            CraftRecipe::Planks => 1.05,
            CraftRecipe::Cup => 0.95,
            CraftRecipe::Bucket => 1.15,
            CraftRecipe::Door => 1.35,
            CraftRecipe::Barrel => 1.30,
            CraftRecipe::StoneBricks => 1.15,
            CraftRecipe::Furnace => 1.45,
            CraftRecipe::Statue => 1.60,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BenchState {
    Blueprint = 0,
    Built = 1,
}

/// Mesa de trabajo colocable (Carpintero o Cantero) para fabricar bienes y estructuras.
#[derive(Clone, Debug)]
pub struct CarpenterBench {
    pub id: u32,
    pub kind: BenchKind,
    pub gx: usize,
    pub gy: usize,
    pub x: f32,
    pub y: f32,
    pub state: BenchState,
    pub build_progress: f32,
    pub craft_progress: f32,
    pub active_recipe: CraftRecipe,
    pub auto_craft: bool,
    pub queued_orders: i32,
    pub durability: u16,
    pub max_durability: u16,
    pub reserved_by: Option<u32>,
}

/// Estructuras utilitarias y monumentos de mampostería emplazados sobre una loseta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StructureState {
    None = 0,
    FurnaceBlueprint = 1,
    Furnace = 2,
    StatueBlueprint = 3,
    Statue = 4,
}

#[derive(Clone, Copy, Debug)]
pub struct StructureCell {
    pub state: StructureState,
    pub progress: f32,
    pub durability: u16,
    pub max_durability: u16,
    pub reserved_by: Option<u32>,
}

impl Default for StructureCell {
    fn default() -> Self {
        Self {
            state: StructureState::None,
            progress: 0.0,
            durability: 0,
            max_durability: 0,
            reserved_by: None,
        }
    }
}

/// Estado temporal de previsualización de arrastre estilo RimWorld en el canvas.
#[derive(Clone, Copy, Debug, Default)]
pub struct DragPreviewState {
    pub active: bool,
    pub tool_code: u8,
    pub start_gx: usize,
    pub start_gy: usize,
    pub end_gx: usize,
    pub end_gy: usize,
}

/// Celda de árbol joven plantado por los colonos que crece en 3 etapas (Pequeño -> Mediano -> Grande).
#[derive(Clone, Copy, Debug)]
pub struct SaplingCell {
    pub active: bool,
    pub species: u8,
    pub planted: bool,
    pub stage: u8, // 0 = Pequeño, 1 = Mediano, 2 = Grande (se convierte en WorldProp::Tree)
    pub growth: f32,
    pub reserved_by: Option<u32>,
}

impl Default for SaplingCell {
    fn default() -> Self {
        Self {
            active: false,
            species: 0,
            planted: false,
            stage: 0,
            growth: 0.0,
            reserved_by: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CropKind {
    Potato = 0, // Papas
    Carrot = 1, // Zanahorias
}

impl CropKind {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => CropKind::Carrot,
            _ => CropKind::Potato,
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            CropKind::Potato => "Papas",
            CropKind::Carrot => "Zanahorias",
        }
    }

    pub fn to_floor_item(self) -> FloorItemKind {
        match self {
            CropKind::Potato => FloorItemKind::Potato,
            CropKind::Carrot => FloorItemKind::Carrot,
        }
    }

    pub fn to_seed_item(self) -> FloorItemKind {
        match self {
            CropKind::Potato => FloorItemKind::PotatoSeed,
            CropKind::Carrot => FloorItemKind::CarrotSeed,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CropStage {
    Untilled = 0,
    Planted = 1,
    Growing = 2,
    Mature = 3,
}

impl CropStage {
    pub fn label_es(self) -> &'static str {
        match self {
            CropStage::Untilled => "Sin sembrar",
            CropStage::Planted => "Recién sembrado",
            CropStage::Growing => "Creciendo",
            CropStage::Mature => "Listo para cosechar",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FarmCell {
    pub active: bool,
    pub crop: CropKind,
    pub stage: CropStage,
    pub growth: f32,
    pub reserved_by: Option<u32>,
}

impl Default for FarmCell {
    fn default() -> Self {
        Self {
            active: false,
            crop: CropKind::Potato,
            stage: CropStage::Untilled,
            growth: 0.0,
            reserved_by: None,
        }
    }
}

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

/// Atributos individuales del colono (escala 3..=10) que modifican su desempeño físico y social real.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColonistStats {
    pub strength: u8,  // Fuerza: velocidad física (tala/mina/obra) y capacidad de carga (3..5)
    pub speed: u8,     // Velocidad: rapidez al caminar y transportar
    pub dexterity: u8, // Destreza: precisión en carpintería, siembra y cosecha
    pub endurance: u8, // Resistencia: menor consumo de energía y mejor sueño
    pub charisma: u8,  // Carisma: aura de moral positiva (+velocidad laboral a colonos cercanos)
}

impl ColonistStats {
    /// Capacidad máxima de unidades cargables en un solo viaje de extracción.
    pub fn carry_capacity(self) -> i32 {
        if self.strength >= 8 {
            5
        } else if self.strength >= 5 {
            4
        } else {
            3
        }
    }

    /// Multiplicador real de velocidad de desplazamiento al caminar o acarrear.
    pub fn move_multiplier(self) -> f32 {
        0.86 + (self.speed.saturating_sub(3) as f32) * 0.045
    }

    /// Multiplicador real para trabajos físicos (tala, minado, corte, construcción).
    pub fn physical_work_multiplier(self) -> f32 {
        0.85 + (self.strength.saturating_sub(3) as f32) * 0.05
    }

    /// Multiplicador real para labores de precisión (carpintería y agricultura).
    pub fn craft_work_multiplier(self) -> f32 {
        0.86 + (self.dexterity.saturating_sub(3) as f32) * 0.05
    }

    /// Multiplicador de consumo energético durante el trabajo y caminata (menor es mejor).
    pub fn energy_drain_multiplier(self) -> f32 {
        (1.12 - (self.endurance.saturating_sub(3) as f32) * 0.045).clamp(0.76, 1.12)
    }

    /// Multiplicador de recuperación al dormir o reposar.
    pub fn sleep_recovery_multiplier(self) -> f32 {
        0.88 + (self.endurance.saturating_sub(3) as f32) * 0.04
    }

    /// Bonificación de aura social otorgada a compañeros cercanos (< 140px).
    pub fn charisma_aura_bonus(self) -> f32 {
        if self.charisma >= 6 {
            (self.charisma - 5) as f32 * 0.032
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColonistIntent {
    Idle = 0,
    Wander = 1,
    GatherWood = 2,
    GatherStone = 3,
    GatherFood = 4,
    EquipTool = 5,
    PickupItem = 6,
    HaulToStorage = 7,
    Rest = 8,
    Sleep = 9,
    BuildWall = 10,
    TendFarm = 11,
    CutShrub = 12,
    BuildFloor = 13,
    BuildBench = 14,
    CraftCarpenter = 15,
    RelayOrder = 16,
    BuildStructure = 17,
    PlantTree = 18,
}

/// Valida que la herramienta equipada sea compatible con la labor:
/// - No se puede picar piedra/mena con un Hacha (ni con Espada, Pala o Azada).
/// - No se puede talar un árbol con un Pico (ni con Espada, Pala, Azada o Cincel).
/// - Cortar arbustos requiere Hacha, Espada, Azada o manos libres.
/// - Labrar/cosechar cultivos o plantar brotes requiere Azada, Pala o manos libres.
pub fn tool_compatible_with_intent(tool: ToolKind, intent: ColonistIntent) -> bool {
    match intent {
        ColonistIntent::GatherWood => matches!(tool, ToolKind::Axe | ToolKind::None),
        ColonistIntent::GatherStone => {
            matches!(tool, ToolKind::Pickaxe | ToolKind::Chisel | ToolKind::None)
        }
        ColonistIntent::CutShrub => matches!(
            tool,
            ToolKind::Axe | ToolKind::Sword | ToolKind::Hoe | ToolKind::None
        ),
        ColonistIntent::TendFarm | ColonistIntent::PlantTree => {
            matches!(tool, ToolKind::Hoe | ToolKind::Shovel | ToolKind::None)
        }
        _ => true,
    }
}

#[derive(Clone)]
pub struct Colonist {
    pub id: u32,
    pub name: String,
    pub role: String,
    pub professions: Vec<ProfessionEntry>,
    pub stats: ColonistStats,
    pub morale_bonus: f32,
    pub appearance: ColonistAppearance,
    pub x: f32,
    pub y: f32,
    pub home_x: f32,
    pub home_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: u8,
    pub anim: ColonistAnim,
    pub anim_time: f32,
    pub intent: ColonistIntent,
    pub target_prop_id: Option<u32>,
    pub target_item_id: Option<u32>,
    pub target_wall_tile: Option<usize>,
    pub target_floor_tile: Option<usize>,
    pub target_bench_id: Option<u32>,
    pub target_farm_tile: Option<usize>,
    pub target_structure_tile: Option<usize>,
    pub target_sapling_tile: Option<usize>,
    pub target_colonist_id: Option<u32>,
    pub order_confirmed: bool,
    pub order_wait_timer: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub work_progress: f32,
    pub stuck_timer: f32,
    pub last_dist_to_target: f32,
    pub idle_timer: f32,
    pub cached_wp_x: f32,
    pub cached_wp_y: f32,
    pub wp_refresh_timer: f32,
    pub equipped_tool: ToolKind,
    pub carrying_item: Option<FloorItemKind>,
    pub carry_amount: i32,
    pub energy: f32,
    /// Cache perezosa de 96 frames (6 animaciones x 4 direcciones x 4 frames); se sintetiza bajo demanda
    pub(super) frames: Vec<Option<Sprite>>,
}

impl Colonist {
    pub fn has_profession(&self, kind: ProfessionKind) -> bool {
        self.professions.iter().any(|p| p.kind == kind)
    }

    pub fn profession_level(&self, kind: ProfessionKind) -> u8 {
        self.professions
            .iter()
            .find(|p| p.kind == kind)
            .map_or(0, |p| p.level)
    }

    /// Suma puntos de experiencia a una profesión asignada y sube de nivel si alcanza el umbral.
    pub fn add_profession_xp(&mut self, kind: ProfessionKind, points: u32) -> bool {
        let Some(entry) = self.professions.iter_mut().find(|p| p.kind == kind) else {
            return false;
        };
        entry.xp = entry.xp.saturating_add(points);
        let mut leveled_up = false;
        while entry.level < 20 {
            let needed = ProfessionEntry::xp_to_next(entry.level);
            if entry.xp >= needed {
                entry.xp -= needed;
                entry.level += 1;
                leveled_up = true;
            } else {
                break;
            }
        }
        leveled_up
    }

    /// Activa o desactiva una profesión en el colono respetando el límite de 5 profesiones máximo.
    pub fn toggle_profession(&mut self, kind: ProfessionKind) -> bool {
        if let Some(pos) = self.professions.iter().position(|p| p.kind == kind) {
            if self.professions.len() <= 1 {
                return false;
            }
            self.professions.remove(pos);
            if let Some(first) = self.professions.first() {
                self.role = first.kind.label_es().to_string();
            }
            return true;
        }
        if self.professions.len() >= MAX_COLONIST_PROFESSIONS {
            return false;
        }
        self.professions.push(ProfessionEntry {
            kind,
            level: 1,
            xp: 0,
        });
        if let Some(first) = self.professions.first() {
            self.role = first.kind.label_es().to_string();
        }
        true
    }

    /// Limpia la caché perezosa cuando cambia la herramienta equipada o el objeto cargado.
    pub fn rebuild_sprite_cache(&mut self) {
        if self.frames.len() != 96 {
            self.frames = vec![None; 96];
        } else {
            self.frames.fill(None);
        }
    }

    /// Obtiene el sprite actual sintetizándolo bajo demanda para evitar tirones al fundar colonias grandes.
    pub fn get_or_build_sprite(&mut self) -> &Sprite {
        if self.frames.len() != 96 {
            self.frames = vec![None; 96];
        }
        let a = (self.anim as usize).min(5);
        let f = (self.anim_time as usize) % 4;
        let dir = if self.anim == ColonistAnim::Sleep {
            0
        } else {
            (self.facing as usize) % 4
        };
        let idx = (a * 16) + (dir * 4) + f;
        if self.frames[idx].is_none() {
            let carry_code = self.carrying_item.map_or(0u8, |k| k as u8);
            self.frames[idx] = Some(generate_colonist_frame(
                &self.appearance,
                self.anim,
                f,
                dir as u8,
                carry_code,
                self.equipped_tool,
            ));
        }
        self.frames[idx].as_ref().unwrap()
    }
}

#[derive(Clone, Copy)]
pub struct Particle {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: [u8; 4],
    pub size: i32,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            life: 0.0,
            max_life: 1.0,
            color: [255, 255, 255, 255],
            size: 2,
        }
    }
}
