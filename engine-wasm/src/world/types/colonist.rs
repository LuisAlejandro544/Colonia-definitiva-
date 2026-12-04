// world/types/colonist.rs — Profesiones, atributos reales (Fuerza, Velocidad, Destreza, Resistencia, Carisma),
// intenciones autónomas, compatibilidad de herramientas y estado de cada colono.

use crate::pixel_art::{generate_colonist_frame, ColonistAnim, ColonistAppearance, Sprite, ToolKind};

use super::items::FloorItemKind;
use super::MAX_COLONIST_PROFESSIONS;

/// Profesiones entrenables por experiencia (hasta 5 simultáneas por colono).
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

/// Intención o tarea actual asignada por la VM Lua 5.5.1 o la simulación.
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
    DrinkWater = 19,
    SupplyBuild = 20,
    SupplyBench = 21,
}

impl ColonistIntent {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Wander,
            2 => Self::GatherWood,
            3 => Self::GatherStone,
            4 => Self::GatherFood,
            5 => Self::EquipTool,
            6 => Self::PickupItem,
            7 => Self::HaulToStorage,
            8 => Self::Rest,
            9 => Self::Sleep,
            10 => Self::BuildWall,
            11 => Self::TendFarm,
            12 => Self::CutShrub,
            13 => Self::BuildFloor,
            14 => Self::BuildBench,
            15 => Self::CraftCarpenter,
            16 => Self::RelayOrder,
            17 => Self::BuildStructure,
            18 => Self::PlantTree,
            19 => Self::DrinkWater,
            20 => Self::SupplyBuild,
            21 => Self::SupplyBench,
            _ => Self::Idle,
        }
    }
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

/// Entidad completa de un colono autónomo.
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
    pub hydration: f32, // 1.0 = hidratado, 0.0 = sed extrema
    /// Cache perezosa de 96 frames (6 animaciones x 4 direcciones x 4 frames); se sintetiza bajo demanda
    pub(in crate::world) frames: Vec<Option<Sprite>>,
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
