// world/types/mod.rs — Módulo raíz de tipos de dominio del mundo de Silt & Raíz.
// Reúne constantes globales de balance, terreno/biomas y reexporta submódulos de estructuras, recetas, ítems y colonos.

pub mod colonist;
pub mod items;
pub mod recipes;
pub mod structures;

pub use colonist::*;
pub use items::*;
pub use recipes::*;
pub use structures::*;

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

/// Tipo físico base de cada loseta del mapa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileKind {
    Sea = 0,
    Earth = 1,
    Stone = 2,
    River = 3,
}

impl TileKind {
    /// Devuelve verdadero si la loseta contiene agua (mar o río de agua dulce).
    #[inline]
    pub fn is_water(self) -> bool {
        matches!(self, TileKind::Sea | TileKind::River)
    }

    /// Devuelve verdadero si la loseta es tierra firme transitable (no mar ni río).
    #[inline]
    pub fn is_land(self) -> bool {
        !self.is_water()
    }
}

/// Bioma espacial local de cada loseta para determinar árboles y paleta orgánica.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileBiome {
    OakForest = 0,       // Bosque de Roble -> Madera de Roble
    PineTaiga = 1,       // Taiga de Pinos -> Madera de Pino
    WillowSwamp = 2,     // Pantano de Sauces -> Madera de Sauce
    PalmCoast = 3,       // Costa de Palmas -> Madera de Palma
    RockyHighland = 4,   // Sierra Rocosa -> Menas y Pino
    DeepSea = 5,         // Mar
    FreshwaterRiver = 6, // Río o lago de agua dulce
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
            TileBiome::FreshwaterRiver => "Río de Agua Dulce",
        }
    }
}

/// Celda del mapa con su tipo, bioma, variante visual, elevación y humedad.
#[derive(Clone, Copy)]
pub struct TileCell {
    pub kind: TileKind,
    pub biome: TileBiome,
    pub variant: u8,
    pub elevation: f32,
    pub moisture: f32,
}

/// Arquetipo macro-geográfico del mundo generado por semilla o guía.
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
