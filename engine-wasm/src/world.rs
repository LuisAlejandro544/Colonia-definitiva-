// world.rs — Generación procedural de mundo por semilla y tamaño (Pequeño..Coloso),
// zonas de almacenamiento estilo RimWorld, objetos en el piso, herramientas 48x48,
// IA autónoma de acarreo/equipamiento y renderizador 2.5D en Vista Centinela.

use std::collections::VecDeque;

use crate::noise::{fbm_2d, hash2d, Rng};
use crate::pixel_art::{
    generate_colonist_frame, rgba, ColonistAnim, ColonistAppearance, PixelAtlas, Rgba, Sprite,
    ToolKind,
};

pub const DEFAULT_GRID_SIZE: usize = 44;
pub const TILE_SIZE: i32 = 64;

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

pub const MAX_COLONIST_PROFESSIONS: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProfessionKind {
    Lumberjack = 0, // Leñador
    Miner = 1,      // Minero
    Farmer = 2,     // Granjero
    Doctor = 3,     // Médico
    Hauler = 4,     // Transportador
    Builder = 5,    // Constructor
    Cook = 6,       // Cocinero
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
        }
    }

    pub fn all() -> [ProfessionKind; 7] {
        [
            ProfessionKind::Lumberjack,
            ProfessionKind::Miner,
            ProfessionKind::Farmer,
            ProfessionKind::Doctor,
            ProfessionKind::Hauler,
            ProfessionKind::Builder,
            ProfessionKind::Cook,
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

pub const WOOD_WALL_COST: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WallState {
    None = 0,
    WoodBlueprint = 1,
    WoodWall = 2,
}

#[derive(Clone, Copy, Debug)]
pub struct WallCell {
    pub state: WallState,
    pub progress: f32,
    pub reserved_by: Option<u32>,
}

impl Default for WallCell {
    fn default() -> Self {
        Self {
            state: WallState::None,
            progress: 0.0,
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

pub const COLONIST_WANDER_RADIUS: f32 = 175.0;
pub const COLONIST_HOME_LEASH_RADIUS: f32 = 250.0;
pub const COLONIST_AUTONOMOUS_SEARCH_RADIUS: f32 = 480.0;

/// Tipos de objetos físicos tirados en el suelo o depositados en zonas de almacenamiento.
/// Sus códigos 0..=13 coinciden directamente con `carry_kind` en `pixel_art::generate_colonist_frame`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorItemKind {
    Wood = 0,       // Madera de Roble
    Stone = 1,
    Berries = 2,
    Shovel = 3,     // Pala
    Pickaxe = 4,    // Pico
    Sword = 5,      // Espada
    Axe = 6,        // Hacha
    Hoe = 7,        // Azada
    Potato = 8,     // Papas
    Carrot = 9,     // Zanahorias
    Sticks = 10,    // Palos (al cortar arbustos)
    WoodPine = 11,  // Madera de Pino
    WoodWillow = 12,// Madera de Sauce
    WoodPalm = 13,  // Madera de Palma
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
            _ => FloorItemKind::WoodPalm,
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
        }
    }

    pub fn to_tool(self) -> Option<ToolKind> {
        match self {
            FloorItemKind::Shovel => Some(ToolKind::Shovel),
            FloorItemKind::Pickaxe => Some(ToolKind::Pickaxe),
            FloorItemKind::Sword => Some(ToolKind::Sword),
            FloorItemKind::Axe => Some(ToolKind::Axe),
            FloorItemKind::Hoe => Some(ToolKind::Hoe),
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
    pub in_storage: bool,
    pub reserved_by: Option<u32>,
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
}

/// Valida que la herramienta equipada sea compatible con la labor:
/// - No se puede picar piedra/mena con un Hacha (ni con Espada, Pala o Azada).
/// - No se puede talar un árbol con un Pico (ni con Espada, Pala o Azada).
/// - Cortar arbustos requiere Hacha, Espada, Azada o manos libres.
/// - Labrar/cosechar cultivos requiere Azada, Pala o manos libres.
pub fn tool_compatible_with_intent(tool: ToolKind, intent: ColonistIntent) -> bool {
    match intent {
        ColonistIntent::GatherWood => matches!(tool, ToolKind::Axe | ToolKind::None),
        ColonistIntent::GatherStone => matches!(tool, ToolKind::Pickaxe | ToolKind::None),
        ColonistIntent::CutShrub => matches!(
            tool,
            ToolKind::Axe | ToolKind::Sword | ToolKind::Hoe | ToolKind::None
        ),
        ColonistIntent::TendFarm => matches!(tool, ToolKind::Hoe | ToolKind::Shovel | ToolKind::None),
        _ => true,
    }
}

#[derive(Clone)]
pub struct Colonist {
    pub id: u32,
    pub name: String,
    pub role: String,
    pub professions: Vec<ProfessionEntry>,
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
    pub target_farm_tile: Option<usize>,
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
    frames: Vec<Option<Sprite>>,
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

    /// Limpia la caché perezosa cuando cambia la herramienta equipada o el objeto cargado
    pub fn rebuild_sprite_cache(&mut self) {
        if self.frames.len() != 96 {
            self.frames = vec![None; 96];
        } else {
            self.frames.fill(None);
        }
    }

    /// Obtiene el sprite actual sintetizándolo bajo demanda para evitar tirones al fundar colonias grandes
    pub fn get_or_build_sprite(&mut self) -> &Sprite {
        if self.frames.len() != 96 {
            self.frames = vec![None; 96];
        }
        let a = (self.anim as usize).min(5);
        let f = (self.anim_time as usize) % 4;
        let dir = if self.anim == ColonistAnim::Sleep { 0 } else { (self.facing as usize) % 4 };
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
    pub color: Rgba,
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

pub struct World {
    pub seed: u64,
    pub colony_name: String,
    pub biome: BiomeArchetype,
    pub map_size_code: u8,
    pub grid_w: usize,
    pub grid_h: usize,

    pub tiles: Vec<TileCell>,
    pub storage_zones: Vec<bool>,
    pub walls: Vec<WallCell>,
    pub farm_plots: Vec<FarmCell>,
    pub props: Vec<WorldProp>,
    pub floor_items: Vec<FloorItem>,
    pub next_item_id: u32,
    pub colonists: Vec<Colonist>,
    pub atlas: PixelAtlas,
    pub particles: Vec<Particle>,
    pub particle_cursor: usize,

    pub refuge_x: f32,
    pub refuge_y: f32,

    // Totales almacenados en zonas + contadores de apoyo y designaciones
    pub wood: i32,
    pub wood_oak: i32,
    pub wood_pine: i32,
    pub wood_willow: i32,
    pub wood_palm: i32,
    pub sticks: i32,
    pub stone: i32,
    pub food: i32,
    pub potatoes: i32,
    pub carrots: i32,
    pub loose_items_count: i32,
    pub stored_items_count: i32,
    pub storage_cells_count: i32,
    pub designated_trees_count: i32,
    pub designated_ores_count: i32,
    pub designated_shrubs_count: i32,
    pub wall_blueprints_count: i32,
    pub built_walls_count: i32,
    pub farm_cells_count: i32,
    pub farm_tasks_count: i32,

    pub cycle: i32,
    pub time_of_day: f32, // 0.0 .. 1.0
    pub sim_time: f32,
    pub tick_count: u64,

    pub sea_level: f32,
    pub forest_density: f32,
    pub stone_density: f32,

    pub cam_x: f32,
    pub cam_y: f32,
    pub zoom: f32,
    pub selected_colonist_id: Option<u32>,
    pub selected_prop_id: Option<u32>,
    pub selected_item_id: Option<u32>,
    pub selected_farm_tile: Option<usize>,

    pub framebuffer: Vec<u8>,
    pub fb_w: usize,
    pub fb_h: usize,

    // Búferes reutilizables para evitar asignaciones de memoria por frame en móvil y PC
    bfs_parent: Vec<i32>,
    bfs_queue: VecDeque<i32>,
    waypoints_scratch: Vec<(f32, f32)>,
    draw_list_scratch: Vec<(f32, u8, usize)>,
}

impl World {
    pub fn new(seed: u64, fb_w: usize, fb_h: usize) -> Self {
        Self::new_with_config(seed, 1, "Nueva Colonia".to_string(), fb_w, fb_h)
    }

    pub fn new_with_config(
        seed: u64,
        map_size_code: u8,
        colony_name: String,
        fb_w: usize,
        fb_h: usize,
    ) -> Self {
        let (gw, gh, _) = map_dimensions_for_code(map_size_code);
        let biome = BiomeArchetype::from_seed(seed);
        let mut w = Self {
            seed,
            colony_name: if colony_name.trim().is_empty() {
                "Nueva Colonia".to_string()
            } else {
                colony_name.trim().to_string()
            },
            biome,
            map_size_code,
            grid_w: gw,
            grid_h: gh,
            tiles: Vec::with_capacity(gw * gh),
            storage_zones: vec![false; gw * gh],
            walls: vec![WallCell::default(); gw * gh],
            farm_plots: vec![FarmCell::default(); gw * gh],
            props: Vec::new(),
            floor_items: Vec::new(),
            next_item_id: 1,
            colonists: Vec::new(),
            atlas: PixelAtlas::generate(seed),
            particles: vec![Particle::default(); 180],
            particle_cursor: 0,
            refuge_x: (gw as f32 * 0.5) * TILE_SIZE as f32,
            refuge_y: (gh as f32 * 0.5) * TILE_SIZE as f32,
            wood: 0,
            wood_oak: 0,
            wood_pine: 0,
            wood_willow: 0,
            wood_palm: 0,
            sticks: 0,
            stone: 0,
            food: 0,
            potatoes: 0,
            carrots: 0,
            loose_items_count: 0,
            stored_items_count: 0,
            storage_cells_count: 0,
            designated_trees_count: 0,
            designated_ores_count: 0,
            designated_shrubs_count: 0,
            wall_blueprints_count: 0,
            built_walls_count: 0,
            farm_cells_count: 0,
            farm_tasks_count: 0,
            cycle: 1,
            time_of_day: 0.22,
            sim_time: 0.0,
            tick_count: 0,
            sea_level: 0.28,
            forest_density: 0.58,
            stone_density: 0.50,
            cam_x: (gw as f32 * 0.5) * TILE_SIZE as f32,
            cam_y: (gh as f32 * 0.5) * TILE_SIZE as f32,
            zoom: 1.0,
            selected_colonist_id: None,
            selected_prop_id: None,
            selected_item_id: None,
            selected_farm_tile: None,
            framebuffer: vec![0; fb_w.max(1) * fb_h.max(1) * 4],
            fb_w: fb_w.max(1),
            fb_h: fb_h.max(1),
            bfs_parent: vec![-1; gw * gh],
            bfs_queue: VecDeque::with_capacity(512),
            waypoints_scratch: Vec::with_capacity(16),
            draw_list_scratch: Vec::with_capacity(256),
        };
        w.regenerate_with_config(seed, map_size_code, w.colony_name.clone());
        w
    }

    pub fn resize_framebuffer(&mut self, w: usize, h: usize) {
        let nw = w.max(64);
        let nh = h.max(64);
        if nw != self.fb_w || nh != self.fb_h {
            self.fb_w = nw;
            self.fb_h = nh;
            self.framebuffer.resize(nw * nh * 4, 0);
        }
    }

    pub fn regenerate(&mut self, seed: u64) {
        let code = self.map_size_code;
        let name = self.colony_name.clone();
        self.regenerate_with_config(seed, code, name);
    }

    pub fn regenerate_with_config(&mut self, seed: u64, map_size_code: u8, colony_name: String) {
        let (gw, gh, _) = map_dimensions_for_code(map_size_code);
        self.seed = seed;
        self.biome = BiomeArchetype::from_seed(seed);
        self.map_size_code = map_size_code;
        self.grid_w = gw;
        self.grid_h = gh;
        if !colony_name.trim().is_empty() {
            self.colony_name = colony_name.trim().to_string();
        }

        self.atlas = PixelAtlas::generate(seed);
        self.tiles.clear();
        self.tiles.reserve(gw * gh);
        self.storage_zones = vec![false; gw * gh];
        self.walls = vec![WallCell::default(); gw * gh];
        self.farm_plots = vec![FarmCell::default(); gw * gh];
        self.bfs_parent.resize(gw * gh, -1);
        self.props.clear();
        self.floor_items.clear();
        self.next_item_id = 1;
        self.colonists.clear();
        self.cycle = 1;
        self.time_of_day = 0.22;
        self.sim_time = 0.0;
        self.tick_count = 0;

        let mut rng = Rng::new(seed ^ 0xCAFE_BABE);

        // Parámetros por arquetipo de bioma (estilo RimWorld: cada semilla produce tierras, costas y montañas muy distintas)
        let (base_sea, base_forest, base_stone, freq_scale, moisture_bias) = match self.biome {
            BiomeArchetype::TemperateContinent => (0.14 + rng.next_f32() * 0.08, 0.72, 0.42, 0.085, 0.06),
            BiomeArchetype::MountainRidge => (0.16 + rng.next_f32() * 0.08, 0.42, 0.85, 0.10, -0.05),
            BiomeArchetype::Archipelago => (0.40 + rng.next_f32() * 0.07, 0.56, 0.44, 0.125, 0.08),
            BiomeArchetype::CoastalPeninsula => (0.31 + rng.next_f32() * 0.08, 0.62, 0.52, 0.095, 0.04),
            BiomeArchetype::LushWetland => (0.25 + rng.next_f32() * 0.08, 0.82, 0.34, 0.105, 0.22),
            BiomeArchetype::AridPlateau => (0.13 + rng.next_f32() * 0.07, 0.24, 0.72, 0.09, -0.22),
        };
        self.sea_level = base_sea;
        self.forest_density = base_forest;
        self.stone_density = base_stone;

        let cx = gw as f32 * 0.5;
        let cy = gh as f32 * 0.5;
        let coast_angle = rng.next_f32() * std::f32::consts::TAU;
        let ridge_angle = rng.next_f32() * std::f32::consts::TAU;
        let off_x = rng.next_f32() * 90.0;
        let off_y = rng.next_f32() * 90.0;

        // 1. Generar terreno procedural variado estilo RimWorld con deformación de dominio (domain warping)
        let mut land_sum_x = 0.0f32;
        let mut land_sum_y = 0.0f32;
        let mut land_count = 0usize;

        for gy in 0..gh {
            for gx in 0..gw {
                let wx = gx as f32 * freq_scale + off_x;
                let wy = gy as f32 * freq_scale + off_y;
                let warp_x = (fbm_2d(wx * 0.7, wy * 0.7, seed + 101, 3) - 0.5) * 2.4;
                let warp_y = (fbm_2d(wx * 0.7 + 19.3, wy * 0.7 + 7.1, seed + 202, 3) - 0.5) * 2.4;

                let base_n = fbm_2d(wx + warp_x, wy + warp_y, seed, 4);
                let detail_n = fbm_2d(gx as f32 * 0.21 + off_x, gy as f32 * 0.21 + off_y, seed + 555, 2);
                let raw_moist = fbm_2d(gx as f32 * 0.11 + warp_x * 0.4, gy as f32 * 0.11 + warp_y * 0.4, seed + 888, 3);
                let moisture = (raw_moist + moisture_bias).clamp(0.0, 1.0);

                let nx = (gx as f32 - cx) / cx.max(1.0);
                let ny = (gy as f32 - cy) / cy.max(1.0);
                let dist = (nx * nx + ny * ny).sqrt();

                let raw_elev = base_n * 0.76 + detail_n * 0.24;
                let elevation = match self.biome {
                    BiomeArchetype::TemperateContinent => {
                        // Casi todo tierra firme con bordes costeros suaves o pequeños lagos interiores
                        let edge_dip = ((dist - 0.88).max(0.0) * 1.4).min(0.32);
                        (raw_elev * 0.85 + 0.28 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::MountainRidge => {
                        // Cordillera diagonal o cruzada con abundante roca y pasos de tierra
                        let proj = nx * ridge_angle.cos() + ny * ridge_angle.sin();
                        let ridge = (1.0 - (proj.abs() * 1.35)).clamp(0.0, 1.0);
                        let edge_dip = ((dist - 0.90).max(0.0) * 1.1).min(0.28);
                        (raw_elev * 0.65 + 0.24 + ridge * 0.28 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::Archipelago => {
                        // Islas múltiples dispersas con canales y bajíos
                        let multi = (fbm_2d(gx as f32 * 0.08 + off_x, gy as f32 * 0.08 + off_y, seed + 333, 3) * 0.9).clamp(0.0, 1.0);
                        let border_fade = (1.0 - (dist * 0.52).powi(2)).clamp(0.15, 1.0);
                        ((raw_elev * 0.55 + multi * 0.45) * border_fade + 0.08).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::CoastalPeninsula => {
                        // Costa oceánica orientada aleatoriamente y tierra continental hacia el lado opuesto
                        let dir_val = nx * coast_angle.cos() + ny * coast_angle.sin();
                        let slope = (0.5 + dir_val * 0.48).clamp(0.0, 1.0);
                        (raw_elev * 0.62 + slope * 0.44 - 0.06).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::LushWetland => {
                        // Tierra fértil extensa salpicada de lagunas y marismas
                        let basin = fbm_2d(gx as f32 * 0.14 + off_x, gy as f32 * 0.14 + off_y, seed + 444, 3);
                        let edge_dip = ((dist - 0.92).max(0.0) * 1.1).min(0.25);
                        (raw_elev * 0.6 + basin * 0.35 + 0.15 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::AridPlateau => {
                        // Meseta seca con cañones de piedra y muy poca agua
                        let terrace = (raw_elev * 5.0).round() / 5.0;
                        ((raw_elev * 0.55 + terrace * 0.45) * 0.8 + 0.24).clamp(0.0, 1.0)
                    }
                };

                let stone_threshold = match self.biome {
                    BiomeArchetype::MountainRidge => 0.56,
                    BiomeArchetype::AridPlateau => 0.62,
                    BiomeArchetype::CoastalPeninsula => 0.64,
                    _ => 0.68 - (self.stone_density - 0.5) * 0.12,
                };

                let kind = if elevation < self.sea_level {
                    TileKind::Sea
                } else if elevation > stone_threshold {
                    TileKind::Stone
                } else {
                    TileKind::Earth
                };

                if kind == TileKind::Earth && gx > 3 && gy > 3 && gx + 4 < gw && gy + 4 < gh {
                    land_sum_x += gx as f32;
                    land_sum_y += gy as f32;
                    land_count += 1;
                }

                self.tiles.push(TileCell {
                    kind,
                    biome: TileBiome::OakForest,
                    variant: 0,
                    elevation,
                    moisture,
                });
            }
        }

        // 2. Elegir claro habitable orgánico para el Refugio en terreno fértil (evita quedar encerrado en roca o agua)
        let (rx_base, ry_base) = if land_count > 0 {
            let avg_x = (land_sum_x / land_count as f32).round() as i32;
            let avg_y = (land_sum_y / land_count as f32).round() as i32;
            let jitter_x = rng.range_i32(-((gw as i32 / 6).max(2)), (gw as i32 / 6).max(2) + 1);
            let jitter_y = rng.range_i32(-((gh as i32 / 6).max(2)), (gh as i32 / 6).max(2) + 1);
            (
                (avg_x + jitter_x).clamp(4, gw as i32 - 5) as usize,
                (avg_y + jitter_y).clamp(4, gh as i32 - 5) as usize,
            )
        } else {
            (gw / 2, gh / 2)
        };

        let mut rx_tile = rx_base;
        let mut ry_tile = ry_base;
        let count_earth_neighbors = |cx_t: usize, cy_t: usize| -> i32 {
            let mut earth_n = 0i32;
            for oy in -3i32..=3 {
                for ox in -3i32..=3 {
                    let nx = cx_t as i32 + ox;
                    let ny = cy_t as i32 + oy;
                    if nx >= 1 && ny >= 1 && (nx as usize) + 1 < gw && (ny as usize) + 1 < gh {
                        if self.tiles[ny as usize * gw + nx as usize].kind == TileKind::Earth {
                            earth_n += 1;
                        }
                    }
                }
            }
            earth_n
        };

        if self.tiles[ry_tile * gw + rx_tile].kind != TileKind::Earth
            || count_earth_neighbors(rx_tile, ry_tile) < 28
        {
            let mut best_score = i32::MIN;
            for gy in 5..(gh - 5) {
                for gx in 5..(gw - 5) {
                    if self.tiles[gy * gw + gx].kind == TileKind::Earth {
                        let earth_cov = count_earth_neighbors(gx, gy);
                        let dist2 = (gx as i32 - rx_base as i32).pow(2)
                            + (gy as i32 - ry_base as i32).pow(2);
                        let score = earth_cov * 16 - dist2;
                        if score > best_score {
                            best_score = score;
                            rx_tile = gx;
                            ry_tile = gy;
                        }
                    }
                }
            }
        }

        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let tx = (rx_tile as i32 + dx).clamp(1, gw as i32 - 2) as usize;
                let ty = (ry_tile as i32 + dy).clamp(1, gh as i32 - 2) as usize;
                let dist2 = (dx * dx + dy * dy) as f32;
                let jitter = (fbm_2d(tx as f32 * 0.65, ty as f32 * 0.65, seed + 713, 2) - 0.5) * 4.0;
                if dist2 <= 4.5 || dist2 <= 12.5 + jitter {
                    let idx = ty * gw + tx;
                    if self.tiles[idx].kind != TileKind::Sea || dist2 <= 5.0 {
                        self.tiles[idx].kind = TileKind::Earth;
                        self.tiles[idx].elevation = (self.sea_level + 0.16).clamp(0.45, 0.56);
                        self.tiles[idx].moisture = (0.50 + moisture_bias * 0.5).clamp(0.25, 0.78);
                    }
                }
            }
        }
        self.refuge_x = (rx_tile as f32 + 0.5) * TILE_SIZE as f32;
        self.refuge_y = (ry_tile as f32 + 0.5) * TILE_SIZE as f32;

        // 2b. Biomas regionales por loseta + subtexturas coherentes (Roble, Pino, Sauce, Palma y Sierra)
        for gy in 0..gh {
            for gx in 0..gw {
                let near_sea = self.is_near_sea(gx, gy);
                let near_land = self.is_near_land(gx, gy);
                let idx = gy * gw + gx;
                let cell = self.tiles[idx];

                let temp_n = fbm_2d(
                    gx as f32 * 0.068 + off_x * 0.35 + 11.3,
                    gy as f32 * 0.068 + off_y * 0.35,
                    seed + 1201,
                    3,
                );
                let humid_n = fbm_2d(
                    gx as f32 * 0.068 + off_x * 0.35,
                    gy as f32 * 0.068 + off_y * 0.35 + 27.9,
                    seed + 1409,
                    3,
                );

                let cell_biome = match cell.kind {
                    TileKind::Sea => TileBiome::DeepSea,
                    TileKind::Stone => TileBiome::RockyHighland,
                    TileKind::Earth => {
                        if near_sea || (cell.elevation < self.sea_level + 0.11 && temp_n > 0.44) {
                            TileBiome::PalmCoast
                        } else if humid_n > 0.56 || cell.moisture > 0.62 {
                            TileBiome::WillowSwamp
                        } else if temp_n < 0.46 || cell.elevation > 0.53 {
                            TileBiome::PineTaiga
                        } else {
                            TileBiome::OakForest
                        }
                    }
                };
                self.tiles[idx].biome = cell_biome;

                self.tiles[idx].variant = match cell.kind {
                    TileKind::Sea => {
                        if near_land { 1 } else { 0 }
                    }
                    TileKind::Earth => match cell_biome {
                        TileBiome::PalmCoast => {
                            if near_sea { 2 } else { 3 }
                        }
                        TileBiome::WillowSwamp => {
                            if cell.moisture > 0.60 { 2 } else { 1 }
                        }
                        TileBiome::PineTaiga => {
                            if cell.moisture < 0.44 { 3 } else { 1 }
                        }
                        _ => {
                            if cell.moisture > 0.48 { 0 } else { 1 }
                        }
                    },
                    TileKind::Stone => (hash2d(gx as i32, gy as i32, seed + 19) % 4) as u8,
                };
            }
        }

        // NOTA: Sin zona de almacenamiento creada desde el principio; el jugador la define libremente.

        // 3. Refugio central, árboles, arbustos y Menas de Roca
        let mut next_prop_id: u32 = 1;
        self.props.push(WorldProp {
            id: next_prop_id,
            kind: PropKind::Refuge,
            subtype: 0,
            x: self.refuge_x,
            y: self.refuge_y,
            amount: 999,
            sway_phase: 0.0,
            designated: false,
        });
        next_prop_id += 1;

        for gy in 2..(gh - 2) {
            for gx in 2..(gw - 2) {
                let d_refuge = (((gx as f32 - rx_tile as f32).powi(2))
                    + ((gy as f32 - ry_tile as f32).powi(2)))
                .sqrt();
                if d_refuge < 2.6 {
                    continue;
                }
                let cell = self.tiles[gy * gw + gx];
                if cell.kind == TileKind::Sea {
                    continue;
                }

                let near_sea = self.is_near_sea(gx, gy);
                let px = (gx as f32 + 0.25 + rng.next_f32() * 0.5) * TILE_SIZE as f32;
                let py = (gy as f32 + 0.35 + rng.next_f32() * 0.45) * TILE_SIZE as f32;
                let r = rng.next_f32();

                if cell.kind == TileKind::Stone {
                    if r < 0.30 {
                        // Mena de roca minable (granítica, férrica o cuarzo)
                        let ore_variant = (rng.next_u64() % 3) as u8;
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::OreVein,
                            subtype: ore_variant,
                            x: px,
                            y: py,
                            amount: 5,
                            sway_phase: 0.0,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < 0.36 {
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::Shrub,
                            subtype: 1,
                            x: px,
                            y: py,
                            amount: 4,
                            sway_phase: rng.next_f32() * 6.28,
                            designated: false,
                        });
                        next_prop_id += 1;
                    }
                } else {
                    let tree_chance = 0.24 * self.forest_density;
                    let ore_on_earth_chance = if self.biome == BiomeArchetype::AridPlateau { 0.06 } else { 0.03 };
                    let biome_species = match cell.biome {
                        TileBiome::OakForest => 0,
                        TileBiome::PineTaiga | TileBiome::RockyHighland => 1,
                        TileBiome::WillowSwamp => 2,
                        TileBiome::PalmCoast | TileBiome::DeepSea => 3,
                    };
                    if r < tree_chance {
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::Tree,
                            subtype: biome_species,
                            x: px,
                            y: py,
                            amount: 4,
                            sway_phase: rng.next_f32() * 6.28,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < tree_chance + ore_on_earth_chance {
                        // Afloramiento / mena de roca en tierra firme para que siempre haya menas accesibles
                        let ore_variant = (rng.next_u64() % 3) as u8;
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::OreVein,
                            subtype: ore_variant,
                            x: px,
                            y: py,
                            amount: 5,
                            sway_phase: 0.0,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < tree_chance + ore_on_earth_chance + 0.13 {
                        let shrub_species = if near_sea || cell.biome == TileBiome::PalmCoast {
                            2
                        } else if cell.biome == TileBiome::WillowSwamp || rng.next_f32() < 0.40 {
                            1
                        } else {
                            0
                        };
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::Shrub,
                            subtype: shrub_species,
                            x: px,
                            y: py,
                            amount: if shrub_species == 0 { 10 } else { 4 },
                            sway_phase: rng.next_f32() * 6.28,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < tree_chance + ore_on_earth_chance + 0.17 {
                        let item_kind = match rng.next_u64() % 3 {
                            0 => FloorItemKind::wood_from_tree_species(biome_species),
                            1 => FloorItemKind::Stone,
                            _ => FloorItemKind::Berries,
                        };
                        self.spawn_floor_item(item_kind, px, py, 3, false);
                    }
                }
            }
        }

        // Garantizar al menos algunas menas de roca cercanas si la semilla fue muy plana
        let ore_count = self.props.iter().filter(|p| p.kind == PropKind::OreVein).count();
        if ore_count < 6 {
            for k in 0..8 {
                let ang = (k as f32 / 8.0) * std::f32::consts::TAU + rng.next_f32() * 0.4;
                let dist = 190.0 + rng.next_f32() * 170.0;
                let ox = self.refuge_x + ang.cos() * dist;
                let oy = self.refuge_y + ang.sin() * dist;
                if self.tile_at_world(ox, oy) != TileKind::Sea {
                    self.props.push(WorldProp {
                        id: next_prop_id,
                        kind: PropKind::OreVein,
                        subtype: (k % 3) as u8,
                        x: ox,
                        y: oy,
                        amount: 5,
                        sway_phase: 0.0,
                        designated: false,
                    });
                    next_prop_id += 1;
                }
            }
        }

        // 4. Esparcir aleatoriamente herramientas en el piso (Palas, Picos, Espadas, Hachas y Azadas)
        let tool_pool = [
            FloorItemKind::Axe,
            FloorItemKind::Pickaxe,
            FloorItemKind::Shovel,
            FloorItemKind::Hoe,
            FloorItemKind::Sword,
        ];
        for (idx, &tk) in tool_pool.iter().enumerate() {
            let ang = (idx as f32 / tool_pool.len() as f32) * std::f32::consts::TAU + rng.next_f32() * 0.5;
            let dist = 90.0 + rng.next_f32() * 65.0;
            let tx = self.refuge_x + ang.cos() * dist;
            let ty = self.refuge_y + ang.sin() * dist;
            if self.tile_at_world(tx, ty) != TileKind::Sea {
                self.spawn_floor_item(tk, tx, ty, 1, false);
            }
        }
        let extra_tools = match map_size_code {
            0 => 3,
            1 => 4,
            2 => 6,
            _ => 8,
        };
        let mut placed = 0;
        let mut attempts = 0;
        while placed < extra_tools && attempts < 140 {
            attempts += 1;
            let dx = rng.range_i32(-7, 8);
            let dy = rng.range_i32(-7, 8);
            if dx.abs() + dy.abs() < 3 {
                continue;
            }
            let gx = (rx_tile as i32 + dx).clamp(2, gw as i32 - 3) as usize;
            let gy = (ry_tile as i32 + dy).clamp(2, gh as i32 - 3) as usize;
            if self.tiles[gy * gw + gx].kind != TileKind::Sea {
                let tk = tool_pool[(rng.next_u64() as usize) % tool_pool.len()];
                let px = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let py = (gy as f32 + 0.5) * TILE_SIZE as f32;
                self.spawn_floor_item(tk, px, py, 1, false);
                placed += 1;
            }
        }

        // Objetos iniciales sueltos cerca del refugio
        for i in 0..4 {
            let ang = (i as f32 / 4.0) * std::f32::consts::TAU + 0.7;
            let ix = self.refuge_x + ang.cos() * 125.0;
            let iy = self.refuge_y + ang.sin() * 95.0;
            if self.tile_at_world(ix, iy) != TileKind::Sea {
                let k = match i % 3 {
                    0 => FloorItemKind::Wood,
                    1 => FloorItemKind::Stone,
                    _ => FloorItemKind::Berries,
                };
                self.spawn_floor_item(k, ix, iy, 4, false);
            }
        }

        // 5. Generar Colonos Humanos Autónomos con hasta 5 profesiones de las 7 disponibles
        let colonist_count = match map_size_code {
            0 => 5,
            1 => 6,
            2 => 8,
            _ => 10,
        };
        let names = [
            "Limo", "Musgo", "Brote", "Guija", "Marea", "Espora", "Brezo", "Risco", "Sauce", "Alba",
        ];
        let all_profs = ProfessionKind::all();
        for i in 0..colonist_count {
            let ang = (i as f32 / colonist_count as f32) * std::f32::consts::TAU + 0.35;
            let sx = self.refuge_x + ang.cos() * 72.0;
            let sy = self.refuge_y + ang.sin() * 54.0;
            let cseed = seed.wrapping_add((i as u64 + 1) * 7919);
            let mut crng = Rng::new(cseed ^ 0x517_C010);

            // Asignar entre 2 y 4 profesiones (máximo 5), asegurando cobertura variada en la colonia
            let primary = all_profs[i % all_profs.len()];
            let desired_count = 2 + (crng.next_u64() as usize % 3); // 2, 3 o 4 <= 5
            let mut profs = vec![ProfessionEntry {
                kind: primary,
                level: 1,
                xp: 0,
            }];
            while profs.len() < desired_count.min(MAX_COLONIST_PROFESSIONS) {
                let cand = all_profs[(crng.next_u64() as usize) % all_profs.len()];
                if !profs.iter().any(|p| p.kind == cand) {
                    profs.push(ProfessionEntry {
                        kind: cand,
                        level: 1,
                        xp: 0,
                    });
                }
            }

            let col = Colonist {
                id: (i + 1) as u32,
                name: names[i % names.len()].to_string(),
                role: primary.label_es().to_string(),
                professions: profs,
                appearance: ColonistAppearance::from_seed(cseed),
                x: sx,
                y: sy,
                home_x: sx,
                home_y: sy,
                vx: 0.0,
                vy: 0.0,
                facing: (i % 4) as u8,
                anim: ColonistAnim::Idle,
                anim_time: i as f32 * 0.7,
                intent: ColonistIntent::Idle,
                target_prop_id: None,
                target_item_id: None,
                target_wall_tile: None,
                target_farm_tile: None,
                target_x: sx,
                target_y: sy,
                work_progress: 0.0,
                stuck_timer: 0.0,
                last_dist_to_target: 0.0,
                idle_timer: 0.0,
                cached_wp_x: sx,
                cached_wp_y: sy,
                wp_refresh_timer: 0.0,
                equipped_tool: ToolKind::None,
                carrying_item: None,
                carry_amount: 0,
                energy: 1.0,
                frames: vec![None; 96],
            };
            self.colonists.push(col);
        }

        self.cam_x = self.refuge_x;
        self.cam_y = self.refuge_y;
        // Sin colono seleccionado por defecto hasta que el jugador haga clic en uno
        self.selected_colonist_id = None;
        self.selected_prop_id = None;
        self.selected_item_id = None;
        self.selected_farm_tile = None;
        self.recount_storage_totals();
    }

    pub fn spawn_floor_item(
        &mut self,
        kind: FloorItemKind,
        x: f32,
        y: f32,
        amount: i32,
        in_storage: bool,
    ) -> u32 {
        let id = self.next_item_id;
        self.next_item_id = self.next_item_id.wrapping_add(1);
        self.floor_items.push(FloorItem {
            id,
            kind,
            x,
            y,
            amount,
            in_storage,
            reserved_by: None,
        });
        id
    }

    /// Marca o borra una celda como zona de almacenamiento (solo sobre Tierra o Piedra sin muro ni cultivo)
    pub fn set_storage_zone_tile(&mut self, gx: usize, gy: usize, active: bool) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if active && (self.tiles[idx].kind == TileKind::Sea || self.walls[idx].state != WallState::None || self.farm_plots[idx].active) {
            return false;
        }
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
        if active && gx == rx_tile && gy == ry_tile {
            return false;
        }
        if self.storage_zones[idx] == active {
            return false;
        }
        self.storage_zones[idx] = active;
        self.recount_storage_totals();
        true
    }

    /// Coloca un plano de pared de madera en la loseta indicada
    pub fn set_wall_blueprint_tile(&mut self, gx: usize, gy: usize) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind == TileKind::Sea
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
            || self.farm_plots[idx].active
        {
            return false;
        }
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
        if gx == rx_tile && gy == ry_tile {
            return false;
        }
        self.walls[idx] = WallCell {
            state: WallState::WoodBlueprint,
            progress: 0.0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Marca una celda como zona de cultivo de Papas o Zanahorias (solo sobre Tierra firme libre)
    pub fn set_farm_zone_tile(&mut self, gx: usize, gy: usize, crop: CropKind) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind != TileKind::Earth
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
        {
            return false;
        }
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
        if gx == rx_tile && gy == ry_tile {
            return false;
        }
        if self.farm_plots[idx].active {
            if self.farm_plots[idx].crop == crop {
                return false;
            }
            self.farm_plots[idx].crop = crop;
            if self.farm_plots[idx].stage != CropStage::Untilled {
                self.farm_plots[idx].stage = CropStage::Untilled;
                self.farm_plots[idx].growth = 0.0;
            }
            self.farm_plots[idx].reserved_by = None;
            self.recount_storage_totals();
            return true;
        }
        self.farm_plots[idx] = FarmCell {
            active: true,
            crop,
            stage: CropStage::Untilled,
            growth: 0.0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Cambia el cultivo (Papas/Zanahorias) en una celda o en toda la zona contigua de cultivo
    pub fn set_farm_zone_crop(&mut self, tile_idx: usize, crop: CropKind, apply_connected: bool) -> bool {
        if tile_idx >= self.farm_plots.len() || !self.farm_plots[tile_idx].active {
            return false;
        }
        if !apply_connected {
            self.farm_plots[tile_idx].crop = crop;
            if self.farm_plots[tile_idx].stage != CropStage::Untilled {
                self.farm_plots[tile_idx].stage = CropStage::Untilled;
                self.farm_plots[tile_idx].growth = 0.0;
            }
            self.farm_plots[tile_idx].reserved_by = None;
            self.recount_storage_totals();
            return true;
        }

        let gw = self.grid_w;
        let gh = self.grid_h;
        let mut visited = vec![false; gw * gh];
        let mut q = VecDeque::new();
        visited[tile_idx] = true;
        q.push_back(tile_idx);
        let mut changed = false;

        while let Some(cur) = q.pop_front() {
            if self.farm_plots[cur].crop != crop {
                self.farm_plots[cur].crop = crop;
                if self.farm_plots[cur].stage != CropStage::Untilled {
                    self.farm_plots[cur].stage = CropStage::Untilled;
                    self.farm_plots[cur].growth = 0.0;
                }
                self.farm_plots[cur].reserved_by = None;
                changed = true;
            }
            let cx = cur % gw;
            let cy = cur / gw;
            for (dx, dy) in [(1isize, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < gw && (ny as usize) < gh {
                    let nidx = ny as usize * gw + nx as usize;
                    if !visited[nidx] && self.farm_plots[nidx].active {
                        visited[nidx] = true;
                        q.push_back(nidx);
                    }
                }
            }
        }
        if changed {
            self.recount_storage_totals();
        }
        changed
    }

    pub fn count_connected_farm_cells(&self, start_idx: usize) -> usize {
        if start_idx >= self.farm_plots.len() || !self.farm_plots[start_idx].active {
            return 0;
        }
        let gw = self.grid_w;
        let gh = self.grid_h;
        let mut visited = vec![false; gw * gh];
        let mut q = VecDeque::new();
        visited[start_idx] = true;
        q.push_back(start_idx);
        let mut count = 0;
        while let Some(cur) = q.pop_front() {
            count += 1;
            let cx = cur % gw;
            let cy = cur / gw;
            for (dx, dy) in [(1isize, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < gw && (ny as usize) < gh {
                    let nidx = ny as usize * gw + nx as usize;
                    if !visited[nidx] && self.farm_plots[nidx].active {
                        visited[nidx] = true;
                        q.push_back(nidx);
                    }
                }
            }
        }
        count
    }

    /// Borra zona de almacenamiento, plano/pared de madera o parcela de cultivo en una loseta
    pub fn erase_tile_layers(&mut self, gx: usize, gy: usize) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        let mut changed = false;
        if self.storage_zones[idx] {
            self.storage_zones[idx] = false;
            changed = true;
        }
        if self.farm_plots[idx].active {
            self.farm_plots[idx] = FarmCell::default();
            if self.selected_farm_tile == Some(idx) {
                self.selected_farm_tile = None;
            }
            changed = true;
        }
        if self.walls[idx].state != WallState::None {
            let was_built = self.walls[idx].state == WallState::WoodWall;
            self.walls[idx] = WallCell::default();
            if was_built {
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                self.spawn_floor_item(FloorItemKind::Wood, wx, wy, 2, false);
            }
            changed = true;
        }
        if changed {
            self.recount_storage_totals();
        }
        changed
    }

    /// Consume madera almacenada en zonas de almacenamiento (Roble, Pino, Sauce o Palma) para construir paredes
    pub fn consume_stored_wood(&mut self, mut needed: i32) -> bool {
        if self.wood < needed {
            return false;
        }
        for item in &mut self.floor_items {
            if !item.in_storage || !item.kind.is_wood() || item.amount <= 0 {
                continue;
            }
            let take = item.amount.min(needed);
            item.amount -= take;
            needed -= take;
            if needed <= 0 {
                break;
            }
        }
        self.floor_items.retain(|it| it.amount > 0);
        self.recount_storage_totals();
        needed <= 0
    }

    /// Devuelve el nombre del bioma regional bajo la cámara actual
    pub fn camera_biome_label(&self) -> &'static str {
        let gx = ((self.cam_x / TILE_SIZE as f32).floor() as isize).clamp(0, self.grid_w as isize - 1) as usize;
        let gy = ((self.cam_y / TILE_SIZE as f32).floor() as isize).clamp(0, self.grid_h as isize - 1) as usize;
        let cell = self.tiles[gy * self.grid_w + gx];
        if cell.biome == TileBiome::DeepSea {
            self.biome.label_es()
        } else {
            cell.biome.label_es()
        }
    }

    /// Calcula la máscara de conexión cardinal (N=1, E=2, S=4, O=8) para unir paredes o planos adyacentes
    pub fn wall_connection_mask(&self, gx: usize, gy: usize, include_blueprints: bool) -> u8 {
        let is_conn = |x: usize, y: usize| -> bool {
            let st = self.walls[y * self.grid_w + x].state;
            if include_blueprints {
                st != WallState::None
            } else {
                st == WallState::WoodWall
            }
        };
        let mut mask = 0u8;
        if gy > 0 && is_conn(gx, gy - 1) {
            mask |= 1;
        }
        if gx + 1 < self.grid_w && is_conn(gx + 1, gy) {
            mask |= 2;
        }
        if gy + 1 < self.grid_h && is_conn(gx, gy + 1) {
            mask |= 4;
        }
        if gx > 0 && is_conn(gx - 1, gy) {
            mask |= 8;
        }
        mask
    }

    pub fn is_wall_blocked_world(&self, wx: f32, wy: f32) -> bool {
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx < 0 || gy < 0 || (gx as usize) >= self.grid_w || (gy as usize) >= self.grid_h {
            return true;
        }
        self.walls[gy as usize * self.grid_w + gx as usize].state == WallState::WoodWall
    }

    /// Ajusta cualquier coordenada a la loseta de tierra firme más cercana sin muros
    pub fn clamp_to_nearest_land(&self, wx: f32, wy: f32) -> (f32, f32) {
        let max_w_px = (self.grid_w as f32 - 1.5) * TILE_SIZE as f32;
        let max_h_px = (self.grid_h as f32 - 1.5) * TILE_SIZE as f32;
        let cx = wx.clamp(64.0, max_w_px);
        let cy = wy.clamp(64.0, max_h_px);
        let gx = (cx / TILE_SIZE as f32).floor() as i32;
        let gy = (cy / TILE_SIZE as f32).floor() as i32;
        if gx >= 0 && gy >= 0 && (gx as usize) < self.grid_w && (gy as usize) < self.grid_h {
            if !self.is_tile_blocked(gx as usize, gy as usize) {
                return (cx, cy);
            }
        }
        for r in 1..=6 {
            for dy in -r..=r {
                for dx in -r..=r {
                    let nx = gx + dx;
                    let ny = gy + dy;
                    if nx >= 1 && ny >= 1 && (nx as usize) + 1 < self.grid_w && (ny as usize) + 1 < self.grid_h {
                        if !self.is_tile_blocked(nx as usize, ny as usize) {
                            return (
                                (nx as f32 + 0.5) * TILE_SIZE as f32,
                                (ny as f32 + 0.5) * TILE_SIZE as f32,
                            );
                        }
                    }
                }
            }
        }
        (self.refuge_x, self.refuge_y)
    }

    /// Coloca automáticamente una zona de almacenamiento aleatoria 3x2 en terreno firme disponible
    pub fn place_random_storage_zone(&mut self) -> bool {
        let mut rng = Rng::new(self.seed ^ self.tick_count ^ 0x9E37);
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as i32;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as i32;
        let radius = (self.grid_w as i32 / 4).max(6);

        for _ in 0..80 {
            let cx = (rx_tile + rng.range_i32(-radius, radius + 1)).clamp(2, self.grid_w as i32 - 4);
            let cy = (ry_tile + rng.range_i32(-radius, radius + 1)).clamp(2, self.grid_h as i32 - 4);
            let mut valid = true;
            for dy in 0..2 {
                for dx in 0..3 {
                    let gx = (cx + dx) as usize;
                    let gy = (cy + dy) as usize;
                    let idx = gy * self.grid_w + gx;
                    if self.tiles[idx].kind == TileKind::Sea
                        || self.walls[idx].state != WallState::None
                        || self.farm_plots[idx].active
                        || (gx as i32 == rx_tile && gy as i32 == ry_tile)
                    {
                        valid = false;
                        break;
                    }
                }
                if !valid {
                    break;
                }
            }
            if valid {
                for dy in 0..2 {
                    for dx in 0..3 {
                        self.set_storage_zone_tile((cx + dx) as usize, (cy + dy) as usize, true);
                    }
                }
                return true;
            }
        }
        false
    }

    /// Busca una posición libre dentro de alguna zona de almacenamiento en O(N) sin ordenar todo el tablero
    pub fn find_storage_drop_spot(&self, near_x: f32, near_y: f32) -> Option<(f32, f32)> {
        if self.storage_cells_count <= 0 {
            return None;
        }
        let mut best_d2 = f32::MAX;
        let mut best_pos: Option<(f32, f32)> = None;

        for gy in 0..self.grid_h {
            for gx in 0..self.grid_w {
                if !self.storage_zones[gy * self.grid_w + gx] {
                    continue;
                }
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let mut count_here = 0usize;
                for it in &self.floor_items {
                    if (it.x - wx).abs() < 26.0 && (it.y - wy).abs() < 26.0 {
                        count_here += 1;
                        if count_here >= 3 {
                            break;
                        }
                    }
                }
                if count_here >= 3 {
                    continue;
                }
                let (off_x, off_y) = match count_here {
                    0 => (-12.0, -6.0),
                    1 => (12.0, -6.0),
                    _ => (0.0, 10.0),
                };
                let tx = wx + off_x;
                let ty = wy + off_y;
                let d2 = (tx - near_x).powi(2) + (ty - near_y).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_pos = Some((tx, ty));
                }
            }
        }
        best_pos
    }

    /// Marca o elimina designaciones: tala (mode=1), minado (mode=2), corte de arbustos (mode=3) o desmarca (mode=0)
    pub fn designate_at_world(&mut self, wx: f32, wy: f32, mode: u8) -> bool {
        let mut changed = false;
        let radius_sq = 38.0 * 38.0;
        for prop in &mut self.props {
            let dx = prop.x - wx;
            let dy = (prop.y - 12.0) - wy;
            if dx * dx + dy * dy > radius_sq {
                continue;
            }
            match mode {
                1 => {
                    if prop.kind == PropKind::Tree && !prop.designated {
                        prop.designated = true;
                        changed = true;
                    }
                }
                2 => {
                    if (prop.kind == PropKind::OreVein
                        || (prop.kind == PropKind::Resource && prop.subtype == 1))
                        && !prop.designated
                    {
                        prop.designated = true;
                        changed = true;
                    }
                }
                3 => {
                    if prop.kind == PropKind::Shrub && !prop.designated {
                        prop.designated = true;
                        changed = true;
                    }
                }
                _ => {
                    if prop.designated {
                        prop.designated = false;
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.recount_storage_totals();
        }
        changed
    }

    pub fn toggle_colonist_profession(&mut self, colonist_id: u32, prof_code: u8) -> bool {
        let Some(kind) = ProfessionKind::from_u8(prof_code) else {
            return false;
        };
        if let Some(col) = self.colonists.iter_mut().find(|c| c.id == colonist_id) {
            col.toggle_profession(kind)
        } else {
            false
        }
    }

    pub fn recount_storage_totals(&mut self) {
        let mut wood_oak = 0;
        let mut wood_pine = 0;
        let mut wood_willow = 0;
        let mut wood_palm = 0;
        let mut sticks = 0;
        let mut stone = 0;
        let mut food = 0;
        let mut potatoes = 0;
        let mut carrots = 0;
        let mut loose = 0;
        let mut stored = 0;

        for item in &mut self.floor_items {
            let gx = (item.x / TILE_SIZE as f32).floor() as isize;
            let gy = (item.y / TILE_SIZE as f32).floor() as isize;
            let inside = gx >= 0
                && gy >= 0
                && (gx as usize) < self.grid_w
                && (gy as usize) < self.grid_h
                && self.storage_zones[(gy as usize) * self.grid_w + (gx as usize)];
            item.in_storage = inside;
            if inside {
                stored += 1;
                match item.kind {
                    FloorItemKind::Wood => wood_oak += item.amount,
                    FloorItemKind::WoodPine => wood_pine += item.amount,
                    FloorItemKind::WoodWillow => wood_willow += item.amount,
                    FloorItemKind::WoodPalm => wood_palm += item.amount,
                    FloorItemKind::Sticks => sticks += item.amount,
                    FloorItemKind::Stone => stone += item.amount,
                    FloorItemKind::Berries => food += item.amount,
                    FloorItemKind::Potato => {
                        potatoes += item.amount;
                        food += item.amount;
                    }
                    FloorItemKind::Carrot => {
                        carrots += item.amount;
                        food += item.amount;
                    }
                    _ => {}
                }
            } else {
                loose += 1;
            }
        }

        self.wood_oak = wood_oak;
        self.wood_pine = wood_pine;
        self.wood_willow = wood_willow;
        self.wood_palm = wood_palm;
        self.wood = wood_oak + wood_pine + wood_willow + wood_palm;
        self.sticks = sticks;
        self.stone = stone;
        self.food = food;
        self.potatoes = potatoes;
        self.carrots = carrots;
        self.loose_items_count = loose;
        self.stored_items_count = stored;
        self.storage_cells_count = self.storage_zones.iter().filter(|&&v| v).count() as i32;
        self.wall_blueprints_count = self
            .walls
            .iter()
            .filter(|w| w.state == WallState::WoodBlueprint)
            .count() as i32;
        self.built_walls_count = self
            .walls
            .iter()
            .filter(|w| w.state == WallState::WoodWall)
            .count() as i32;
        self.farm_cells_count = self.farm_plots.iter().filter(|f| f.active).count() as i32;
        self.farm_tasks_count = self
            .farm_plots
            .iter()
            .filter(|f| f.active && (f.stage == CropStage::Untilled || f.stage == CropStage::Mature))
            .count() as i32;
        self.designated_trees_count = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Tree && p.designated && p.amount > 0)
            .count() as i32;
        self.designated_ores_count = self
            .props
            .iter()
            .filter(|p| {
                (p.kind == PropKind::OreVein
                    || (p.kind == PropKind::Resource && p.subtype == 1))
                    && p.designated
                    && p.amount > 0
            })
            .count() as i32;
        self.designated_shrubs_count = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Shrub && p.designated && p.amount > 0)
            .count() as i32;
    }

    fn is_near_sea(&self, gx: usize, gy: usize) -> bool {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = gx as i32 + dx;
                let ny = gy as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.grid_w && (ny as usize) < self.grid_h {
                    if self.tiles[ny as usize * self.grid_w + nx as usize].kind == TileKind::Sea {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn is_near_land(&self, gx: usize, gy: usize) -> bool {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = gx as i32 + dx;
                let ny = gy as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.grid_w && (ny as usize) < self.grid_h {
                    if self.tiles[ny as usize * self.grid_w + nx as usize].kind != TileKind::Sea {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn tile_at_world(&self, wx: f32, wy: f32) -> TileKind {
        let gx = (wx / TILE_SIZE as f32).floor() as i32;
        let gy = (wy / TILE_SIZE as f32).floor() as i32;
        if gx < 0 || gy < 0 || gx >= self.grid_w as i32 || gy >= self.grid_h as i32 {
            return TileKind::Sea;
        }
        self.tiles[gy as usize * self.grid_w + gx as usize].kind
    }

    pub fn is_tile_blocked(&self, gx: usize, gy: usize) -> bool {
        let idx = gy * self.grid_w + gx;
        self.tiles[idx].kind == TileKind::Sea || self.walls[idx].state == WallState::WoodWall
    }

    /// Calcula el siguiente punto intermedio evitando entrar al mar o atravesar paredes de madera (sin asignaciones por frame)
    fn next_land_step(&mut self, sx: f32, sy: f32, tx: f32, ty: f32) -> (f32, f32) {
        let gw = self.grid_w as i32;
        let gh = self.grid_h as i32;
        let sgx = ((sx / TILE_SIZE as f32).floor() as i32).clamp(0, gw - 1);
        let sgy = ((sy / TILE_SIZE as f32).floor() as i32).clamp(0, gh - 1);
        let tgx = ((tx / TILE_SIZE as f32).floor() as i32).clamp(0, gw - 1);
        let tgy = ((ty / TILE_SIZE as f32).floor() as i32).clamp(0, gh - 1);

        if sgx == tgx && sgy == tgy {
            return (tx, ty);
        }

        // Raycast con huella corporal (±9px X, -6.5..+5.5px Y) para que el colono no choque con esquinas en diagonal
        let steps = ((tx - sx).abs().max((ty - sy).abs()) / 16.0).ceil().clamp(1.0, 48.0) as i32;
        let mut hits_blocked = false;
        let goal_is_solid = self.is_tile_blocked(tgx as usize, tgy as usize);
        'ray: for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let px = sx + (tx - sx) * t;
            let py = sy + (ty - sy) * t;
            for &(ox, oy) in &[(-9.0f32, -6.5f32), (9.0, -6.5), (-9.0, 5.5), (9.0, 5.5), (0.0, 0.0)] {
                let gx = ((px + ox) / TILE_SIZE as f32).floor() as i32;
                let gy = ((py + oy) / TILE_SIZE as f32).floor() as i32;
                if gx < 0 || gy < 0 || gx >= gw || gy >= gh {
                    hits_blocked = true;
                    break 'ray;
                }
                if (gx != tgx || gy != tgy || goal_is_solid) && self.is_tile_blocked(gx as usize, gy as usize) {
                    hits_blocked = true;
                    break 'ray;
                }
            }
        }
        if !hits_blocked {
            return (tx, ty);
        }

        let total = self.grid_w * self.grid_h;
        if self.bfs_parent.len() != total {
            self.bfs_parent.resize(total, -1);
        } else {
            self.bfs_parent.fill(-1);
        }
        self.bfs_queue.clear();

        let start_idx = (sgy as usize * self.grid_w + sgx as usize) as i32;
        let goal_idx = (tgy as usize * self.grid_w + tgx as usize) as i32;
        self.bfs_parent[start_idx as usize] = start_idx;
        self.bfs_queue.push_back(start_idx);

        let mut found = false;
        let mut expanded = 0;
        let mut best_tile = start_idx;
        let mut best_d2 = (tgx - sgx) * (tgx - sgx) + (tgy - sgy) * (tgy - sgy);

        while let Some(cur) = self.bfs_queue.pop_front() {
            if cur == goal_idx {
                found = true;
                break;
            }
            expanded += 1;
            if expanded > 3600 {
                break;
            }
            let cx = cur % gw;
            let cy = cur / gw;
            let cur_d2 = (tgx - cx) * (tgx - cx) + (tgy - cy) * (tgy - cy);
            if cur_d2 < best_d2 {
                best_d2 = cur_d2;
                best_tile = cur;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= gw || ny >= gh {
                    continue;
                }
                let nidx = ny * gw + nx;
                if self.bfs_parent[nidx as usize] != -1 {
                    continue;
                }
                if self.is_tile_blocked(nx as usize, ny as usize) && (nidx != goal_idx || goal_is_solid) {
                    continue;
                }
                self.bfs_parent[nidx as usize] = cur;
                self.bfs_queue.push_back(nidx);
            }
        }

        let target_step = if found {
            goal_idx
        } else if best_tile != start_idx {
            best_tile
        } else {
            // Objetivo completamente sellado: mantener al colono en el borde libre sin empujar contra el muro
            return (sx, sy);
        };

        let mut step = target_step;
        while self.bfs_parent[step as usize] != start_idx && self.bfs_parent[step as usize] != step {
            step = self.bfs_parent[step as usize];
        }
        let wx = ((step % gw) as f32 + 0.5) * TILE_SIZE as f32;
        let wy = ((step / gw) as f32 + 0.5) * TILE_SIZE as f32;
        (wx, wy)
    }

    pub fn spawn_particle(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        color: Rgba,
        size: i32,
        life: f32,
    ) {
        let idx = self.particle_cursor % self.particles.len();
        self.particle_cursor = self.particle_cursor.wrapping_add(1);
        self.particles[idx] = Particle {
            active: true,
            x,
            y,
            vx,
            vy,
            life,
            max_life: life,
            color,
            size,
        };
    }

    pub fn step_simulation(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        self.sim_time += dt;
        self.tick_count = self.tick_count.wrapping_add(1);

        // Ciclo día / atardecer suave
        self.time_of_day += dt * 0.012;
        if self.time_of_day >= 1.0 {
            self.time_of_day -= 1.0;
            self.cycle += 1;
        }

        // Crecimiento gradual de cultivos sembrados (Papas y Zanahorias)
        let mut farm_stage_changed = false;
        let sun_mult = if self.time_of_day > 0.15 && self.time_of_day < 0.80 { 1.15 } else { 0.65 };
        for idx in 0..self.farm_plots.len() {
            let fp = &mut self.farm_plots[idx];
            if !fp.active || matches!(fp.stage, CropStage::Untilled | CropStage::Mature) {
                continue;
            }
            let fert = match self.tiles[idx].variant {
                0 | 1 => 1.0,
                2 => 1.12,
                _ => 0.82,
            };
            let rate = match fp.crop {
                CropKind::Potato => 0.048,
                CropKind::Carrot => 0.056,
            };
            fp.growth = (fp.growth + dt * rate * fert * sun_mult).min(1.0);
            let next_stage = if fp.growth >= 1.0 {
                CropStage::Mature
            } else if fp.growth >= 0.45 {
                CropStage::Growing
            } else {
                CropStage::Planted
            };
            if next_stage != fp.stage {
                fp.stage = next_stage;
                if next_stage == CropStage::Mature {
                    farm_stage_changed = true;
                }
            }
        }

        // Chispas ocasionales de la hoguera del refugio
        if self.tick_count % 14 == 0 {
            let mut rng = Rng::new(self.seed ^ self.tick_count);
            self.spawn_particle(
                self.refuge_x + (rng.next_f32() - 0.5) * 10.0,
                self.refuge_y - 12.0,
                (rng.next_f32() - 0.5) * 12.0,
                -22.0 - rng.next_f32() * 14.0,
                rgba(248, 198, 92, 230),
                2,
                0.85,
            );
        }

        for p in &mut self.particles {
            if !p.active {
                continue;
            }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 18.0 * dt;
            p.life -= dt;
            if p.life <= 0.0 {
                p.active = false;
            }
        }

        let max_w_px = (self.grid_w as f32 - 1.5) * TILE_SIZE as f32;
        let max_h_px = (self.grid_h as f32 - 1.5) * TILE_SIZE as f32;

        // Precalcular puntos de paso con caché temporal para evitar BFS cada frame en móvil
        let col_count = self.colonists.len();
        self.waypoints_scratch.clear();
        self.waypoints_scratch.resize(col_count, (0.0, 0.0));
        for ci in 0..col_count {
            let (cx, cy, tx, ty, cached_x, cached_y, need_refresh) = {
                let c = &mut self.colonists[ci];
                c.wp_refresh_timer -= dt;
                let needs_move = !matches!(c.intent, ColonistIntent::Idle | ColonistIntent::Rest)
                    && ((c.target_x - c.x).powi(2) + (c.target_y - c.y).powi(2)) > 100.0;
                if !needs_move {
                    (c.x, c.y, c.target_x, c.target_y, c.target_x, c.target_y, false)
                } else {
                    let reached_wp = ((c.cached_wp_x - c.x).powi(2) + (c.cached_wp_y - c.y).powi(2)) < 256.0;
                    let refresh = c.wp_refresh_timer <= 0.0 || reached_wp;
                    (c.x, c.y, c.target_x, c.target_y, c.cached_wp_x, c.cached_wp_y, refresh)
                }
            };
            if need_refresh {
                let wp = self.next_land_step(cx, cy, tx, ty);
                self.colonists[ci].cached_wp_x = wp.0;
                self.colonists[ci].cached_wp_y = wp.1;
                self.colonists[ci].wp_refresh_timer = 0.28;
                self.waypoints_scratch[ci] = wp;
            } else {
                self.waypoints_scratch[ci] = (cached_x, cached_y);
            }
        }

        let mut drop_events: Vec<(FloorItemKind, f32, f32, i32, bool)> = Vec::new();
        let mut remove_item_ids: Vec<u32> = Vec::new();
        let mut release_item_ids: Vec<u32> = Vec::new();
        let mut harvest_prop_ids: Vec<(u32, u8, f32, f32, bool)> = Vec::new();
        let mut levelup_fx: Vec<(f32, f32)> = Vec::new();
        let mut sleep_zzz_fx: Vec<(f32, f32)> = Vec::new();
        let mut build_fx: Vec<(f32, f32)> = Vec::new();
        let mut changed_storage = farm_stage_changed;

        // Consultar qué props siguen designados, activos y su subtipo (especie de árbol/arbusto)
        let active_designated_props: Vec<(u32, bool, i32, u8)> = self
            .props
            .iter()
            .map(|p| (p.id, p.designated, p.amount, p.subtype))
            .collect();
        let is_prop_ready = |pid: u32, require_designated: bool| -> bool {
            active_designated_props
                .iter()
                .find(|&&(id, _, _, _)| id == pid)
                .map_or(false, |&(_, des, amt, _)| amt > 0 && (!require_designated || des))
        };
        let prop_subtype_of = |pid: u32| -> u8 {
            active_designated_props
                .iter()
                .find(|&&(id, _, _, _)| id == pid)
                .map_or(0, |&(_, _, _, sub)| sub)
        };

        let mut available_wood_for_build = self.wood;
        let gw_ref = self.grid_w;
        let gh_ref = self.grid_h;
        let walls_ref = &mut self.walls;
        let farms_ref = &mut self.farm_plots;
        let tiles_ref = &self.tiles;
        let tick_now = self.tick_count;

        let is_body_wall_blocked = |px: f32, py: f32, w_slice: &[WallCell]| -> bool {
            for &(ox, oy) in &[(-9.0f32, -6.5f32), (9.0, -6.5), (-9.0, 5.5), (9.0, 5.5)] {
                let gx = ((px + ox) / TILE_SIZE as f32).floor() as isize;
                let gy = ((py + oy) / TILE_SIZE as f32).floor() as isize;
                if gx < 0 || gy < 0 || (gx as usize) >= gw_ref || (gy as usize) >= gh_ref {
                    return true;
                }
                if w_slice[gy as usize * gw_ref + gx as usize].state == WallState::WoodWall {
                    return true;
                }
            }
            false
        };

        // Si un colono quedó traslapado con un muro (p.ej. recién construido), lo expulsa al punto libre más cercano
        let eject_outside_walls = |px: f32, py: f32, hx: f32, hy: f32, w_slice: &[WallCell]| -> Option<(f32, f32)> {
            if !is_body_wall_blocked(px, py, w_slice) {
                return None;
            }
            let mut best_land: Option<(f32, f32, f32)> = None;
            let mut best_any: Option<(f32, f32, f32)> = None;
            for r in [8.0f32, 16.0, 24.0, 34.0, 46.0, 60.0, 76.0, 96.0] {
                for step in 0..16 {
                    let ang = (step as f32 / 16.0) * std::f32::consts::TAU;
                    let cx = (px + ang.cos() * r).clamp(64.0, max_w_px);
                    let cy = (py + ang.sin() * r).clamp(64.0, max_h_px);
                    if is_body_wall_blocked(cx, cy, w_slice) {
                        continue;
                    }
                    let d_score = (cx - px).hypot(cy - py) + 0.12 * (cx - hx).hypot(cy - hy);
                    let gx = (cx / TILE_SIZE as f32).floor() as usize;
                    let gy = (cy / TILE_SIZE as f32).floor() as usize;
                    let is_land = tiles_ref[gy * gw_ref + gx].kind != TileKind::Sea;
                    if is_land {
                        if best_land.map_or(true, |b| d_score < b.0) {
                            best_land = Some((d_score, cx, cy));
                        }
                    } else if best_any.map_or(true, |b| d_score < b.0) {
                        best_any = Some((d_score, cx, cy));
                    }
                }
                if let Some((_, bx, by)) = best_land {
                    return Some((bx, by));
                }
            }
            best_any.map(|(_, bx, by)| (bx, by))
        };

        // Desplazamiento con deslizamiento lateral en esquinas para evitar atascos de 1px contra paredes
        let move_with_wall_slide = |col: &mut Colonist, speed: f32, wx_t: f32, wy_t: f32, w_slice: &[WallCell]| {
            let nx = (col.x + col.vx * dt).clamp(64.0, max_w_px);
            let ny = (col.y + col.vy * dt).clamp(64.0, max_h_px);
            let mut blocked_x = false;
            let mut blocked_y = false;

            if !is_body_wall_blocked(nx, col.y, w_slice) {
                col.x = nx;
            } else {
                blocked_x = true;
            }
            if !is_body_wall_blocked(col.x, ny, w_slice) {
                col.y = ny;
            } else {
                blocked_y = true;
            }

            if blocked_x && col.vy.abs() < speed * 0.45 {
                let tile_cy = ((col.y / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
                let dir_y = if (wy_t - col.y).abs() > 2.0 {
                    (wy_t - col.y).signum()
                } else if (tile_cy - col.y).abs() > 1.0 {
                    (tile_cy - col.y).signum()
                } else {
                    1.0
                };
                let sy = (col.y + dir_y * speed * 0.68 * dt).clamp(64.0, max_h_px);
                if !is_body_wall_blocked(col.x, sy, w_slice) {
                    col.y = sy;
                }
            }
            if blocked_y && col.vx.abs() < speed * 0.45 {
                let tile_cx = ((col.x / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
                let dir_x = if (wx_t - col.x).abs() > 2.0 {
                    (wx_t - col.x).signum()
                } else if (tile_cx - col.x).abs() > 1.0 {
                    (tile_cx - col.x).signum()
                } else {
                    1.0
                };
                let sx = (col.x + dir_x * speed * 0.68 * dt).clamp(64.0, max_w_px);
                if !is_body_wall_blocked(sx, col.y, w_slice) {
                    col.x = sx;
                }
            }
            if blocked_x || blocked_y {
                col.wp_refresh_timer = 0.0;
            }
        };

        for ci in 0..col_count {
            let (wx_step, wy_step) = self.waypoints_scratch[ci];
            let col = &mut self.colonists[ci];

            // Expulsión automática preventiva si el colono quedó dentro de un muro sólido
            if let Some((ex, ey)) = eject_outside_walls(col.x, col.y, col.home_x, col.home_y, walls_ref) {
                col.x = ex;
                col.y = ey;
                col.wp_refresh_timer = 0.0;
            }

            let gx = (col.x / TILE_SIZE as f32).floor() as i32;
            let gy = (col.y / TILE_SIZE as f32).floor() as i32;
            let cell_kind = if gx >= 0
                && gy >= 0
                && (gx as usize) < gw_ref
                && (gy as usize) < gh_ref
            {
                tiles_ref[gy as usize * gw_ref + gx as usize]
            } else {
                TileCell {
                    kind: TileKind::Sea,
                    biome: TileBiome::DeepSea,
                    variant: 0,
                    elevation: 0.0,
                    moisture: 0.0,
                }
            };
            let in_sea = cell_kind.kind == TileKind::Sea;
            let on_mud = cell_kind.kind == TileKind::Earth && cell_kind.variant == 2;

            // 0. Si el colono se queda sin energías, interrumpir su tarea y ponerse a dormir hasta recuperarse
            if col.energy <= 0.01 && col.intent != ColonistIntent::Sleep {
                if let Some(iid) = col.target_item_id.take() {
                    release_item_ids.push(iid);
                }
                if let Some(widx) = col.target_wall_tile.take() {
                    if let Some(wc) = walls_ref.get_mut(widx) {
                        wc.reserved_by = None;
                    }
                }
                if let Some(fidx) = col.target_farm_tile.take() {
                    if let Some(fc) = farms_ref.get_mut(fidx) {
                        fc.reserved_by = None;
                    }
                }
                if let Some(carried) = col.carrying_item.take() {
                    let amt = col.carry_amount.max(1);
                    drop_events.push((carried, col.x, col.y, amt, false));
                    col.carry_amount = 0;
                    col.rebuild_sprite_cache();
                    changed_storage = true;
                }
                col.target_prop_id = None;
                col.work_progress = 0.0;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.intent = ColonistIntent::Sleep;
                col.target_x = col.x;
                col.target_y = col.y;
                col.anim = ColonistAnim::Sleep;
            }

            // Validación estricta de herramienta vs labor (nunca picar con hacha ni talar con pico)
            if !tool_compatible_with_intent(col.equipped_tool, col.intent) {
                col.target_prop_id = None;
                if let Some(fidx) = col.target_farm_tile.take() {
                    if let Some(fc) = farms_ref.get_mut(fidx) {
                        fc.reserved_by = None;
                    }
                }
                col.work_progress = 0.0;
                col.stuck_timer = 0.0;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                continue;
            }

            if col.intent == ColonistIntent::Idle || col.intent == ColonistIntent::Rest {
                col.vx = 0.0;
                col.vy = 0.0;
                col.stuck_timer = 0.0;
                col.anim = if in_sea {
                    ColonistAnim::Swim
                } else {
                    ColonistAnim::Idle
                };
                col.anim_time += dt * 3.0;
                col.energy = (col.energy + dt * 0.09).min(1.0);
                col.idle_timer += dt;
                // Evitar quedarse quieto indefinidamente o lejos del punto inicial de aparición
                if col.intent == ColonistIntent::Idle && col.idle_timer >= 0.75 {
                    col.idle_timer = 0.0;
                    let dx_h = col.home_x - col.x;
                    let dy_h = col.home_y - col.y;
                    let dist_home = (dx_h * dx_h + dy_h * dy_h).sqrt();
                    if dist_home > COLONIST_HOME_LEASH_RADIUS {
                        col.target_x = col.home_x;
                        col.target_y = col.home_y;
                    } else {
                        let ang = ((tick_now as f32 * 0.37) + (col.id as f32 * 2.09)) % std::f32::consts::TAU;
                        let r = 48.0 + ((col.id * 37 + tick_now as u32 * 13) % 105) as f32;
                        col.target_x = (col.home_x + ang.cos() * r).clamp(64.0, max_w_px);
                        col.target_y = (col.home_y + ang.sin() * r * 0.85).clamp(64.0, max_h_px);
                    }
                    col.last_dist_to_target = ((col.target_x - col.x).powi(2) + (col.target_y - col.y).powi(2)).sqrt();
                    col.wp_refresh_timer = 0.0;
                    col.intent = ColonistIntent::Wander;
                }
                continue;
            }

            col.idle_timer = 0.0;

            // Estado de sueño: camina a su lugar si tiene algo de energía, o se duerme de inmediato y recupera hasta 100%
            if col.intent == ColonistIntent::Sleep {
                let d2_sleep = (col.target_x - col.x).powi(2) + (col.target_y - col.y).powi(2);
                if d2_sleep > 16.0 * 16.0 && col.energy > 0.03 {
                    let dx = wx_step - col.x;
                    let dy = wy_step - col.y;
                    let d = (dx * dx + dy * dy).sqrt().max(0.001);
                    let sp = if in_sea { 30.0 } else { 46.0 };
                    col.vx = (dx / d) * sp;
                    col.vy = (dy / d) * sp;
                    move_with_wall_slide(col, sp, wx_step, wy_step, walls_ref);
                    col.facing = vector_to_facing(col.vx, col.vy);
                    col.anim = if in_sea { ColonistAnim::Swim } else { ColonistAnim::Walk };
                    col.anim_time += dt * 5.2;
                    col.energy = (col.energy - dt * 0.006).max(0.0);
                } else {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.anim = ColonistAnim::Sleep;
                    col.anim_time += dt * 2.0;
                    col.energy = (col.energy + dt * 0.16).min(1.0);
                    if (tick_now + col.id as u64 * 17) % 42 == 0 {
                        sleep_zzz_fx.push((col.x - 10.0, col.y - 24.0));
                    }
                    if col.energy >= 0.99 {
                        col.energy = 1.0;
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                    }
                }
                continue;
            }

            // Si la tala, minado o corte perdió su designación o se agotó, volver a reposo tranquilo
            if matches!(
                col.intent,
                ColonistIntent::GatherWood | ColonistIntent::GatherStone | ColonistIntent::CutShrub
            ) {
                if let Some(pid) = col.target_prop_id {
                    if !is_prop_ready(pid, true) {
                        col.target_prop_id = None;
                        col.work_progress = 0.0;
                        col.stuck_timer = 0.0;
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                        continue;
                    }
                }
            }

            // Validar plano de pared y cultivo si siguen activos
            if col.intent == ColonistIntent::BuildWall {
                let valid = col
                    .target_wall_tile
                    .and_then(|idx| walls_ref.get(idx))
                    .map_or(false, |w| w.state == WallState::WoodBlueprint);
                let carrying_wood = col.carrying_item.map_or(false, |k| k.is_wood());
                let has_wood = carrying_wood || available_wood_for_build >= WOOD_WALL_COST;
                if !valid || !has_wood {
                    if let Some(widx) = col.target_wall_tile.take() {
                        if let Some(wc) = walls_ref.get_mut(widx) {
                            wc.reserved_by = None;
                        }
                    }
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::TendFarm {
                let valid = col
                    .target_farm_tile
                    .and_then(|idx| farms_ref.get(idx))
                    .map_or(false, |f| f.active && matches!(f.stage, CropStage::Untilled | CropStage::Mature));
                if !valid {
                    if let Some(fidx) = col.target_farm_tile.take() {
                        if let Some(fc) = farms_ref.get_mut(fidx) {
                            fc.reserved_by = None;
                        }
                    }
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            // Si pasea y se alejó demasiado de su zona de aparición, reorientar suavemente hacia casa
            if col.intent == ColonistIntent::Wander {
                let dist_home = (col.x - col.home_x).hypot(col.y - col.home_y);
                let target_dist_home = (col.target_x - col.home_x).hypot(col.target_y - col.home_y);
                if dist_home > COLONIST_HOME_LEASH_RADIUS || target_dist_home > COLONIST_HOME_LEASH_RADIUS {
                    col.target_x = col.home_x;
                    col.target_y = col.home_y;
                }
            }

            let dx_final = col.target_x - col.x;
            let dy_final = col.target_y - col.y;
            let dist_final = (dx_final * dx_final + dy_final * dy_final).sqrt();

            // 1. Dejando objeto llevado en las manos dentro de la zona de almacenamiento
            if col.intent == ColonistIntent::HaulToStorage && col.carrying_item.is_some() {
                if dist_final < 24.0 {
                    if let Some(kind) = col.carrying_item.take() {
                        let amt = col.carry_amount.max(1);
                        drop_events.push((kind, col.target_x, col.target_y, amt, true));
                        changed_storage = true;
                        if col.add_profession_xp(ProfessionKind::Hauler, 20) {
                            levelup_fx.push((col.x, col.y));
                        }
                    }
                    col.carry_amount = 0;
                    col.target_item_id = None;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    col.rebuild_sprite_cache();
                } else {
                    if dist_final >= col.last_dist_to_target - 2.0 * dt {
                        col.stuck_timer += dt;
                    } else {
                        col.stuck_timer = (col.stuck_timer - dt * 2.0).max(0.0);
                    }
                    col.last_dist_to_target = dist_final;
                    if col.stuck_timer >= 1.5 {
                        if let Some(kind) = col.carrying_item.take() {
                            let amt = col.carry_amount.max(1);
                            drop_events.push((kind, col.x, col.y, amt, false));
                            changed_storage = true;
                        }
                        col.carry_amount = 0;
                        col.target_item_id = None;
                        col.stuck_timer = 0.0;
                        col.wp_refresh_timer = 0.0;
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                        col.rebuild_sprite_cache();
                        continue;
                    }

                    let dx = wx_step - col.x;
                    let dy = wy_step - col.y;
                    let d = (dx * dx + dy * dy).sqrt().max(0.001);
                    let prof_bonus = 1.0 + col.profession_level(ProfessionKind::Hauler) as f32 * 0.05;
                    let speed = if in_sea {
                        36.0
                    } else if on_mud {
                        54.0 * prof_bonus
                    } else {
                        70.0 * prof_bonus
                    };
                    col.vx = (dx / d) * speed;
                    col.vy = (dy / d) * speed;
                    move_with_wall_slide(col, speed, wx_step, wy_step, walls_ref);
                    col.facing = vector_to_facing(col.vx, col.vy);
                    col.anim = if in_sea {
                        ColonistAnim::Swim
                    } else {
                        ColonistAnim::Carry
                    };
                    col.anim_time += dt * 7.5;
                    col.energy = (col.energy - dt * 0.015).max(0.0);
                }
                continue;
            }

            // 2. Acercarse al objetivo con detección rápida de atasco y deslizamiento lateral
            let reach_dist = match col.intent {
                ColonistIntent::EquipTool | ColonistIntent::PickupItem => 24.0,
                ColonistIntent::GatherWood
                | ColonistIntent::GatherStone
                | ColonistIntent::GatherFood
                | ColonistIntent::CutShrub => 28.0,
                ColonistIntent::TendFarm => 28.0,
                ColonistIntent::BuildWall => 56.0,
                _ => 12.0,
            };

            if dist_final > reach_dist {
                if dist_final >= col.last_dist_to_target - 2.0 * dt {
                    col.stuck_timer += dt;
                } else {
                    col.stuck_timer = (col.stuck_timer - dt * 2.0).max(0.0);
                }
                col.last_dist_to_target = dist_final;
                if col.stuck_timer >= 1.5 {
                    if let Some(iid) = col.target_item_id.take() {
                        release_item_ids.push(iid);
                    }
                    if let Some(widx) = col.target_wall_tile.take() {
                        if let Some(wc) = walls_ref.get_mut(widx) {
                            wc.reserved_by = None;
                        }
                    }
                    if let Some(fidx) = col.target_farm_tile.take() {
                        if let Some(fc) = farms_ref.get_mut(fidx) {
                            fc.reserved_by = None;
                        }
                    }
                    // Pequeño paso hacia el centro de la loseta actual para despegarse de bordes bloqueados
                    let tile_cx = ((col.x / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
                    let tile_cy = ((col.y / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
                    let ndx = tile_cx - col.x;
                    let ndy = tile_cy - col.y;
                    let nd = (ndx * ndx + ndy * ndy).sqrt();
                    if nd > 2.0 {
                        let step_x = (col.x + (ndx / nd) * 6.0).clamp(64.0, max_w_px);
                        let step_y = (col.y + (ndy / nd) * 6.0).clamp(64.0, max_h_px);
                        if !is_body_wall_blocked(step_x, step_y, walls_ref) {
                            col.x = step_x;
                            col.y = step_y;
                        }
                    }
                    col.target_prop_id = None;
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.wp_refresh_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }

                let dx = wx_step - col.x;
                let dy = wy_step - col.y;
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                let base_speed = if col.intent == ColonistIntent::Wander {
                    38.0 // Paseo tranquilo cerca de la colonia
                } else {
                    66.0
                };
                let speed = if in_sea {
                    32.0
                } else if on_mud {
                    base_speed * 0.78
                } else {
                    base_speed
                };
                col.vx = (dx / d) * speed;
                col.vy = (dy / d) * speed;
                move_with_wall_slide(col, speed, wx_step, wy_step, walls_ref);
                col.facing = vector_to_facing(col.vx, col.vy);
                col.anim = if in_sea {
                    ColonistAnim::Swim
                } else if col.carrying_item.is_some() {
                    ColonistAnim::Carry
                } else {
                    ColonistAnim::Walk
                };
                col.anim_time += dt * if col.intent == ColonistIntent::Wander { 4.8 } else { 7.0 };
                let drain = if col.intent == ColonistIntent::Wander { 0.004 } else { 0.014 };
                col.energy = (col.energy - dt * drain).max(0.0);
                continue;
            }

            col.stuck_timer = 0.0;

            // 3. Acción al llegar al objetivo
            match col.intent {
                ColonistIntent::EquipTool => {
                    if let Some(iid) = col.target_item_id {
                        if let Some(item) = self.floor_items.iter().find(|it| it.id == iid) {
                            if let Some(new_tool) = item.kind.to_tool() {
                                if let Some(old_kind) = FloorItemKind::from_tool(col.equipped_tool) {
                                    drop_events.push((old_kind, col.x + 8.0, col.y + 4.0, 1, false));
                                }
                                col.equipped_tool = new_tool;
                                remove_item_ids.push(iid);
                                changed_storage = true;
                                col.rebuild_sprite_cache();
                            }
                        }
                    }
                    col.target_item_id = None;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                }
                ColonistIntent::PickupItem => {
                    if let Some(iid) = col.target_item_id {
                        if let Some(item) = self.floor_items.iter().find(|it| it.id == iid) {
                            col.carrying_item = Some(item.kind);
                            col.carry_amount = item.amount;
                            remove_item_ids.push(iid);
                            changed_storage = true;
                            col.rebuild_sprite_cache();
                        }
                    }
                    col.target_item_id = None;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Carry;
                }
                ColonistIntent::GatherWood | ColonistIntent::GatherStone | ColonistIntent::GatherFood => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let (matching_prof, base_xp) = match col.intent {
                        ColonistIntent::GatherWood => (ProfessionKind::Lumberjack, 25u32),
                        ColonistIntent::GatherStone => (ProfessionKind::Miner, 28u32),
                        _ => (ProfessionKind::Farmer, 22u32),
                    };
                    let prof_level = col.profession_level(matching_prof);
                    let prof_mult = 1.0 + (prof_level as f32 * 0.08);
                    let tool_mult = match (col.intent, col.equipped_tool) {
                        (ColonistIntent::GatherWood, ToolKind::Axe) => 1.5,
                        (ColonistIntent::GatherStone, ToolKind::Pickaxe) => 1.5,
                        (ColonistIntent::GatherFood, ToolKind::Hoe)
                        | (ColonistIntent::GatherFood, ToolKind::Shovel) => 1.35,
                        _ => 1.0,
                    };
                    let total_mult = tool_mult * prof_mult;
                    col.anim_time += dt * 8.0 * total_mult;
                    col.work_progress += dt * total_mult;
                    col.energy = (col.energy - dt * 0.028).max(0.0);

                    if col.work_progress >= 1.8 {
                        col.work_progress = 0.0;
                        let item_kind = match col.intent {
                            ColonistIntent::GatherWood => {
                                let sp_sub = col.target_prop_id.map_or(0, prop_subtype_of);
                                FloorItemKind::wood_from_tree_species(sp_sub)
                            }
                            ColonistIntent::GatherStone => FloorItemKind::Stone,
                            _ => FloorItemKind::Berries,
                        };
                        col.carrying_item = Some(item_kind);
                        col.carry_amount = 3;
                        col.rebuild_sprite_cache();

                        let xp_gain = if tool_mult > 1.0 { base_xp + 10 } else { base_xp };
                        if col.add_profession_xp(matching_prof, xp_gain) {
                            levelup_fx.push((col.x, col.y));
                        }

                        if let Some(pid) = col.target_prop_id {
                            harvest_prop_ids.push((pid, item_kind as u8, col.x, col.y, false));
                        }
                        col.target_prop_id = None;
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::CutShrub => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col.profession_level(ProfessionKind::Lumberjack);
                    let prof_mult = 1.0 + (prof_level as f32 * 0.08);
                    let tool_mult = match col.equipped_tool {
                        ToolKind::Axe => 1.5,
                        ToolKind::Sword => 1.35,
                        ToolKind::Hoe => 1.25,
                        _ => 1.0,
                    };
                    let total_mult = tool_mult * prof_mult;
                    col.anim_time += dt * 8.5 * total_mult;
                    col.work_progress += dt * total_mult;
                    col.energy = (col.energy - dt * 0.022).max(0.0);

                    if col.work_progress >= 1.05 {
                        col.work_progress = 0.0;
                        col.carrying_item = Some(FloorItemKind::Sticks);
                        col.carry_amount = 3;
                        col.rebuild_sprite_cache();

                        let xp_gain = if tool_mult > 1.0 { 22 } else { 16 };
                        if col.add_profession_xp(ProfessionKind::Lumberjack, xp_gain) {
                            levelup_fx.push((col.x, col.y));
                        }

                        if let Some(pid) = col.target_prop_id {
                            harvest_prop_ids.push((pid, FloorItemKind::Sticks as u8, col.x, col.y, true));
                        }
                        col.target_prop_id = None;
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::BuildWall => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col.profession_level(ProfessionKind::Builder);
                    let mult = 1.0 + (prof_level as f32 * 0.10);
                    col.anim_time += dt * 8.0 * mult;
                    col.energy = (col.energy - dt * 0.026).max(0.0);

                    if let Some(widx) = col.target_wall_tile {
                        if let Some(wc) = walls_ref.get_mut(widx) {
                            wc.progress += dt * mult;
                            if wc.progress >= 1.35 {
                                let carrying_wood = col.carrying_item.map_or(false, |k| k.is_wood());
                                let consumed = if carrying_wood && col.carry_amount >= WOOD_WALL_COST {
                                    col.carry_amount -= WOOD_WALL_COST;
                                    if col.carry_amount <= 0 {
                                        col.carrying_item = None;
                                        col.carry_amount = 0;
                                        col.rebuild_sprite_cache();
                                    }
                                    true
                                } else if available_wood_for_build >= WOOD_WALL_COST {
                                    available_wood_for_build -= WOOD_WALL_COST;
                                    true
                                } else {
                                    false
                                };

                                if consumed {
                                    wc.state = WallState::WoodWall;
                                    wc.progress = 1.0;
                                    wc.reserved_by = None;
                                    build_fx.push((col.target_x, col.target_y));
                                    if col.add_profession_xp(ProfessionKind::Builder, 30) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    changed_storage = true;
                                } else {
                                    wc.progress = 0.0;
                                    wc.reserved_by = None;
                                }
                                col.target_wall_tile = None;
                                col.intent = ColonistIntent::Idle;
                                col.anim = ColonistAnim::Idle;
                            }
                        }
                    } else {
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::TendFarm => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col.profession_level(ProfessionKind::Farmer);
                    let prof_mult = 1.0 + (prof_level as f32 * 0.09);
                    let tool_mult = match col.equipped_tool {
                        ToolKind::Hoe => 1.5,
                        ToolKind::Shovel => 1.25,
                        _ => 1.0,
                    };
                    let total_mult = prof_mult * tool_mult;
                    col.anim_time += dt * 8.0 * total_mult;
                    col.work_progress += dt * total_mult;
                    col.energy = (col.energy - dt * 0.022).max(0.0);

                    if col.work_progress >= 1.4 {
                        col.work_progress = 0.0;
                        if let Some(fidx) = col.target_farm_tile.take() {
                            if let Some(fc) = farms_ref.get_mut(fidx) {
                                fc.reserved_by = None;
                                if fc.stage == CropStage::Untilled {
                                    fc.stage = CropStage::Planted;
                                    fc.growth = 0.04;
                                    if col.add_profession_xp(ProfessionKind::Farmer, 18) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    changed_storage = true;
                                } else if fc.stage == CropStage::Mature {
                                    let harvest_item = fc.crop.to_floor_item();
                                    fc.stage = CropStage::Untilled;
                                    fc.growth = 0.0;
                                    col.carrying_item = Some(harvest_item);
                                    col.carry_amount = 3;
                                    col.rebuild_sprite_cache();
                                    if col.add_profession_xp(ProfessionKind::Farmer, 28) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    changed_storage = true;
                                }
                            }
                        }
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                    }
                }
                _ => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.anim = if in_sea {
                        ColonistAnim::Swim
                    } else {
                        ColonistAnim::Idle
                    };
                    col.anim_time += dt * 3.0;
                    col.intent = ColonistIntent::Idle;
                }
            }
        }

        // Expulsión inmediata en el mismo tick para cualquier colono cercano a una pared recién terminada
        if !build_fx.is_empty() {
            let walls_ro = &self.walls;
            let tiles_ro = &self.tiles;
            let gw_ro = self.grid_w;
            let gh_ro = self.grid_h;
            let blocked_fn = |px: f32, py: f32| -> bool {
                for &(ox, oy) in &[(-9.0f32, -6.5f32), (9.0, -6.5), (-9.0, 5.5), (9.0, 5.5)] {
                    let gx = ((px + ox) / TILE_SIZE as f32).floor() as isize;
                    let gy = ((py + oy) / TILE_SIZE as f32).floor() as isize;
                    if gx < 0 || gy < 0 || (gx as usize) >= gw_ro || (gy as usize) >= gh_ro {
                        return true;
                    }
                    if walls_ro[gy as usize * gw_ro + gx as usize].state == WallState::WoodWall {
                        return true;
                    }
                }
                false
            };
            for col in &mut self.colonists {
                if blocked_fn(col.x, col.y) {
                    let mut best: Option<(f32, f32, f32)> = None;
                    for r in [8.0f32, 16.0, 24.0, 34.0, 46.0, 60.0, 76.0] {
                        for step in 0..16 {
                            let ang = (step as f32 / 16.0) * std::f32::consts::TAU;
                            let cx = (col.x + ang.cos() * r).clamp(64.0, max_w_px);
                            let cy = (col.y + ang.sin() * r).clamp(64.0, max_h_px);
                            if blocked_fn(cx, cy) {
                                continue;
                            }
                            let gx = (cx / TILE_SIZE as f32).floor() as usize;
                            let gy = (cy / TILE_SIZE as f32).floor() as usize;
                            if tiles_ro[gy * gw_ro + gx].kind == TileKind::Sea {
                                continue;
                            }
                            let sc = (cx - col.x).hypot(cy - col.y) + 0.12 * (cx - col.home_x).hypot(cy - col.home_y);
                            if best.map_or(true, |b| sc < b.0) {
                                best = Some((sc, cx, cy));
                            }
                        }
                        if let Some((_, bx, by)) = best {
                            col.x = bx;
                            col.y = by;
                            col.wp_refresh_timer = 0.0;
                            break;
                        }
                    }
                }
            }
        }

        // Descontar del almacén la madera consumida en paredes construidas
        let used_from_storage = (self.wood - available_wood_for_build).max(0);
        if used_from_storage > 0 {
            self.consume_stored_wood(used_from_storage);
        }

        // Liberar reservas de ítems si algún colono cayó dormido o se atascó antes de recogerlos
        if !release_item_ids.is_empty() {
            for it in &mut self.floor_items {
                if release_item_ids.contains(&it.id) {
                    it.reserved_by = None;
                }
            }
        }

        // Aplicar bajas de ítems recogidos del piso y creación de ítems depositados
        if !remove_item_ids.is_empty() {
            self.floor_items.retain(|it| !remove_item_ids.contains(&it.id));
        }
        for (kind, ix, iy, amt, stored) in drop_events {
            self.spawn_floor_item(kind, ix, iy, amt, stored);
        }

        // Partículas de construcción de pared
        for (bx, by) in build_fx {
            for i in 0..8 {
                let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
                self.spawn_particle(
                    bx,
                    by - 12.0,
                    ang.cos() * 26.0,
                    ang.sin() * 18.0 - 16.0,
                    rgba(196, 144, 88, 255),
                    3,
                    0.6,
                );
            }
        }

        // Partículas sutiles "Z" de sueño
        for (zx, zy) in sleep_zzz_fx {
            self.spawn_particle(
                zx,
                zy,
                4.0,
                -18.0,
                rgba(164, 210, 242, 230),
                2,
                0.95,
            );
        }

        // Partículas de subida de nivel de profesión
        for (lx, ly) in levelup_fx {
            for i in 0..10 {
                let ang = (i as f32 / 10.0) * std::f32::consts::TAU;
                self.spawn_particle(
                    lx,
                    ly - 22.0,
                    ang.cos() * 24.0,
                    ang.sin() * 18.0 - 24.0,
                    rgba(246, 206, 88, 255),
                    3,
                    0.9,
                );
            }
        }

        // Partículas de cosecha y desgaste real de árboles, menas o arbustos cortados
        let mut props_depleted = false;
        for (pid, kind, px, py, full_clear) in harvest_prop_ids {
            let col_p = match kind {
                0 | 11 | 12 | 13 => rgba(152, 108, 68, 255),
                1 => rgba(164, 174, 178, 255),
                10 => rgba(108, 152, 74, 255),
                _ => rgba(224, 74, 78, 255),
            };
            for i in 0..7 {
                let ang = i as f32 * 0.9;
                self.spawn_particle(
                    px,
                    py - 12.0,
                    ang.cos() * 28.0,
                    ang.sin() * 20.0 - 18.0,
                    col_p,
                    2,
                    0.55,
                );
            }
            if let Some(prop) = self.props.iter_mut().find(|p| p.id == pid) {
                if full_clear {
                    prop.amount = 0;
                    prop.designated = false;
                    props_depleted = true;
                } else {
                    prop.amount -= 1;
                    if prop.amount <= 0 {
                        prop.designated = false;
                        props_depleted = true;
                    }
                }
            }
        }
        if props_depleted {
            self.props.retain(|p| p.amount > 0);
            changed_storage = true;
        }
        if changed_storage {
            self.recount_storage_totals();
        }
    }

    pub fn render_to_buffer(&mut self) {
        let w = self.fb_w;
        let h = self.fb_h;
        for px in self.framebuffer.chunks_exact_mut(4) {
            px[0] = 18;
            px[1] = 44;
            px[2] = 54;
            px[3] = 255;
        }

        let zoom = self.zoom.clamp(0.65, 2.2);
        let half_w = (w as f32 * 0.5) / zoom;
        let half_h = (h as f32 * 0.5) / zoom;
        let view_l = self.cam_x - half_w;
        let view_t = self.cam_y - half_h;
        let view_r = self.cam_x + half_w;
        let view_b = self.cam_y + half_h;

        let min_tx = ((view_l / TILE_SIZE as f32).floor() as i32 - 1).max(0);
        let max_tx = ((view_r / TILE_SIZE as f32).ceil() as i32 + 1).min(self.grid_w as i32 - 1);
        let min_ty = ((view_t / TILE_SIZE as f32).floor() as i32 - 1).max(0);
        let max_ty = ((view_b / TILE_SIZE as f32).ceil() as i32 + 1).min(self.grid_h as i32 - 1);

        let refuge_frame = ((self.sim_time * 5.0) as usize) % 2;

        // 1. Renderizar losetas 64x64 + Zonas de almacenamiento + Zonas de cultivo
        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let utx = tx as usize;
                let uty = ty as usize;
                let idx = uty * self.grid_w + utx;
                let cell = self.tiles[idx];
                let sprite = match cell.kind {
                    TileKind::Sea => &self.atlas.sea[(cell.variant as usize) % self.atlas.sea.len()],
                    TileKind::Earth => &self.atlas.earth[(cell.variant as usize) % 4],
                    TileKind::Stone => &self.atlas.stone[(cell.variant as usize) % 4],
                };
                let wx = (tx * TILE_SIZE) as f32;
                let wy = (ty * TILE_SIZE) as f32;
                blit_sprite(&mut self.framebuffer, w, h, sprite, wx, wy, view_l, view_t, zoom);

                // Transiciones Vista Centinela entre Tierra, Piedra y Mar
                if cell.kind != TileKind::Sea {
                    let north_sea = uty > 0 && self.tiles[(uty - 1) * self.grid_w + utx].kind == TileKind::Sea;
                    let west_sea = utx > 0 && self.tiles[uty * self.grid_w + (utx - 1)].kind == TileKind::Sea;
                    let east_sea = (utx + 1) < self.grid_w && self.tiles[uty * self.grid_w + (utx + 1)].kind == TileKind::Sea;

                    if north_sea {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 64.0, 4.0, rgba(96, 82, 62, 210), view_l, view_t, zoom);
                    }
                    if west_sea {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 4.0, 64.0, rgba(96, 82, 62, 210), view_l, view_t, zoom);
                    }
                    if east_sea {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 60.0, wy, 4.0, 64.0, rgba(84, 72, 54, 210), view_l, view_t, zoom);
                    }
                }

                if cell.kind == TileKind::Stone {
                    let n_earth = uty > 0 && self.tiles[(uty - 1) * self.grid_w + utx].kind == TileKind::Earth;
                    let w_earth = utx > 0 && self.tiles[uty * self.grid_w + (utx - 1)].kind == TileKind::Earth;
                    let e_earth = (utx + 1) < self.grid_w && self.tiles[uty * self.grid_w + (utx + 1)].kind == TileKind::Earth;
                    if n_earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 64.0, 3.0, rgba(84, 110, 62, 185), view_l, view_t, zoom);
                    }
                    if w_earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 3.0, 64.0, rgba(76, 102, 58, 175), view_l, view_t, zoom);
                    }
                    if e_earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 61.0, wy, 3.0, 64.0, rgba(76, 102, 58, 175), view_l, view_t, zoom);
                    }
                }

                if cell.kind != TileKind::Sea && (uty + 1) < self.grid_h {
                    let south = self.tiles[(uty + 1) * self.grid_w + utx];
                    if south.kind == TileKind::Sea {
                        let cliff_col = if cell.kind == TileKind::Stone {
                            rgba(54, 60, 64, 255)
                        } else {
                            rgba(58, 42, 30, 255)
                        };
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy + 56.0, 64.0, 10.0, cliff_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 65.0, 60.0, 2.0, rgba(104, 158, 156, 150), view_l, view_t, zoom);
                    } else if cell.kind == TileKind::Stone && south.kind == TileKind::Earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy + 59.0, 64.0, 6.0, rgba(48, 54, 58, 230), view_l, view_t, zoom);
                    }
                }

                // Zona de Almacenamiento estilo RimWorld
                if self.storage_zones[idx] {
                    fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 2.0, 60.0, 60.0, rgba(218, 168, 72, 46), view_l, view_t, zoom);
                    let border_col = rgba(236, 188, 86, 205);
                    let zn = uty > 0 && self.storage_zones[(uty - 1) * self.grid_w + utx];
                    let zs = (uty + 1) < self.grid_h && self.storage_zones[(uty + 1) * self.grid_w + utx];
                    let zw = utx > 0 && self.storage_zones[uty * self.grid_w + (utx - 1)];
                    let ze = (utx + 1) < self.grid_w && self.storage_zones[uty * self.grid_w + (utx + 1)];
                    if !zn {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 2.0, 60.0, 2.5, border_col, view_l, view_t, zoom);
                    }
                    if !zs {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 59.5, 60.0, 2.5, border_col, view_l, view_t, zoom);
                    }
                    if !zw {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 2.0, 2.5, 60.0, border_col, view_l, view_t, zoom);
                    }
                    if !ze {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 59.5, wy + 2.0, 2.5, 60.0, border_col, view_l, view_t, zoom);
                    }
                }

                // Zona de Cultivo (Tierra labrada + Papas / Zanahorias + borde verde)
                let fp = self.farm_plots[idx];
                if fp.active {
                    blit_sprite(&mut self.framebuffer, w, h, &self.atlas.tilled_soil, wx, wy, view_l, view_t, zoom);
                    if fp.stage != CropStage::Untilled {
                        let st_idx = match fp.stage {
                            CropStage::Planted => 0,
                            CropStage::Growing => 1,
                            _ => 2,
                        };
                        let crop_sp = match fp.crop {
                            CropKind::Potato => &self.atlas.crop_potato[st_idx],
                            CropKind::Carrot => &self.atlas.crop_carrot[st_idx],
                        };
                        blit_sprite(&mut self.framebuffer, w, h, crop_sp, wx, wy, view_l, view_t, zoom);
                    }
                    let border_col = if self.selected_farm_tile == Some(idx) {
                        rgba(242, 214, 102, 235)
                    } else if fp.crop == CropKind::Potato {
                        rgba(146, 198, 92, 180)
                    } else {
                        rgba(232, 146, 68, 190)
                    };
                    let fn_n = uty > 0 && self.farm_plots[(uty - 1) * self.grid_w + utx].active;
                    let fn_s = (uty + 1) < self.grid_h && self.farm_plots[(uty + 1) * self.grid_w + utx].active;
                    let fn_w = utx > 0 && self.farm_plots[uty * self.grid_w + (utx - 1)].active;
                    let fn_e = (utx + 1) < self.grid_w && self.farm_plots[uty * self.grid_w + (utx + 1)].active;
                    if !fn_n {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 2.0, 60.0, 2.0, border_col, view_l, view_t, zoom);
                    }
                    if !fn_s {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 60.0, 60.0, 2.0, border_col, view_l, view_t, zoom);
                    }
                    if !fn_w {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 2.0, 2.0, 60.0, border_col, view_l, view_t, zoom);
                    }
                    if !fn_e {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 60.0, wy + 2.0, 2.0, 60.0, border_col, view_l, view_t, zoom);
                    }
                }
            }
        }

        // 2. Ordenación por Y usando búfer reutilizable (kind: 0=Prop, 1=FloorItem, 2=Colonist, 3=Wall)
        self.draw_list_scratch.clear();
        for (idx, prop) in self.props.iter().enumerate() {
            if prop.x >= view_l - 80.0 && prop.x <= view_r + 80.0 && prop.y >= view_t - 80.0 && prop.y <= view_b + 80.0 {
                self.draw_list_scratch.push((prop.y, 0, idx));
            }
        }
        for (idx, item) in self.floor_items.iter().enumerate() {
            if item.x >= view_l - 64.0 && item.x <= view_r + 64.0 && item.y >= view_t - 64.0 && item.y <= view_b + 64.0 {
                self.draw_list_scratch.push((item.y, 1, idx));
            }
        }
        for (idx, col) in self.colonists.iter().enumerate() {
            if col.x >= view_l - 64.0 && col.x <= view_r + 64.0 && col.y >= view_t - 64.0 && col.y <= view_b + 64.0 {
                self.draw_list_scratch.push((col.y, 2, idx));
            }
        }
        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let widx = (ty as usize) * self.grid_w + (tx as usize);
                match self.walls[widx].state {
                    WallState::WoodBlueprint => {
                        // Planos siempre al nivel del suelo por debajo de los colonos
                        let wy_sort = (ty as f32 + 0.04) * TILE_SIZE as f32;
                        self.draw_list_scratch.push((wy_sort, 3, widx));
                    }
                    WallState::WoodWall => {
                        // Alineado con la base frontal 2.5D del muro (y=56/64) para evitar cortes de cabeza
                        let wy_sort = (ty as f32 + 0.88) * TILE_SIZE as f32;
                        self.draw_list_scratch.push((wy_sort, 3, widx));
                    }
                    WallState::None => {}
                }
            }
        }
        self.draw_list_scratch.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        // 3. Dibujar todos los sprites en orden de profundidad
        let draw_len = self.draw_list_scratch.len();
        for di in 0..draw_len {
            let (_, kind, idx) = self.draw_list_scratch[di];
            match kind {
                0 => {
                    let prop = &self.props[idx];
                    let sway = if prop.kind == PropKind::Tree || prop.kind == PropKind::Shrub {
                        ((self.sim_time * 1.8 + prop.sway_phase).sin() * 1.3).round()
                    } else {
                        0.0
                    };
                    let sp = match prop.kind {
                        PropKind::Tree => &self.atlas.trees[(prop.subtype as usize) % self.atlas.trees.len()],
                        PropKind::Refuge => &self.atlas.refuge[refuge_frame],
                        PropKind::Shrub => &self.atlas.shrubs[(prop.subtype as usize) % self.atlas.shrubs.len()],
                        PropKind::Resource => &self.atlas.resources[(prop.subtype as usize) % self.atlas.resources.len()],
                        PropKind::OreVein => &self.atlas.ores[(prop.subtype as usize) % self.atlas.ores.len()],
                    };
                    let ox = prop.x - (sp.w as f32 * 0.5) + sway;
                    let oy = prop.y - (sp.h as f32 * 0.84);
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);

                    if prop.designated {
                        let mark_col = match prop.kind {
                            PropKind::Tree => rgba(242, 162, 64, 240),
                            PropKind::Shrub => rgba(154, 214, 92, 240),
                            _ => rgba(112, 212, 238, 240),
                        };
                        let bx = prop.x - 16.0;
                        let by = prop.y - 30.0;
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 25.0, by, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 30.0, by, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by + 28.0, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by + 23.0, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 25.0, by + 28.0, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 30.0, by + 23.0, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, prop.x - 3.0, by - 6.0, 6.0, 4.0, mark_col, view_l, view_t, zoom);
                    }

                    if self.selected_prop_id == Some(prop.id) {
                        draw_selection_ring(&mut self.framebuffer, w, h, prop.x, prop.y, 18.0, rgba(242, 198, 92, 240), view_l, view_t, zoom);
                    }
                }
                1 => {
                    let item = &self.floor_items[idx];
                    let sp = match item.kind {
                        FloorItemKind::Wood => &self.atlas.wood_items[0],
                        FloorItemKind::WoodPine => &self.atlas.wood_items[1],
                        FloorItemKind::WoodWillow => &self.atlas.wood_items[2],
                        FloorItemKind::WoodPalm => &self.atlas.wood_items[3],
                        FloorItemKind::Sticks => &self.atlas.stick_item,
                        FloorItemKind::Stone => &self.atlas.resources[1],
                        FloorItemKind::Berries => &self.atlas.resources[2],
                        FloorItemKind::Shovel => &self.atlas.tools[0],
                        FloorItemKind::Pickaxe => &self.atlas.tools[1],
                        FloorItemKind::Sword => &self.atlas.tools[2],
                        FloorItemKind::Axe => &self.atlas.tools[3],
                        FloorItemKind::Hoe => &self.atlas.tools[4],
                        FloorItemKind::Potato => &self.atlas.crop_items[0],
                        FloorItemKind::Carrot => &self.atlas.crop_items[1],
                    };
                    let ox = item.x - 24.0;
                    let oy = item.y - 36.0;
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);
                    if self.selected_item_id == Some(item.id) {
                        draw_selection_ring(&mut self.framebuffer, w, h, item.x, item.y, 13.0, rgba(235, 192, 88, 240), view_l, view_t, zoom);
                    }
                }
                2 => {
                    let (cx, cy, cid, canim, wprog) = {
                        let col = &self.colonists[idx];
                        (col.x, col.y, col.id, col.anim, col.work_progress)
                    };
                    if self.selected_colonist_id == Some(cid) {
                        draw_selection_ring(&mut self.framebuffer, w, h, cx, cy + 2.0, 14.0, rgba(132, 224, 152, 245), view_l, view_t, zoom);
                    }
                    let ox = cx - 24.0;
                    let oy = cy - 40.0;
                    let sp = self.colonists[idx].get_or_build_sprite();
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);
                    if canim == ColonistAnim::Work && wprog > 0.02 {
                        let pct = (wprog / 1.8).clamp(0.0, 1.0);
                        fill_world_rect(&mut self.framebuffer, w, h, cx - 9.0, cy - 43.0, 18.0, 3.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, cx - 8.0, cy - 42.0, 16.0 * pct, 1.5, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                    }
                }
                _ => {
                    let wc = self.walls[idx];
                    let gx_u = idx % self.grid_w;
                    let gy_u = idx / self.grid_w;
                    let wx = gx_u as f32 * TILE_SIZE as f32;
                    let wy = gy_u as f32 * TILE_SIZE as f32;
                    let sp = if wc.state == WallState::WoodWall {
                        let mask = self.wall_connection_mask(gx_u, gy_u, false);
                        &self.atlas.wall_wood[(mask as usize) % 16]
                    } else {
                        let mask = self.wall_connection_mask(gx_u, gy_u, true);
                        &self.atlas.wall_blueprint[(mask as usize) % 16]
                    };
                    blit_sprite(&mut self.framebuffer, w, h, sp, wx, wy, view_l, view_t, zoom);
                    if wc.state == WallState::WoodBlueprint && wc.progress > 0.02 {
                        let pct = (wc.progress / 1.35).clamp(0.0, 1.0);
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 14.0, wy + 8.0, 36.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 15.0, wy + 9.0, 34.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                    }
                }
            }
        }

        // 4. Partículas ambientales
        for p in &self.particles {
            if !p.active {
                continue;
            }
            fill_world_rect(&mut self.framebuffer, w, h, p.x, p.y, p.size as f32, p.size as f32, p.color, view_l, view_t, zoom);
        }

        // 5. Luz atmosférica sutil de atardecer / alba en aritmética entera fija (sin floats por píxel)
        let dusk = ((self.time_of_day - 0.5).abs() * 2.0).clamp(0.0, 1.0);
        if dusk > 0.55 {
            let tint = ((dusk - 0.55) * 0.45).clamp(0.0, 0.22);
            let inv = 1.0 - tint;
            let mr = ((inv + tint * 0.65) * 256.0) as u32;
            let mg = ((inv + tint * 0.72) * 256.0) as u32;
            let mb = ((inv + tint * 1.10) * 256.0) as u32;
            for px in self.framebuffer.chunks_exact_mut(4) {
                px[0] = ((px[0] as u32 * mr) >> 8) as u8;
                px[1] = ((px[1] as u32 * mg) >> 8) as u8;
                let b = (px[2] as u32 * mb) >> 8;
                px[2] = if b > 255 { 255 } else { b as u8 };
            }
        }
    }
}

fn vector_to_facing(vx: f32, vy: f32) -> u8 {
    if vx.abs() > vy.abs() {
        if vx >= 0.0 { 1 } else { 3 }
    } else if vy >= 0.0 {
        0
    } else {
        2
    }
}

/// Blit optimizado en punto fijo 16.16 (sin divisiones ni floor() dentro del bucle interno de píxeles)
fn blit_sprite(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    sp: &Sprite,
    wx: f32,
    wy: f32,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let sx0 = ((wx - view_l) * zoom).floor() as i32;
    let sy0 = ((wy - view_t) * zoom).floor() as i32;
    let sx1 = ((wx + sp.w as f32 - view_l) * zoom).ceil() as i32;
    let sy1 = ((wy + sp.h as f32 - view_t) * zoom).ceil() as i32;

    if sx1 <= 0 || sy1 <= 0 || sx0 >= fb_w as i32 || sy0 >= fb_h as i32 {
        return;
    }

    let cx0 = sx0.max(0);
    let cy0 = sy0.max(0);
    let cx1 = sx1.min(fb_w as i32);
    let cy1 = sy1.min(fb_h as i32);
    let inv_zoom = 1.0 / zoom;
    let step_fp = (inv_zoom * 65536.0) as i32;
    let start_src_x_fp = (((cx0 as f32 + 0.5) * inv_zoom + view_l - wx) * 65536.0) as i32;
    let mut src_y_fp = (((cy0 as f32 + 0.5) * inv_zoom + view_t - wy) * 65536.0) as i32;
    let sp_w_i = sp.w as i32;
    let sp_h_i = sp.h as i32;

    for py in cy0..cy1 {
        let src_y = src_y_fp >> 16;
        src_y_fp += step_fp;
        if src_y < 0 || src_y >= sp_h_i {
            continue;
        }
        let dst_row = (py as usize) * fb_w;
        let src_row = (src_y as usize) * sp.w;
        let mut src_x_fp = start_src_x_fp;

        for px in cx0..cx1 {
            let src_x = src_x_fp >> 16;
            src_x_fp += step_fp;
            if src_x < 0 || src_x >= sp_w_i {
                continue;
            }
            let sidx = (src_row + src_x as usize) * 4;
            let a = sp.pixels[sidx + 3];
            if a == 0 {
                continue;
            }
            let didx = (dst_row + px as usize) * 4;
            if a == 255 {
                fb[didx] = sp.pixels[sidx];
                fb[didx + 1] = sp.pixels[sidx + 1];
                fb[didx + 2] = sp.pixels[sidx + 2];
                fb[didx + 3] = 255;
            } else {
                let sa = a as u16;
                let da = 255 - sa;
                fb[didx] = ((sp.pixels[sidx] as u16 * sa + fb[didx] as u16 * da) / 255) as u8;
                fb[didx + 1] = ((sp.pixels[sidx + 1] as u16 * sa + fb[didx + 1] as u16 * da) / 255) as u8;
                fb[didx + 2] = ((sp.pixels[sidx + 2] as u16 * sa + fb[didx + 2] as u16 * da) / 255) as u8;
                fb[didx + 3] = 255;
            }
        }
    }
}

fn fill_world_rect(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    ww: f32,
    wh: f32,
    c: Rgba,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let x0 = ((wx - view_l) * zoom).floor() as i32;
    let y0 = ((wy - view_t) * zoom).floor() as i32;
    let x1 = ((wx + ww - view_l) * zoom).ceil() as i32;
    let y1 = ((wy + wh - view_t) * zoom).ceil() as i32;
    let cx0 = x0.max(0);
    let cy0 = y0.max(0);
    let cx1 = x1.min(fb_w as i32);
    let cy1 = y1.min(fb_h as i32);
    let sa = c[3] as u16;
    let da = 255 - sa;
    for y in cy0..cy1 {
        let row = (y as usize) * fb_w;
        for x in cx0..cx1 {
            let idx = (row + x as usize) * 4;
            if sa == 255 {
                fb[idx] = c[0];
                fb[idx + 1] = c[1];
                fb[idx + 2] = c[2];
                fb[idx + 3] = 255;
            } else {
                fb[idx] = ((c[0] as u16 * sa + fb[idx] as u16 * da) / 255) as u8;
                fb[idx + 1] = ((c[1] as u16 * sa + fb[idx + 1] as u16 * da) / 255) as u8;
                fb[idx + 2] = ((c[2] as u16 * sa + fb[idx + 2] as u16 * da) / 255) as u8;
            }
        }
    }
}

fn draw_selection_ring(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    radius: f32,
    c: Rgba,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let steps = 24;
    for i in 0..steps {
        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let px = wx + a.cos() * radius;
        let py = wy + a.sin() * (radius * 0.45);
        fill_world_rect(fb, fb_w, fb_h, px - 1.0, py - 1.0, 2.0, 2.0, c, view_l, view_t, zoom);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuge_spawns_on_earth_without_initial_storage_or_selected_colonist() {
        let w = World::new(2026, 320, 180);
        assert_eq!(w.colonists.len(), 6);
        assert_eq!(w.tile_at_world(w.refuge_x, w.refuge_y), TileKind::Earth);
        assert!(w.props.iter().any(|p| p.kind == PropKind::Tree));
        assert!(w.props.iter().any(|p| p.kind == PropKind::OreVein));
        assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Axe));
        assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Pickaxe));
        assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Sword));
        assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Shovel));
        assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Hoe));
        assert_eq!(w.storage_cells_count, 0);
        assert_eq!(w.selected_colonist_id, None);
    }

    #[test]
    fn professions_cap_at_five_and_gain_xp_to_level_up() {
        let mut w = World::new(404, 320, 180);
        for c in &w.colonists {
            assert!(!c.professions.is_empty());
            assert!(c.professions.len() <= MAX_COLONIST_PROFESSIONS);
        }
        // Rellenar hasta 5 profesiones activando solo las que aún no tiene, y validar que la 6ta se rechace
        for code in 0..7u8 {
            let kind = ProfessionKind::from_u8(code).unwrap();
            if !w.colonists[0].has_profession(kind) {
                let added = w.toggle_colonist_profession(1, code);
                if w.colonists[0].professions.len() <= MAX_COLONIST_PROFESSIONS {
                    // Si aún no había llegado a 5 antes de esta llamada, debió aceptarse; si ya tenía 5, debió rechazarse
                    let _ = added;
                }
            }
        }
        assert_eq!(w.colonists[0].professions.len(), MAX_COLONIST_PROFESSIONS);
        // Verificar explícitamente que cualquier profesión faltante sea rechazada al llegar a 5
        let missing_code = (0..7u8)
            .find(|&c| !w.colonists[0].has_profession(ProfessionKind::from_u8(c).unwrap()))
            .unwrap();
        assert!(!w.toggle_colonist_profession(1, missing_code));
        assert_eq!(w.colonists[0].professions.len(), MAX_COLONIST_PROFESSIONS);

        let first_prof = w.colonists[0].professions[0].kind;
        assert_eq!(w.colonists[0].profession_level(first_prof), 1);
        let leveled = w.colonists[0].add_profession_xp(first_prof, 70);
        assert!(leveled);
        assert_eq!(w.colonists[0].profession_level(first_prof), 2);
    }

    #[test]
    fn designate_marks_trees_and_ore_veins() {
        let mut w = World::new(888, 320, 180);
        let tree = w.props.iter().find(|p| p.kind == PropKind::Tree).unwrap().clone();
        let ore = w.props.iter().find(|p| p.kind == PropKind::OreVein).unwrap().clone();

        assert_eq!(w.designated_trees_count, 0);
        assert_eq!(w.designated_ores_count, 0);

        assert!(w.designate_at_world(tree.x, tree.y - 10.0, 1));
        assert!(w.designate_at_world(ore.x, ore.y - 10.0, 2));
        assert!(w.designated_trees_count >= 1);
        assert!(w.designated_ores_count >= 1);

        assert!(w.designate_at_world(tree.x, tree.y - 10.0, 0));
    }

    #[test]
    fn map_sizes_and_biomes_vary_across_seeds() {
        let s = World::new_with_config(101, 0, "Aldea".into(), 320, 180);
        let c = World::new_with_config(101, 3, "Coloso".into(), 320, 180);
        assert_eq!(s.grid_w, 32);
        assert_eq!(c.grid_w, 88);
        assert!(c.colonists.len() > s.colonists.len());

        // Probar varias semillas y verificar que existen diferentes biomas y proporciones de tierra
        let mut biomes = std::collections::HashSet::new();
        let mut land_counts = Vec::new();
        for sd in [101u64, 202, 303, 404, 505, 606, 707, 808, 909, 1010, 1212, 1414] {
            let w = World::new_with_config(sd, 1, "Test".into(), 320, 180);
            biomes.insert(w.biome as u8);
            let land = w.tiles.iter().filter(|t| t.kind != TileKind::Sea).count();
            land_counts.push(land);
        }
        assert!(biomes.len() >= 3);
        let min_land = *land_counts.iter().min().unwrap();
        let max_land = *land_counts.iter().max().unwrap();
        assert!(max_land > min_land + 100);
    }

    #[test]
    fn world_generation_is_deterministic_by_seed() {
        let a = World::new(777, 320, 180);
        let b = World::new(777, 320, 180);
        assert_eq!(a.props.len(), b.props.len());
        assert_eq!(a.floor_items.len(), b.floor_items.len());
        assert_eq!(a.tiles[100].kind as u8, b.tiles[100].kind as u8);
    }

    #[test]
    fn tool_compatibility_blocks_mining_with_axe_and_chopping_with_pickaxe() {
        assert!(!tool_compatible_with_intent(ToolKind::Axe, ColonistIntent::GatherStone));
        assert!(!tool_compatible_with_intent(ToolKind::Pickaxe, ColonistIntent::GatherWood));
        assert!(tool_compatible_with_intent(ToolKind::Axe, ColonistIntent::GatherWood));
        assert!(tool_compatible_with_intent(ToolKind::Pickaxe, ColonistIntent::GatherStone));
        assert!(tool_compatible_with_intent(ToolKind::Hoe, ColonistIntent::TendFarm));
        assert!(!tool_compatible_with_intent(ToolKind::Axe, ColonistIntent::TendFarm));

        let mut w = World::new(515, 320, 180);
        w.colonists[0].equipped_tool = ToolKind::Axe;
        w.colonists[0].intent = ColonistIntent::GatherStone;
        w.step_simulation(0.02);
        assert_eq!(w.colonists[0].intent, ColonistIntent::Idle);

        w.colonists[0].equipped_tool = ToolKind::Pickaxe;
        w.colonists[0].intent = ColonistIntent::GatherWood;
        w.step_simulation(0.02);
        assert_eq!(w.colonists[0].intent, ColonistIntent::Idle);
    }

    #[test]
    fn exhausted_colonist_sleeps_and_recovers_energy() {
        let mut w = World::new(616, 320, 180);
        w.colonists[0].energy = 0.005;
        w.colonists[0].intent = ColonistIntent::GatherWood;
        w.step_simulation(0.02);
        assert_eq!(w.colonists[0].intent, ColonistIntent::Sleep);
        assert_eq!(w.colonists[0].anim, ColonistAnim::Sleep);

        for _ in 0..220 {
            w.step_simulation(0.05);
        }
        assert!(w.colonists[0].energy >= 0.99);
        assert!(matches!(
            w.colonists[0].intent,
            ColonistIntent::Idle | ColonistIntent::Wander
        ));
    }

    #[test]
    fn wood_wall_blueprint_builds_with_stored_wood_and_blocks_tile() {
        let mut w = World::new(717, 320, 180);
        let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
        assert!(w.set_storage_zone_tile(rx + 1, ry, true));
        w.spawn_floor_item(
            FloorItemKind::Wood,
            (rx + 1) as f32 * TILE_SIZE as f32 + 32.0,
            ry as f32 * TILE_SIZE as f32 + 32.0,
            6,
            true,
        );
        w.recount_storage_totals();
        assert_eq!(w.wood, 6);

        let wx = rx + 2;
        let wy = ry;
        assert!(w.set_wall_blueprint_tile(wx, wy));
        assert_eq!(w.wall_blueprints_count, 1);

        let widx = wy * w.grid_w + wx;
        w.colonists[0].intent = ColonistIntent::BuildWall;
        w.colonists[0].target_wall_tile = Some(widx);
        w.colonists[0].target_x = (wx as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[0].target_y = (wy as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[0].x = w.colonists[0].target_x - 24.0;
        w.colonists[0].y = w.colonists[0].target_y;

        for _ in 0..60 {
            w.step_simulation(0.04);
        }
        assert_eq!(w.walls[widx].state, WallState::WoodWall);
        assert_eq!(w.built_walls_count, 1);
        assert_eq!(w.wood, 6 - WOOD_WALL_COST);
        assert!(w.is_tile_blocked(wx, wy));
    }

    #[test]
    fn farm_zone_supports_potato_and_carrot_growth_and_harvest() {
        let mut w = World::new(818, 320, 180);
        let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
        assert!(w.set_farm_zone_tile(rx - 1, ry, CropKind::Potato));
        assert!(w.set_farm_zone_tile(rx - 2, ry, CropKind::Potato));
        let idx1 = ry * w.grid_w + (rx - 1);
        assert_eq!(w.count_connected_farm_cells(idx1), 2);

        assert!(w.set_farm_zone_crop(idx1, CropKind::Carrot, true));
        assert_eq!(w.farm_plots[idx1].crop, CropKind::Carrot);
        assert_eq!(w.farm_plots[ry * w.grid_w + (rx - 2)].crop, CropKind::Carrot);

        // Simular siembra y maduración hasta cosecha
        w.farm_plots[idx1].stage = CropStage::Mature;
        w.farm_plots[idx1].growth = 1.0;
        w.colonists[0].intent = ColonistIntent::TendFarm;
        w.colonists[0].target_farm_tile = Some(idx1);
        w.colonists[0].target_x = ((rx - 1) as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[0].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[0].x = w.colonists[0].target_x;
        w.colonists[0].y = w.colonists[0].target_y;

        for _ in 0..50 {
            w.step_simulation(0.05);
        }
        assert_eq!(w.colonists[0].carrying_item, Some(FloorItemKind::Carrot));
        assert_eq!(w.colonists[0].carry_amount, 3);
    }

    #[test]
    fn wall_connection_mask_joins_adjacent_trunk_walls_without_seam() {
        let mut w = World::new(919, 320, 180);
        let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
        let coords = [(rx + 1, ry), (rx + 2, ry), (rx + 2, ry + 1)];
        for &(gx, gy) in &coords {
            let idx = gy * w.grid_w + gx;
            w.tiles[idx].kind = TileKind::Earth;
            w.walls[idx].state = WallState::WoodWall;
        }
        // Esquina en L: (rx+1, ry) conecta al Este (2), (rx+2, ry) conecta Oeste+Sur (12), (rx+2, ry+1) conecta al Norte (1)
        assert_eq!(w.wall_connection_mask(rx + 1, ry, false), 2);
        assert_eq!(w.wall_connection_mask(rx + 2, ry, false), 4 | 8);
        assert_eq!(w.wall_connection_mask(rx + 2, ry + 1, false), 1);
    }

    #[test]
    fn spatial_biomes_generate_multiple_regions_and_wood_species() {
        let w = World::new_with_config(2026, 2, "Biomas".into(), 320, 180);
        let mut tile_biomes = std::collections::HashSet::new();
        for t in &w.tiles {
            if t.kind == TileKind::Earth {
                tile_biomes.insert(t.biome as u8);
            }
        }
        assert!(tile_biomes.len() >= 2);
        let mut tree_species = std::collections::HashSet::new();
        for p in &w.props {
            if p.kind == PropKind::Tree {
                tree_species.insert(p.subtype);
            }
        }
        assert!(tree_species.len() >= 2);
        assert_eq!(FloorItemKind::wood_from_tree_species(0), FloorItemKind::Wood);
        assert_eq!(FloorItemKind::wood_from_tree_species(1), FloorItemKind::WoodPine);
        assert_eq!(FloorItemKind::wood_from_tree_species(2), FloorItemKind::WoodWillow);
        assert_eq!(FloorItemKind::wood_from_tree_species(3), FloorItemKind::WoodPalm);
    }

    #[test]
    fn cut_shrub_drops_sticks_and_removes_bush() {
        let mut w = World::new(313, 320, 180);
        let shrub = w.props.iter().find(|p| p.kind == PropKind::Shrub).unwrap().clone();
        assert!(w.designate_at_world(shrub.x, shrub.y - 10.0, 3));
        assert!(w.designated_shrubs_count >= 1);

        w.colonists[0].equipped_tool = ToolKind::Axe;
        w.colonists[0].intent = ColonistIntent::CutShrub;
        w.colonists[0].target_prop_id = Some(shrub.id);
        w.colonists[0].target_x = shrub.x;
        w.colonists[0].target_y = shrub.y;
        w.colonists[0].x = shrub.x;
        w.colonists[0].y = shrub.y;

        for _ in 0..40 {
            w.step_simulation(0.05);
        }
        assert_eq!(w.colonists[0].carrying_item, Some(FloorItemKind::Sticks));
        assert_eq!(w.colonists[0].carry_amount, 3);
        assert!(!w.props.iter().any(|p| p.id == shrub.id));
    }

    #[test]
    fn colonists_stay_tethered_near_spawn_and_recover_from_stuck() {
        let mut w = World::new(414, 320, 180);
        // Si un colono está lejos de su punto inicial, al quedar ocioso o pasear vuelve cerca de su spawn
        w.colonists[0].x = w.colonists[0].home_x + 420.0;
        w.colonists[0].y = w.colonists[0].home_y;
        w.colonists[0].intent = ColonistIntent::Idle;
        w.colonists[0].idle_timer = 0.8;
        w.step_simulation(0.05);
        assert_eq!(w.colonists[0].intent, ColonistIntent::Wander);
        let target_dist = (w.colonists[0].target_x - w.colonists[0].home_x).hypot(w.colonists[0].target_y - w.colonists[0].home_y);
        assert!(target_dist <= COLONIST_HOME_LEASH_RADIUS);

        // Si un colono queda bloqueado sin avanzar, stuck_timer libera su reserva y evita congelamiento
        let item_id = w.spawn_floor_item(FloorItemKind::Sticks, w.refuge_x + 180.0, w.refuge_y, 2, false);
        w.floor_items.last_mut().unwrap().reserved_by = Some(w.colonists[1].id);
        w.colonists[1].intent = ColonistIntent::PickupItem;
        w.colonists[1].target_item_id = Some(item_id);
        w.colonists[1].target_x = w.colonists[1].x + 200.0;
        w.colonists[1].target_y = w.colonists[1].y;
        w.colonists[1].last_dist_to_target = 200.0;
        w.colonists[1].stuck_timer = 2.25;
        w.step_simulation(0.05);
        assert_eq!(w.colonists[1].intent, ColonistIntent::Idle);
        assert_eq!(w.floor_items.iter().find(|i| i.id == item_id).unwrap().reserved_by, None);
    }

    #[test]
    fn newly_built_wall_ejects_overlapping_colonist_and_bfs_routes_around_l_wall() {
        let mut w = World::new(515, 320, 180);
        let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;

        // Preparar tierra firme alrededor del refugio y construir muro en L
        for gy in (ry - 2)..=(ry + 2) {
            for gx in (rx - 2)..=(rx + 3) {
                let idx = gy * w.grid_w + gx;
                w.tiles[idx].kind = TileKind::Earth;
                w.walls[idx].state = WallState::None;
            }
        }
        w.set_storage_zone_tile(rx - 1, ry, true);
        w.spawn_floor_item(
            FloorItemKind::Wood,
            (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
            ry as f32 * TILE_SIZE as f32 + 32.0,
            6,
            true,
        );
        w.recount_storage_totals();

        // Colocar plano de muro justo encima de donde está parado el colono 0 y terminarlo
        let bx = rx + 1;
        let by = ry;
        let bidx = by * w.grid_w + bx;
        assert!(w.set_wall_blueprint_tile(bx, by));
        w.colonists[0].intent = ColonistIntent::BuildWall;
        w.colonists[0].target_wall_tile = Some(bidx);
        w.colonists[0].target_x = (bx as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[0].target_y = (by as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[0].x = w.colonists[0].target_x;
        w.colonists[0].y = w.colonists[0].target_y;

        for _ in 0..45 {
            w.step_simulation(0.05);
        }
        assert_eq!(w.walls[bidx].state, WallState::WoodWall);
        // El colono no puede quedar atrapado dentro de la loseta de pared construida
        let cgx = (w.colonists[0].x / TILE_SIZE as f32).floor() as usize;
        let cgy = (w.colonists[0].y / TILE_SIZE as f32).floor() as usize;
        assert!(cgx != bx || cgy != by);

        // Levantar barrera vertical de 3 losetas entre colono 1 y su destino y comprobar rodeo por BFS sin atasco
        for wy in (ry - 1)..=(ry + 1) {
            let idx = wy * w.grid_w + (rx + 1);
            w.walls[idx].state = WallState::WoodWall;
        }
        w.colonists[1].x = (rx as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[1].y = (ry as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[1].intent = ColonistIntent::Wander;
        w.colonists[1].target_x = ((rx + 2) as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[1].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
        w.colonists[1].wp_refresh_timer = 0.0;
        let wp = w.next_land_step(
            w.colonists[1].x,
            w.colonists[1].y,
            w.colonists[1].target_x,
            w.colonists[1].target_y,
        );
        // El primer paso de BFS debe rodear el muro en Y en lugar de atravesar (rx+1, ry)
        let wp_gx = (wp.0 / TILE_SIZE as f32).floor() as usize;
        assert_ne!(wp_gx, rx + 1);
    }
}

