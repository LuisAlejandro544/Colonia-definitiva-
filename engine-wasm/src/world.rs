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

#[derive(Clone, Copy)]
pub struct TileCell {
    pub kind: TileKind,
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

/// Tipos de objetos físicos tirados en el suelo o depositados en zonas de almacenamiento.
/// Sus códigos 0..=7 coinciden directamente con `carry_kind` en `pixel_art::generate_colonist_frame`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorItemKind {
    Wood = 0,
    Stone = 1,
    Berries = 2,
    Shovel = 3,  // Pala
    Pickaxe = 4, // Pico
    Sword = 5,   // Espada
    Axe = 6,     // Hacha
    Hoe = 7,     // Azada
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
            _ => FloorItemKind::Hoe,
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
            FloorItemKind::Wood => "Madera",
            FloorItemKind::Stone => "Piedra",
            FloorItemKind::Berries => "Bayas",
            FloorItemKind::Shovel => "Pala",
            FloorItemKind::Pickaxe => "Pico",
            FloorItemKind::Sword => "Espada",
            FloorItemKind::Axe => "Hacha",
            FloorItemKind::Hoe => "Azada",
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
    pub vx: f32,
    pub vy: f32,
    pub facing: u8,
    pub anim: ColonistAnim,
    pub anim_time: f32,
    pub intent: ColonistIntent,
    pub target_prop_id: Option<u32>,
    pub target_item_id: Option<u32>,
    pub target_x: f32,
    pub target_y: f32,
    pub work_progress: f32,
    pub equipped_tool: ToolKind,
    pub carrying_item: Option<FloorItemKind>,
    pub carry_amount: i32,
    pub energy: f32,
    /// Cache de 80 frames (5 animaciones x 4 direcciones x 4 frames) para la herramienta y carga actuales
    frames: Vec<Sprite>,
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

    /// Regenera la caché de 80 sprites 48x48 únicamente cuando cambia la herramienta equipada o el objeto cargado
    pub fn rebuild_sprite_cache(&mut self) {
        self.frames.clear();
        let carry_code = self.carrying_item.map_or(0u8, |k| k as u8);
        let anims = [
            ColonistAnim::Idle,
            ColonistAnim::Walk,
            ColonistAnim::Work,
            ColonistAnim::Carry,
            ColonistAnim::Swim,
        ];
        for &anim in &anims {
            for facing in 0..4u8 {
                for frame in 0..4usize {
                    self.frames.push(generate_colonist_frame(
                        &self.appearance,
                        anim,
                        frame,
                        facing,
                        carry_code,
                        self.equipped_tool,
                    ));
                }
            }
        }
    }

    pub fn current_sprite(&self) -> &Sprite {
        let a = self.anim as usize;
        let f = (self.anim_time as usize) % 4;
        let dir = (self.facing as usize) % 4;
        let idx = (a * 16) + (dir * 4) + f;
        &self.frames[idx]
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
    pub stone: i32,
    pub food: i32,
    pub loose_items_count: i32,
    pub stored_items_count: i32,
    pub storage_cells_count: i32,
    pub designated_trees_count: i32,
    pub designated_ores_count: i32,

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

    pub framebuffer: Vec<u8>,
    pub fb_w: usize,
    pub fb_h: usize,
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
            stone: 0,
            food: 0,
            loose_items_count: 0,
            stored_items_count: 0,
            storage_cells_count: 0,
            designated_trees_count: 0,
            designated_ores_count: 0,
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
            framebuffer: vec![0; fb_w.max(1) * fb_h.max(1) * 4],
            fb_w: fb_w.max(1),
            fb_h: fb_h.max(1),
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
                    variant: 0,
                    elevation,
                    moisture,
                });
            }
        }

        // 2. Elegir claro habitable orgánico para el Refugio (no siempre en el centro exacto)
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
        if self.tiles[ry_tile * gw + rx_tile].kind == TileKind::Sea {
            // Buscar la loseta de tierra firme más cercana si el punto cayó en agua
            let mut best_d = i32::MAX;
            for gy in 4..(gh - 4) {
                for gx in 4..(gw - 4) {
                    if self.tiles[gy * gw + gx].kind == TileKind::Earth {
                        let d = (gx as i32 - rx_base as i32).pow(2) + (gy as i32 - ry_base as i32).pow(2);
                        if d < best_d {
                            best_d = d;
                            rx_tile = gx;
                            ry_tile = gy;
                        }
                    }
                }
            }
        }

        for dy in -3i32..=3 {
            for dx in -3i32..=3 {
                let tx = (rx_tile as i32 + dx).clamp(1, gw as i32 - 2) as usize;
                let ty = (ry_tile as i32 + dy).clamp(1, gh as i32 - 2) as usize;
                let dist2 = (dx * dx + dy * dy) as f32;
                let jitter = (fbm_2d(tx as f32 * 0.65, ty as f32 * 0.65, seed + 713, 2) - 0.5) * 3.2;
                if dist2 <= 2.1 || dist2 <= 6.6 + jitter {
                    let idx = ty * gw + tx;
                    self.tiles[idx].kind = TileKind::Earth;
                    self.tiles[idx].elevation = (self.sea_level + 0.16).clamp(0.45, 0.56);
                    self.tiles[idx].moisture = (0.50 + moisture_bias * 0.5).clamp(0.25, 0.78);
                }
            }
        }
        self.refuge_x = (rx_tile as f32 + 0.5) * TILE_SIZE as f32;
        self.refuge_y = (ry_tile as f32 + 0.5) * TILE_SIZE as f32;

        // 2b. Subtexturas coherentes por bioma (Césped completo, Musgo, Lodo húmedo, Arcilla y Bajío/Mar profundo)
        for gy in 0..gh {
            for gx in 0..gw {
                let near_sea = self.is_near_sea(gx, gy);
                let near_land = self.is_near_land(gx, gy);
                let idx = gy * gw + gx;
                let cell = self.tiles[idx];
                self.tiles[idx].variant = match cell.kind {
                    TileKind::Sea => {
                        if near_land {
                            1
                        } else {
                            0
                        }
                    }
                    TileKind::Earth => {
                        if near_sea || (cell.moisture > 0.64 && cell.elevation < self.sea_level + 0.18) {
                            2 // Lodo húmedo
                        } else if cell.moisture < 0.40 || (self.biome == BiomeArchetype::AridPlateau && cell.moisture < 0.56) {
                            3 // Tierra seca / arcilla
                        } else if cell.moisture > 0.48 {
                            0 // Césped completo
                        } else {
                            1 // Tierra con musgo
                        }
                    }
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
                    if r < tree_chance {
                        let species = if near_sea {
                            3
                        } else if cell.moisture > 0.56 {
                            2
                        } else if cell.elevation > 0.53 {
                            1
                        } else {
                            0
                        };
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::Tree,
                            subtype: species,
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
                    } else if r < tree_chance + ore_on_earth_chance + 0.12 {
                        let shrub_species = if near_sea {
                            2
                        } else if rng.next_f32() < 0.62 {
                            0
                        } else {
                            1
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
                            0 => FloorItemKind::Wood,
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
            1 => 5,
            2 => 8,
            _ => 12,
        };
        let mut placed = 0;
        let mut attempts = 0;
        while placed < extra_tools && attempts < 140 {
            attempts += 1;
            let gx = rng.range_i32(3, (gw - 3) as i32) as usize;
            let gy = rng.range_i32(3, (gh - 3) as i32) as usize;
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

            let mut col = Colonist {
                id: (i + 1) as u32,
                name: names[i % names.len()].to_string(),
                role: primary.label_es().to_string(),
                professions: profs,
                appearance: ColonistAppearance::from_seed(cseed),
                x: sx,
                y: sy,
                vx: 0.0,
                vy: 0.0,
                facing: (i % 4) as u8,
                anim: ColonistAnim::Idle,
                anim_time: i as f32 * 0.7,
                intent: ColonistIntent::Idle,
                target_prop_id: None,
                target_item_id: None,
                target_x: sx,
                target_y: sy,
                work_progress: 0.0,
                equipped_tool: ToolKind::None,
                carrying_item: None,
                carry_amount: 0,
                energy: 1.0,
                frames: Vec::new(),
            };
            col.rebuild_sprite_cache();
            self.colonists.push(col);
        }

        self.cam_x = self.refuge_x;
        self.cam_y = self.refuge_y;
        // Sin colono seleccionado por defecto hasta que el jugador haga clic en uno
        self.selected_colonist_id = None;
        self.selected_prop_id = None;
        self.selected_item_id = None;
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

    /// Marca o borra una celda como zona de almacenamiento (solo sobre Tierra o Piedra)
    pub fn set_storage_zone_tile(&mut self, gx: usize, gy: usize, active: bool) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if active && self.tiles[idx].kind == TileKind::Sea {
            return false;
        }
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
        if active && gx == rx_tile && gy == ry_tile {
            return false;
        }
        self.storage_zones[idx] = active;
        self.recount_storage_totals();
        true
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
                    if self.tiles[gy * self.grid_w + gx].kind == TileKind::Sea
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

    /// Busca una posición libre dentro de alguna zona de almacenamiento para depositar un objeto del piso
    pub fn find_storage_drop_spot(&self, near_x: f32, near_y: f32) -> Option<(f32, f32)> {
        let mut candidates: Vec<(f32, f32, f32)> = Vec::new();
        for gy in 0..self.grid_h {
            for gx in 0..self.grid_w {
                if !self.storage_zones[gy * self.grid_w + gx] {
                    continue;
                }
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                // Contar cuántos objetos ya reposan en esta celda (máx. 3 por casilla para que se vea ordenado)
                let count_here = self
                    .floor_items
                    .iter()
                    .filter(|it| (it.x - wx).abs() < 26.0 && (it.y - wy).abs() < 26.0)
                    .count();
                if count_here >= 3 {
                    continue;
                }
                let off_x = match count_here {
                    0 => -12.0,
                    1 => 12.0,
                    _ => 0.0,
                };
                let off_y = match count_here {
                    0 => -6.0,
                    1 => -6.0,
                    _ => 10.0,
                };
                let dx = wx + off_x - near_x;
                let dy = wy + off_y - near_y;
                candidates.push((dx * dx + dy * dy, wx + off_x, wy + off_y));
            }
        }
        candidates.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        candidates.first().map(|&(_, x, y)| (x, y))
    }

    /// Marca o elimina designaciones de tala (mode=1) o minado de menas (mode=2), o desmarca (mode=0)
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
        let mut wood = 0;
        let mut stone = 0;
        let mut food = 0;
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
                    FloorItemKind::Wood => wood += item.amount,
                    FloorItemKind::Stone => stone += item.amount,
                    FloorItemKind::Berries => food += item.amount,
                    _ => {}
                }
            } else {
                loose += 1;
            }
        }

        self.wood = wood;
        self.stone = stone;
        self.food = food;
        self.loose_items_count = loose;
        self.stored_items_count = stored;
        self.storage_cells_count = self.storage_zones.iter().filter(|&&v| v).count() as i32;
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

    /// Calcula el siguiente punto intermedio evitando entrar al mar si existe ruta terrestre (BFS acotado).
    fn next_land_step(&self, sx: f32, sy: f32, tx: f32, ty: f32) -> (f32, f32) {
        let gw = self.grid_w as i32;
        let gh = self.grid_h as i32;
        let sgx = ((sx / TILE_SIZE as f32).floor() as i32).clamp(0, gw - 1);
        let sgy = ((sy / TILE_SIZE as f32).floor() as i32).clamp(0, gh - 1);
        let tgx = ((tx / TILE_SIZE as f32).floor() as i32).clamp(0, gw - 1);
        let tgy = ((ty / TILE_SIZE as f32).floor() as i32).clamp(0, gh - 1);

        if sgx == tgx && sgy == tgy {
            return (tx, ty);
        }

        // Comprobar rápidamente si el segmento en línea recta toca agua; si no, caminar directo
        let steps = ((tx - sx).abs().max((ty - sy).abs()) / 32.0).ceil().clamp(1.0, 24.0) as i32;
        let mut hits_sea = false;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            if self.tile_at_world(sx + (tx - sx) * t, sy + (ty - sy) * t) == TileKind::Sea {
                hits_sea = true;
                break;
            }
        }
        if !hits_sea {
            return (tx, ty);
        }

        // BFS ligero hasta 400 nodos para rodear costas marinas sin bloquear el hilo
        let total = self.grid_w * self.grid_h;
        let mut parent = vec![-1i32; total];
        let start_idx = (sgy as usize * self.grid_w + sgx as usize) as i32;
        let goal_idx = (tgy as usize * self.grid_w + tgx as usize) as i32;
        parent[start_idx as usize] = start_idx;

        let mut q = VecDeque::new();
        q.push_back(start_idx);
        let mut found = false;
        let mut expanded = 0;

        while let Some(cur) = q.pop_front() {
            if cur == goal_idx {
                found = true;
                break;
            }
            expanded += 1;
            if expanded > 450 {
                break;
            }
            let cx = cur % gw;
            let cy = cur / gw;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= gw || ny >= gh {
                    continue;
                }
                let nidx = ny * gw + nx;
                if parent[nidx as usize] != -1 {
                    continue;
                }
                if self.tiles[nidx as usize].kind == TileKind::Sea && nidx != goal_idx {
                    continue;
                }
                parent[nidx as usize] = cur;
                q.push_back(nidx);
            }
        }

        if !found {
            return (tx, ty);
        }

        let mut step = goal_idx;
        while parent[step as usize] != start_idx && parent[step as usize] != step {
            step = parent[step as usize];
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

        // Precalcular puntos de paso sin cruzar agua y recolecciones/objetos
        let waypoints: Vec<(f32, f32)> = self
            .colonists
            .iter()
            .map(|c| self.next_land_step(c.x, c.y, c.target_x, c.target_y))
            .collect();

        let mut drop_events: Vec<(FloorItemKind, f32, f32, i32, bool)> = Vec::new();
        let mut remove_item_ids: Vec<u32> = Vec::new();
        let mut harvest_prop_ids: Vec<(u32, u8, f32, f32)> = Vec::new();
        let mut levelup_fx: Vec<(f32, f32)> = Vec::new();
        let mut changed_storage = false;

        // Consultar qué props siguen designados y activos antes del bucle mutable sobre colonos
        let active_designated_props: Vec<(u32, bool, i32)> = self
            .props
            .iter()
            .map(|p| (p.id, p.designated, p.amount))
            .collect();
        let is_prop_ready = |pid: u32, require_designated: bool| -> bool {
            active_designated_props
                .iter()
                .find(|&&(id, _, _)| id == pid)
                .map_or(false, |&(_, des, amt)| amt > 0 && (!require_designated || des))
        };

        for (ci, col) in self.colonists.iter_mut().enumerate() {
            let gx = (col.x / TILE_SIZE as f32).floor() as i32;
            let gy = (col.y / TILE_SIZE as f32).floor() as i32;
            let cell_kind = if gx >= 0
                && gy >= 0
                && (gx as usize) < self.grid_w
                && (gy as usize) < self.grid_h
            {
                self.tiles[gy as usize * self.grid_w + gx as usize]
            } else {
                TileCell {
                    kind: TileKind::Sea,
                    variant: 0,
                    elevation: 0.0,
                    moisture: 0.0,
                }
            };
            let in_sea = cell_kind.kind == TileKind::Sea;
            let on_mud = cell_kind.kind == TileKind::Earth && cell_kind.variant == 2;

            if col.intent == ColonistIntent::Idle || col.intent == ColonistIntent::Rest {
                col.vx = 0.0;
                col.vy = 0.0;
                col.anim = if in_sea {
                    ColonistAnim::Swim
                } else {
                    ColonistAnim::Idle
                };
                col.anim_time += dt * 3.0;
                col.energy = (col.energy + dt * 0.09).min(1.0);
                continue;
            }

            // Si la tala o minado perdió su designación o se agotó la mena/árbol, volver a reposo tranquilo
            if matches!(col.intent, ColonistIntent::GatherWood | ColonistIntent::GatherStone) {
                if let Some(pid) = col.target_prop_id {
                    if !is_prop_ready(pid, true) {
                        col.target_prop_id = None;
                        col.work_progress = 0.0;
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                        continue;
                    }
                }
            }

            let dx_final = col.target_x - col.x;
            let dy_final = col.target_y - col.y;
            let dist_final = (dx_final * dx_final + dy_final * dy_final).sqrt();

            // 1. Dejando objeto llevado en las manos dentro de la zona de almacenamiento
            if col.intent == ColonistIntent::HaulToStorage && col.carrying_item.is_some() {
                if dist_final < 16.0 {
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
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    col.rebuild_sprite_cache();
                } else {
                    let (wx, wy) = waypoints[ci];
                    let dx = wx - col.x;
                    let dy = wy - col.y;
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
                    col.x = (col.x + col.vx * dt).clamp(64.0, max_w_px);
                    col.y = (col.y + col.vy * dt).clamp(64.0, max_h_px);
                    col.facing = vector_to_facing(col.vx, col.vy);
                    col.anim = if in_sea {
                        ColonistAnim::Swim
                    } else {
                        ColonistAnim::Carry
                    };
                    col.anim_time += dt * 7.5;
                }
                continue;
            }

            // 2. Acercarse al objetivo (herramienta del piso, objeto del piso, árbol/mena designada o paseo tranquilo)
            let reach_dist = match col.intent {
                ColonistIntent::EquipTool | ColonistIntent::PickupItem => 18.0,
                ColonistIntent::GatherWood | ColonistIntent::GatherStone | ColonistIntent::GatherFood => 26.0,
                _ => 12.0,
            };

            if dist_final > reach_dist {
                let (wx, wy) = waypoints[ci];
                let dx = wx - col.x;
                let dy = wy - col.y;
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                let base_speed = if col.intent == ColonistIntent::Wander {
                    38.0 // Paseo tranquilo por la colonia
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
                col.x = (col.x + col.vx * dt).clamp(64.0, max_w_px);
                col.y = (col.y + col.vy * dt).clamp(64.0, max_h_px);
                col.facing = vector_to_facing(col.vx, col.vy);
                col.anim = if in_sea {
                    ColonistAnim::Swim
                } else if col.carrying_item.is_some() {
                    ColonistAnim::Carry
                } else {
                    ColonistAnim::Walk
                };
                col.anim_time += dt * if col.intent == ColonistIntent::Wander { 4.8 } else { 7.0 };
                if col.intent != ColonistIntent::Wander {
                    col.energy = (col.energy - dt * 0.012).max(0.1);
                }
                continue;
            }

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

                    if col.work_progress >= 1.8 {
                        col.work_progress = 0.0;
                        let item_kind = match col.intent {
                            ColonistIntent::GatherWood => FloorItemKind::Wood,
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
                            harvest_prop_ids.push((pid, item_kind as u8, col.x, col.y));
                        }
                        col.target_prop_id = None;
                        col.intent = ColonistIntent::Idle;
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

        // Aplicar bajas de ítems recogidos del piso y creación de ítems depositados
        if !remove_item_ids.is_empty() {
            self.floor_items.retain(|it| !remove_item_ids.contains(&it.id));
        }
        for (kind, ix, iy, amt, stored) in drop_events {
            self.spawn_floor_item(kind, ix, iy, amt, stored);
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

        // Partículas de cosecha y desgaste real de árboles/menas designadas
        let mut props_depleted = false;
        for (pid, kind, px, py) in harvest_prop_ids {
            let col_p = match kind {
                0 => rgba(152, 108, 68, 255),
                1 => rgba(164, 174, 178, 255),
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
                prop.amount -= 1;
                if prop.amount <= 0 {
                    prop.designated = false;
                    props_depleted = true;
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

        // 1. Renderizar losetas de 64x64 (Mar calmo, 4 tipos de Tierra, Piedra) + Zonas de almacenamiento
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

                // Zona de Almacenamiento estilo RimWorld (borde ámbar discontinuo + tinte suave en el suelo)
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
            }
        }

        // 2. Ordenación por Y (Depth Sort Vista Centinela: props, objetos en el piso y colonos humanos)
        enum DrawItem {
            Prop(usize),
            FloorItem(usize),
            Colonist(usize),
        }
        let mut draw_list: Vec<(f32, DrawItem)> = Vec::with_capacity(192);
        for (idx, prop) in self.props.iter().enumerate() {
            if prop.x >= view_l - 80.0 && prop.x <= view_r + 80.0 && prop.y >= view_t - 80.0 && prop.y <= view_b + 80.0 {
                draw_list.push((prop.y, DrawItem::Prop(idx)));
            }
        }
        for (idx, item) in self.floor_items.iter().enumerate() {
            if item.x >= view_l - 64.0 && item.x <= view_r + 64.0 && item.y >= view_t - 64.0 && item.y <= view_b + 64.0 {
                draw_list.push((item.y, DrawItem::FloorItem(idx)));
            }
        }
        for (idx, col) in self.colonists.iter().enumerate() {
            if col.x >= view_l - 64.0 && col.x <= view_r + 64.0 && col.y >= view_t - 64.0 && col.y <= view_b + 64.0 {
                draw_list.push((col.y, DrawItem::Colonist(idx)));
            }
        }
        draw_list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        // 3. Dibujar todos los sprites en orden de profundidad
        for (_, item) in draw_list {
            match item {
                DrawItem::Prop(idx) => {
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

                    // Marcador visual estilo RimWorld cuando el jugador designa talar o minar
                    if prop.designated {
                        let mark_col = if prop.kind == PropKind::Tree {
                            rgba(242, 162, 64, 240)
                        } else {
                            rgba(112, 212, 238, 240)
                        };
                        let bx = prop.x - 16.0;
                        let by = prop.y - 30.0;
                        // Esquinas de designación + indicador superior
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
                DrawItem::FloorItem(idx) => {
                    let item = &self.floor_items[idx];
                    let sp = match item.kind {
                        FloorItemKind::Wood => &self.atlas.resources[0],
                        FloorItemKind::Stone => &self.atlas.resources[1],
                        FloorItemKind::Berries => &self.atlas.resources[2],
                        FloorItemKind::Shovel => &self.atlas.tools[0],
                        FloorItemKind::Pickaxe => &self.atlas.tools[1],
                        FloorItemKind::Sword => &self.atlas.tools[2],
                        FloorItemKind::Axe => &self.atlas.tools[3],
                        FloorItemKind::Hoe => &self.atlas.tools[4],
                    };
                    let ox = item.x - 24.0;
                    let oy = item.y - 36.0;
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);
                    if self.selected_item_id == Some(item.id) {
                        draw_selection_ring(&mut self.framebuffer, w, h, item.x, item.y, 13.0, rgba(235, 192, 88, 240), view_l, view_t, zoom);
                    }
                }
                DrawItem::Colonist(idx) => {
                    let col = &self.colonists[idx];
                    if self.selected_colonist_id == Some(col.id) {
                        draw_selection_ring(&mut self.framebuffer, w, h, col.x, col.y + 2.0, 14.0, rgba(132, 224, 152, 245), view_l, view_t, zoom);
                    }
                    let sp = col.current_sprite();
                    let ox = col.x - 24.0;
                    let oy = col.y - 40.0;
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);
                    if col.anim == ColonistAnim::Work && col.work_progress > 0.02 {
                        let pct = (col.work_progress / 1.8).clamp(0.0, 1.0);
                        fill_world_rect(&mut self.framebuffer, w, h, col.x - 9.0, col.y - 43.0, 18.0, 3.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, col.x - 8.0, col.y - 42.0, 16.0 * pct, 1.5, rgba(229, 184, 105, 255), view_l, view_t, zoom);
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

        // 5. Luz atmosférica sutil de atardecer / alba
        let dusk = ((self.time_of_day - 0.5).abs() * 2.0).clamp(0.0, 1.0);
        if dusk > 0.55 {
            let tint = ((dusk - 0.55) * 0.45).clamp(0.0, 0.22);
            let inv = 1.0 - tint;
            for px in self.framebuffer.chunks_exact_mut(4) {
                px[0] = (px[0] as f32 * (inv + tint * 0.65)) as u8;
                px[1] = (px[1] as f32 * (inv + tint * 0.72)) as u8;
                px[2] = (px[2] as f32 * (inv + tint * 1.10)).min(255.0) as u8;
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

    for py in cy0..cy1 {
        let world_y = (py as f32 + 0.5) * inv_zoom + view_t;
        let src_y = (world_y - wy).floor() as i32;
        if src_y < 0 || src_y >= sp.h as i32 {
            continue;
        }
        let dst_row = (py as usize) * fb_w;
        let src_row = (src_y as usize) * sp.w;

        for px in cx0..cx1 {
            let world_x = (px as f32 + 0.5) * inv_zoom + view_l;
            let src_x = (world_x - wx).floor() as i32;
            if src_x < 0 || src_x >= sp.w as i32 {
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
}
