// world/types/structures.rs — Tipos de props naturales, muros, puertas, suelos,
// estructuras de mampostería, cultivos agrícolas, brotes forestales y partículas.

use super::items::FloorItemKind;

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
    pub delivered_materials: i32,
    pub delivered_door: bool,
    pub reserved_by: Option<u32>,
}

impl Default for WallCell {
    fn default() -> Self {
        Self {
            state: WallState::None,
            progress: 0.0,
            durability: 0,
            max_durability: 0,
            delivered_materials: 0,
            delivered_door: false,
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

    /// Materiales totales requeridos para levantar este plano de pared o puerta.
    pub fn required_materials(self) -> i32 {
        match self.state {
            WallState::WoodBlueprint => super::WOOD_WALL_COST,
            WallState::DoorBlueprint => super::WOOD_DOOR_PLANK_COST,
            _ => 0,
        }
    }

    /// Indica si ya se depositaron en obra todos los materiales necesarios.
    pub fn is_material_ready(self) -> bool {
        match self.state {
            WallState::WoodBlueprint => self.delivered_materials >= super::WOOD_WALL_COST,
            WallState::DoorBlueprint => {
                self.delivered_door || self.delivered_materials >= super::WOOD_DOOR_PLANK_COST
            }
            _ => false,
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
    pub delivered_materials: i32,
    pub reserved_by: Option<u32>,
}

impl Default for FloorCell {
    fn default() -> Self {
        Self {
            state: FloorState::None,
            progress: 0.0,
            durability: 0,
            max_durability: 0,
            delivered_materials: 0,
            reserved_by: None,
        }
    }
}

impl FloorCell {
    pub fn required_materials(self) -> i32 {
        if self.state == FloorState::WoodPlankBlueprint {
            super::PLANK_FLOOR_COST
        } else {
            0
        }
    }

    pub fn is_material_ready(self) -> bool {
        self.state == FloorState::WoodPlankBlueprint
            && self.delivered_materials >= super::PLANK_FLOOR_COST
    }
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
    pub delivered_materials: i32,
    pub reserved_by: Option<u32>,
}

impl Default for StructureCell {
    fn default() -> Self {
        Self {
            state: StructureState::None,
            progress: 0.0,
            durability: 0,
            max_durability: 0,
            delivered_materials: 0,
            reserved_by: None,
        }
    }
}

impl StructureCell {
    pub fn required_materials(self) -> i32 {
        match self.state {
            StructureState::FurnaceBlueprint | StructureState::StatueBlueprint => 1,
            _ => 0,
        }
    }

    pub fn is_material_ready(self) -> bool {
        matches!(
            self.state,
            StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
        ) && self.delivered_materials >= 1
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

/// Tipo de cultivo agrícola sembrable en parcelas.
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

/// Etapa fenológica de una parcela de cultivo.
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

/// Estado de una loseta cultivable.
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

/// Partícula visual efímera (chispas, virutas, destellos de nivel, Zzz).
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
