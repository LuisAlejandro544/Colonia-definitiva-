// colonyConstants.ts — Constantes y catálogos compartidos del motor Silt & Raíz.
// Agrupa tamaños de mapa, guías de bioma, costes de construcción, recetas (0..=7),
// categorías de pinceles, profesiones y criterios de elección del Líder.

export type GameScreenState = 'loading' | 'title' | 'playing' | 'paused';

export type MapSizeCode = 0 | 1 | 2 | 3;

export interface MapSizeOption {
  code: MapSizeCode;
  id: 'pequeno' | 'mediano' | 'grande' | 'coloso';
  label: string;
  tiles: number;
  description: string;
}

export const MAP_SIZE_OPTIONS: MapSizeOption[] = [
  { code: 0, id: 'pequeno', label: 'Pequeño', tiles: 32, description: '32×32 losetas · 5 colonos' },
  { code: 1, id: 'mediano', label: 'Mediano', tiles: 44, description: '44×44 losetas · 6 colonos' },
  { code: 2, id: 'grande', label: 'Grande', tiles: 64, description: '64×64 losetas · 8 colonos' },
  { code: 3, id: 'coloso', label: 'Coloso', tiles: 88, description: '88×88 losetas · 10 colonos' },
];

export const RANDOM_COLONY_NAMES: string[] = [
  'Valleverde',
  'Puerto Musgo',
  'Risco Alto',
  'Estuario Sur',
  'Ciénaga Clara',
  'Bahía Raíz',
  'Loma Serena',
  'Paso del Limo',
];

export type CropKindCode = 0 | 1;

export interface CropOption {
  code: CropKindCode;
  label: string;
  color: string;
}

export const CROP_OPTIONS: CropOption[] = [
  { code: 0, label: 'Papas', color: '#8bc27a' },
  { code: 1, label: 'Zanahorias', color: '#e59246' },
];

export const WOOD_WALL_COST = 3;
export const WOOD_BENCH_COST = 6;
export const MASON_BENCH_STONE_COST = 5;
export const PLANK_FLOOR_COST = 2;
export const WOOD_DOOR_PLANK_COST = 3;
export const FURNACE_BRICK_COST = 4;
export const FURNACE_COAL_COST = 0;
export const STATUE_BRICK_COST = 5;

export const MIN_CAMERA_ZOOM = 0.65;
export const MAX_CAMERA_ZOOM = 2.2;

export type BiomeGuideCode = 0 | 1 | 2 | 3 | 4 | 5 | 6;

export interface BiomeGuideOption {
  code: BiomeGuideCode;
  id: 'auto' | 'llanuras' | 'cordillera' | 'archipielago' | 'peninsula' | 'cuenca' | 'meseta';
  label: string;
  description: string;
}

export const BIOME_GUIDE_OPTIONS: BiomeGuideOption[] = [
  { code: 0, id: 'auto', label: 'Aleatorio', description: 'La semilla decide el terreno' },
  { code: 1, id: 'llanuras', label: 'Llanuras', description: 'Continente templado con lagos' },
  { code: 2, id: 'cordillera', label: 'Cordillera', description: 'Relieve alto rico en piedra y carbón' },
  { code: 3, id: 'archipielago', label: 'Archipiélago', description: 'Islas, costas y canales marinos' },
  { code: 4, id: 'peninsula', label: 'Península', description: 'Costa abierta y bahías interiores' },
  { code: 5, id: 'cuenca', label: 'Humedal', description: 'Cuenca verde con varios lagos' },
  { code: 6, id: 'meseta', label: 'Meseta Árida', description: 'Suelos secos y oasis puntuales' },
];

export type BenchKindCode = 0 | 1;

export type CraftRecipeCode = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7;

export type RecipeIngredientKind = 'wood' | 'plank' | 'stone' | 'brick';

export interface CraftRecipeOption {
  code: CraftRecipeCode;
  benchKind: BenchKindCode;
  label: string;
  shortLabel: string;
  usesRawWood: boolean;
  ingredientKind: RecipeIngredientKind;
  costQty: number;
  coalCost: number;
  costLabel: string;
  outputLabel: string;
  effectTip: string;
}

export const CARPENTER_RECIPES: CraftRecipeOption[] = [
  {
    code: 0,
    benchKind: 0,
    label: 'Tablones de madera',
    shortLabel: 'Tablones',
    usesRawWood: true,
    ingredientKind: 'wood',
    costQty: 2,
    coalCost: 0,
    costLabel: '2 Madera',
    outputLabel: '4 Tablones',
    effectTip: 'Material base para suelos, puertas y utensilios',
  },
  {
    code: 1,
    benchKind: 0,
    label: 'Vasos de madera',
    shortLabel: 'Vasos',
    usesRawWood: false,
    ingredientKind: 'plank',
    costQty: 1,
    coalCost: 0,
    costLabel: '1 Tablón',
    outputLabel: '2 Vasos',
    effectTip: 'Mejora el descanso y recuperación al dormir (+energía)',
  },
  {
    code: 2,
    benchKind: 0,
    label: 'Cubo de riego',
    shortLabel: 'Cubos',
    usesRawWood: false,
    ingredientKind: 'plank',
    costQty: 2,
    coalCost: 0,
    costLabel: '2 Tablones',
    outputLabel: '1 Cubo',
    effectTip: 'Acelera el crecimiento de cultivos hasta +40%',
  },
  {
    code: 3,
    benchKind: 0,
    label: 'Puerta de madera',
    shortLabel: 'Puertas',
    usesRawWood: false,
    ingredientKind: 'plank',
    costQty: 3,
    coalCost: 0,
    costLabel: '3 Tablones',
    outputLabel: '1 Puerta',
    effectTip: 'Se instala al instante en planos de puerta',
  },
  {
    code: 4,
    benchKind: 0,
    label: 'Barril artesanal',
    shortLabel: 'Barriles',
    usesRawWood: false,
    ingredientKind: 'plank',
    costQty: 3,
    coalCost: 0,
    costLabel: '3 Tablones',
    outputLabel: '1 Barril',
    effectTip: 'Conserva bebidas y refuerza el confort al dormir',
  },
];

export const MASON_RECIPES: CraftRecipeOption[] = [
  {
    code: 5,
    benchKind: 1,
    label: 'Ladrillos de piedra',
    shortLabel: 'Ladrillos',
    usesRawWood: false,
    ingredientKind: 'stone',
    costQty: 2,
    coalCost: 0,
    costLabel: '2 Piedra',
    outputLabel: '4 Ladrillos',
    effectTip: 'Bloques tallados para hornos y estatuas',
  },
  {
    code: 6,
    benchKind: 1,
    label: 'Horno de piedra',
    shortLabel: 'Horno',
    usesRawWood: false,
    ingredientKind: 'brick',
    costQty: 4,
    coalCost: 0,
    costLabel: '4 Ladrillos',
    outputLabel: '1 Horno',
    effectTip: 'Calienta la colonia y mejora el descanso (+18%)',
  },
  {
    code: 7,
    benchKind: 1,
    label: 'Estatua tallada',
    shortLabel: 'Estatua',
    usesRawWood: false,
    ingredientKind: 'brick',
    costQty: 5,
    coalCost: 0,
    costLabel: '5 Ladrillos',
    outputLabel: '1 Estatua',
    effectTip: 'Aura monumental (+12% moral y velocidad cercana)',
  },
];

export const ALL_CRAFT_RECIPES: CraftRecipeOption[] = [...CARPENTER_RECIPES, ...MASON_RECIPES];

export type ZoneBrushMode =
  | 'inspect'
  | 'add_zone'
  | 'remove_zone'
  | 'designate_chop'
  | 'designate_mine'
  | 'designate_cut'
  | 'build_wall'
  | 'build_door'
  | 'build_floor'
  | 'build_bench'
  | 'build_mason_bench'
  | 'build_furnace'
  | 'build_statue'
  | 'plant_tree'
  | 'add_farm';

export type BrushCategoryId = 'construir' | 'zonas' | 'ordenes';

export interface BrushCategoryDef {
  id: BrushCategoryId;
  label: string;
  brushes: ZoneBrushMode[];
}

export const BRUSH_CATEGORIES: BrushCategoryDef[] = [
  {
    id: 'construir',
    label: 'Construir',
    brushes: [
      'build_wall',
      'build_door',
      'build_floor',
      'build_bench',
      'build_mason_bench',
      'build_furnace',
      'build_statue',
    ],
  },
  {
    id: 'zonas',
    label: 'Zonas y Flora',
    brushes: ['add_zone', 'add_farm', 'plant_tree', 'remove_zone'],
  },
  {
    id: 'ordenes',
    label: 'Órdenes',
    brushes: ['designate_chop', 'designate_mine', 'designate_cut'],
  },
];

export type DragShapeKind = 'none' | 'line' | 'rect' | 'single';

export interface DragSelectionSummary {
  tileCount: number;
  width: number;
  height: number;
  shape: DragShapeKind;
  label: string;
  costSummary: string | null;
}

export const MAX_COLONIST_PROFESSIONS = 5;

export interface ProfessionDefinition {
  code: number;
  label: string;
}

export const ALL_PROFESSIONS: ProfessionDefinition[] = [
  { code: 0, label: 'Leñador' },
  { code: 1, label: 'Minero' },
  { code: 2, label: 'Granjero' },
  { code: 3, label: 'Médico' },
  { code: 4, label: 'Transportador' },
  { code: 5, label: 'Constructor' },
  { code: 6, label: 'Cocinero' },
  { code: 7, label: 'Masón' },
];

export type LeaderCriterionCode = 0 | 1 | 2;

export interface LeaderCriterionOption {
  code: LeaderCriterionCode;
  label: string;
  statLabel: string;
  description: string;
}

export const LEADER_CRITERIA: LeaderCriterionOption[] = [
  {
    code: 0,
    label: 'Más Fuerte',
    statLabel: 'Fuerza',
    description: 'El colono con mayor Fuerza coordina y entrega órdenes personales.',
  },
  {
    code: 1,
    label: 'Más Carismático',
    statLabel: 'Carisma',
    description: 'El colono más carismático dirige la colonia e irradia moral extra.',
  },
  {
    code: 2,
    label: 'Más Resistente',
    statLabel: 'Resistencia',
    description: 'El colono con más aguante recorre el mapa sin fatigarse.',
  },
];
