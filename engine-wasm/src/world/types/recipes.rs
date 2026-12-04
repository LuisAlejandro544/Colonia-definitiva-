// world/types/recipes.rs — Tipos de talleres artesanales (Carpintero y Cantero)
// y definición de recetas de fabricación con costes, salidas y tiempos de trabajo.

use super::items::FloorItemKind;

/// Tipo de taller artesanal colocable en el mapa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BenchKind {
    Carpenter = 0, // Mesa del Carpintero (madera -> tablones, vasos, cubos, puertas, barriles)
    Mason = 1,     // Mesa de Cantero (piedra -> ladrillos, hornos, estatuas)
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

    /// Devuelve el ítem representativo requerido como materia prima para esta receta.
    pub fn ingredient_kind(self) -> FloorItemKind {
        match self {
            CraftRecipe::Planks => FloorItemKind::Wood,
            CraftRecipe::StoneBricks => FloorItemKind::Stone,
            CraftRecipe::Furnace | CraftRecipe::Statue => FloorItemKind::StoneBrick,
            _ => FloorItemKind::Plank,
        }
    }

    /// Comprueba si un ítem físico del suelo sirve como ingrediente para esta receta.
    pub fn matches_ingredient(self, kind: FloorItemKind) -> bool {
        match self {
            CraftRecipe::Planks => kind.is_wood(),
            CraftRecipe::StoneBricks => kind == FloorItemKind::Stone,
            CraftRecipe::Furnace | CraftRecipe::Statue => kind == FloorItemKind::StoneBrick,
            _ => kind.is_plank(),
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

/// Mesa de trabajo colocable (Carpintero o Cantero) con orientación rotacional y acopio físico de insumos.
#[derive(Clone, Debug)]
pub struct CarpenterBench {
    pub id: u32,
    pub kind: BenchKind,
    pub rotation: u8, // 0 = Sur (frente), 1 = Este, 2 = Norte, 3 = Oeste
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
    pub build_delivered: i32,
    pub craft_input_stock: i32,
    pub craft_input_kind: Option<FloorItemKind>,
    pub reserved_by: Option<u32>,
}

impl CarpenterBench {
    /// Cantidad total de materiales necesarios para construir una mesa según su tipo.
    pub fn build_required_for(kind: BenchKind) -> i32 {
        match kind {
            BenchKind::Carpenter => super::WOOD_BENCH_COST,
            BenchKind::Mason => super::MASON_BENCH_STONE_COST,
        }
    }

    /// Cantidad total de materiales necesarios para construir esta mesa.
    pub fn build_required(&self) -> i32 {
        Self::build_required_for(self.kind)
    }

    /// Indica si esta mesa en plano ya recibió todos los materiales requeridos en obra.
    pub fn is_build_material_ready(&self) -> bool {
        self.state == BenchState::Blueprint && self.build_delivered >= self.build_required()
    }
}
