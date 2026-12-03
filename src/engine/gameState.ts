// gameState.ts — Lógica pura de estado, tamaños de mapa, generación de semillas realmente aleatorias
// y conversión de coordenadas desacoplada de React para pruebas unitarias.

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

export interface ColonistProfessionHud {
  code: number;
  name: string;
  level: number;
  xp: number;
  xpToNext: number;
}

export interface ColonistStatsHud {
  strength: number;
  speed: number;
  dexterity: number;
  endurance: number;
  charisma: number;
  carryCapacity: number;
  movePct: number;
  workPct: number;
  craftPct: number;
  moraleBonusPct: number;
}

export interface SelectedColonistHud {
  id: number;
  name: string;
  role: string;
  task: string;
  anim: string;
  tool: string;
  energy: number;
  carrying: number;
  carryingLabel: string | null;
  isLeader: boolean;
  awaitingOrder: boolean;
  relayingOrder: boolean;
  maxProfessions: number;
  stats: ColonistStatsHud;
  professions: ColonistProfessionHud[];
}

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

export interface ColonyLeaderHud {
  id: number;
  name: string;
  criterion: LeaderCriterionCode;
  criterionLabel: string;
  statValue: number;
  ordersRelayed: number;
}

export interface FocusNodeHud {
  id: number;
  name: string;
  desc: string;
  cost: number;
  prereq: number | null;
  unlocked: boolean;
  available: boolean;
  active: boolean;
}

export interface FocusTreeHud {
  activeNodeId: number | null;
  unlockedMask: number;
  progress: number;
  cost: number;
  totalXp: number;
  autoEnabled: boolean;
  nodes: FocusNodeHud[];
}

export interface SelectedFarmHud {
  tileIdx: number;
  cropCode: CropKindCode;
  cropName: string;
  stageName: string;
  growthPct: number;
  zoneCells: number;
}

export interface SelectedBenchHud {
  id: number;
  kind: BenchKindCode;
  built: boolean;
  recipeCode: CraftRecipeCode;
  recipeName: string;
  autoCraft: boolean;
  queuedOrders: number;
  progressPct: number;
  durability: number;
  maxDurability: number;
}

export interface SelectedObjectManualHud {
  name: string;
  category: string;
  durability: number;
  maxDurability: number;
  usage: string;
  recipeHint: string;
  amount: number;
  inStorage: boolean;
}

export interface ColonyHudSnapshot {
  seed: number;
  biomeGuide: BiomeGuideCode;
  colonyName: string;
  biomeName: string;
  cameraBiome: string;
  mapSizeCode: MapSizeCode;
  mapSizeLabel: string;
  gridW: number;
  gridH: number;
  waterTiles: number;
  wood: number;
  woodOak: number;
  woodPine: number;
  woodWillow: number;
  woodPalm: number;
  sticks: number;
  stone: number;
  coal: number;
  food: number;
  potatoes: number;
  carrots: number;
  potatoSeeds: number;
  carrotSeeds: number;
  treeSaplings: number;
  planks: number;
  stoneBricks: number;
  cups: number;
  buckets: number;
  craftedDoors: number;
  barrels: number;
  craftedFurnaces: number;
  craftedStatues: number;
  looseItems: number;
  storedItems: number;
  storageCells: number;
  designatedTrees: number;
  designatedOres: number;
  designatedShrubs: number;
  wallBlueprints: number;
  builtWalls: number;
  doorBlueprints: number;
  builtDoors: number;
  floorBlueprints: number;
  builtFloors: number;
  benchBlueprints: number;
  builtBenches: number;
  masonBenchBlueprints: number;
  builtMasonBenches: number;
  furnaceBlueprints: number;
  builtFurnaces: number;
  statueBlueprints: number;
  builtStatues: number;
  farmCells: number;
  farmTasks: number;
  saplingTasks: number;
  plantedSaplings: number;
  cycle: number;
  timeOfDay: number;
  colonists: number;
  refugeX: number;
  refugeY: number;
  camX: number;
  camY: number;
  zoom: number;
  leader: ColonyLeaderHud;
  focusTree: FocusTreeHud;
  selected: SelectedColonistHud | null;
  selectedFarm: SelectedFarmHud | null;
  selectedBench: SelectedBenchHud | null;
  selectedObject: SelectedObjectManualHud | null;
  luaLogs: string[];
  luaError: string | null;
}

/** Estado inicial seguro del HUD antes de recibir la primera instantánea de WebAssembly */
export function createInitialHudSnapshot(): ColonyHudSnapshot {
  return {
    seed: 0,
    biomeGuide: 0,
    colonyName: 'Valleverde',
    biomeName: 'Continente Templado',
    cameraBiome: 'Bosque de Roble',
    mapSizeCode: 1,
    mapSizeLabel: 'Mediano (44×44)',
    gridW: 44,
    gridH: 44,
    waterTiles: 0,
    wood: 0,
    woodOak: 0,
    woodPine: 0,
    woodWillow: 0,
    woodPalm: 0,
    sticks: 0,
    stone: 0,
    coal: 0,
    food: 0,
    potatoes: 0,
    carrots: 0,
    potatoSeeds: 6,
    carrotSeeds: 6,
    treeSaplings: 4,
    planks: 0,
    stoneBricks: 0,
    cups: 0,
    buckets: 0,
    craftedDoors: 0,
    barrels: 0,
    craftedFurnaces: 0,
    craftedStatues: 0,
    looseItems: 0,
    storedItems: 0,
    storageCells: 0,
    designatedTrees: 0,
    designatedOres: 0,
    designatedShrubs: 0,
    wallBlueprints: 0,
    builtWalls: 0,
    doorBlueprints: 0,
    builtDoors: 0,
    floorBlueprints: 0,
    builtFloors: 0,
    benchBlueprints: 0,
    builtBenches: 0,
    masonBenchBlueprints: 0,
    builtMasonBenches: 0,
    furnaceBlueprints: 0,
    builtFurnaces: 0,
    statueBlueprints: 0,
    builtStatues: 0,
    farmCells: 0,
    farmTasks: 0,
    saplingTasks: 0,
    plantedSaplings: 0,
    cycle: 1,
    timeOfDay: 0.22,
    colonists: 6,
    refugeX: 1408,
    refugeY: 1408,
    camX: 1408,
    camY: 1408,
    zoom: 1,
    leader: {
      id: 1,
      name: 'Colono',
      criterion: 0,
      criterionLabel: 'Más Fuerte',
      statValue: 7,
      ordersRelayed: 0,
    },
    focusTree: {
      activeNodeId: 0,
      unlockedMask: 0,
      progress: 0,
      cost: 15,
      totalXp: 0,
      autoEnabled: true,
      nodes: [],
    },
    selected: null,
    selectedFarm: null,
    selectedBench: null,
    selectedObject: null,
    luaLogs: [],
    luaError: null,
  };
}

/** Indica si existen semillas suficientes para plantar el cultivo indicado. */
export function canPlantCropWithSeeds(
  cropCode: CropKindCode,
  potatoSeeds: number,
  carrotSeeds: number
): boolean {
  return cropCode === 0 ? potatoSeeds > 0 : carrotSeeds > 0;
}

/** Formatea en español las semillas disponibles de Papas y Zanahorias. */
export function formatSeedSummary(potatoSeeds: number, carrotSeeds: number): string {
  return `${Math.max(0, Math.round(potatoSeeds))}P · ${Math.max(0, Math.round(carrotSeeds))}Z`;
}

/** Verifica si el almacén tiene materiales suficientes para fabricar la receta seleccionada (carpintero o cantero). */
export function canCraftRecipe(
  recipeCode: CraftRecipeCode,
  storedWood: number,
  storedPlanks: number,
  storedStone = 0,
  storedBricks = 0,
  storedCoal = 0
): boolean {
  const recipe = ALL_CRAFT_RECIPES.find((r) => r.code === recipeCode);
  if (!recipe) return false;
  switch (recipe.ingredientKind) {
    case 'wood':
      return storedWood >= recipe.costQty;
    case 'plank':
      return storedPlanks >= recipe.costQty;
    case 'stone':
      return storedStone >= recipe.costQty;
    case 'brick':
      return storedBricks >= recipe.costQty && storedCoal >= recipe.coalCost;
  }
}

/** Calcula el zoom objetivo de cámara a partir de un gesto táctil de pellizco entre dos dedos. */
export function computePinchZoom(
  initialZoom: number,
  initialDistance: number,
  currentDistance: number,
  minZoom = MIN_CAMERA_ZOOM,
  maxZoom = MAX_CAMERA_ZOOM
): number {
  const safeInitZoom = Math.min(maxZoom, Math.max(minZoom, Number.isFinite(initialZoom) ? initialZoom : 1));
  if (
    !Number.isFinite(initialDistance) ||
    !Number.isFinite(currentDistance) ||
    initialDistance <= 1 ||
    currentDistance <= 0
  ) {
    return safeInitZoom;
  }
  const scaled = safeInitZoom * (currentDistance / initialDistance);
  return Math.min(maxZoom, Math.max(minZoom, Number(scaled.toFixed(3))));
}

/** Devuelve la pestaña de categoría correspondiente a un pincel del HUD. */
export function getCategoryForBrush(brush: ZoneBrushMode): BrushCategoryId {
  for (const cat of BRUSH_CATEGORIES) {
    if (cat.brushes.includes(brush)) return cat.id;
  }
  return 'construir';
}

/** Convierte un pincel del HUD al código numérico compartido con el motor Rust WASM. */
export function getBrushToolCode(brush: ZoneBrushMode): number {
  switch (brush) {
    case 'add_zone':
      return 1;
    case 'remove_zone':
      return 2;
    case 'designate_chop':
      return 3;
    case 'designate_mine':
      return 4;
    case 'designate_cut':
      return 5;
    case 'build_wall':
      return 6;
    case 'build_door':
      return 7;
    case 'build_floor':
      return 8;
    case 'build_bench':
      return 9;
    case 'build_mason_bench':
      return 10;
    case 'build_furnace':
      return 11;
    case 'build_statue':
      return 12;
    case 'plant_tree':
      return 13;
    case 'add_farm':
      return 14;
    default:
      return 0;
  }
}

/** Indica la geometría de arrastre estilo RimWorld para cada pincel (línea ortogonal, caja rectangular o loseta única). */
export function getBrushDragShape(brush: ZoneBrushMode): DragShapeKind {
  switch (brush) {
    case 'inspect':
      return 'none';
    case 'build_wall':
    case 'build_door':
      return 'line';
    case 'build_bench':
    case 'build_mason_bench':
    case 'build_furnace':
    case 'build_statue':
      return 'single';
    default:
      return 'rect';
  }
}

/** Calcula losetas en línea ortogonal (horizontal o vertical dominante) idéntica a `World::orthogonal_line_tiles`. */
export function computeOrthogonalLineTiles(
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  gridW = 128,
  gridH = 128
): Array<[number, number]> {
  const maxX = Math.max(0, gridW - 1);
  const maxY = Math.max(0, gridH - 1);
  const sx = Math.min(maxX, Math.max(0, Math.trunc(x0)));
  const sy = Math.min(maxY, Math.max(0, Math.trunc(y0)));
  const ex = Math.min(maxX, Math.max(0, Math.trunc(x1)));
  const ey = Math.min(maxY, Math.max(0, Math.trunc(y1)));
  const dx = Math.abs(sx - ex);
  const dy = Math.abs(sy - ey);
  const out: Array<[number, number]> = [];
  if (dx >= dy) {
    const a = Math.min(sx, ex);
    const b = Math.max(sx, ex);
    for (let x = a; x <= b; x += 1) {
      out.push([x, sy]);
    }
  } else {
    const a = Math.min(sy, ey);
    const b = Math.max(sy, ey);
    for (let y = a; y <= b; y += 1) {
      out.push([sx, y]);
    }
  }
  return out;
}

/** Calcula losetas de una caja rectangular estilo RimWorld entre inicio y fin del arrastre. */
export function computeRectTiles(
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  gridW = 128,
  gridH = 128
): Array<[number, number]> {
  const maxX = Math.max(0, gridW - 1);
  const maxY = Math.max(0, gridH - 1);
  const sx = Math.min(maxX, Math.max(0, Math.trunc(x0)));
  const sy = Math.min(maxY, Math.max(0, Math.trunc(y0)));
  const ex = Math.min(maxX, Math.max(0, Math.trunc(x1)));
  const ey = Math.min(maxY, Math.max(0, Math.trunc(y1)));
  const minX = Math.min(sx, ex);
  const maxTX = Math.max(sx, ex);
  const minY = Math.min(sy, ey);
  const maxTY = Math.max(sy, ey);
  const out: Array<[number, number]> = [];
  for (let y = minY; y <= maxTY; y += 1) {
    for (let x = minX; x <= maxTX; x += 1) {
      out.push([x, y]);
    }
  }
  return out;
}

/** Resume la selección viva del arrastre RimWorld (cantidad de losetas, dimensiones y costo estimado). */
export function getDragSelectionSummary(
  brush: ZoneBrushMode,
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  gridW = 128,
  gridH = 128
): DragSelectionSummary {
  const shape = getBrushDragShape(brush);
  let width = 1;
  let height = 1;
  let tileCount = 0;

  if (shape === 'line') {
    const tiles = computeOrthogonalLineTiles(x0, y0, x1, y1, gridW, gridH);
    tileCount = tiles.length;
    if (tiles.length > 0) {
      const xs = tiles.map((t) => t[0]);
      const ys = tiles.map((t) => t[1]);
      width = Math.max(...xs) - Math.min(...xs) + 1;
      height = Math.max(...ys) - Math.min(...ys) + 1;
    }
  } else if (shape === 'rect') {
    const minX = Math.min(Math.max(0, Math.trunc(x0)), Math.max(0, gridW - 1));
    const maxX = Math.min(Math.max(0, Math.trunc(x1)), Math.max(0, gridW - 1));
    const minY = Math.min(Math.max(0, Math.trunc(y0)), Math.max(0, gridH - 1));
    const maxY = Math.min(Math.max(0, Math.trunc(y1)), Math.max(0, gridH - 1));
    width = Math.abs(maxX - minX) + 1;
    height = Math.abs(maxY - minY) + 1;
    tileCount = width * height;
  } else if (shape === 'single') {
    tileCount = 1;
  }

  const labels: Record<ZoneBrushMode, string> = {
    inspect: 'Inspeccionar',
    add_zone: '+ Almacén',
    remove_zone: 'Borrar zona',
    designate_chop: 'Talar árboles',
    designate_mine: 'Minar vetas',
    designate_cut: 'Cortar arbustos',
    build_wall: 'Pared',
    build_door: 'Puerta',
    build_floor: 'Suelo',
    build_bench: 'Mesa Carpintero',
    build_mason_bench: 'Mesa Cantero',
    build_furnace: 'Horno de piedra',
    build_statue: 'Estatua tallada',
    plant_tree: 'Zona de brotes',
    add_farm: 'Cultivo',
  };

  let costSummary: string | null = null;
  if (brush === 'build_wall') costSummary = `${tileCount * WOOD_WALL_COST} Madera`;
  else if (brush === 'build_door') costSummary = `${tileCount} Pt / ${tileCount * WOOD_DOOR_PLANK_COST} Tabl.`;
  else if (brush === 'build_floor') costSummary = `${tileCount * PLANK_FLOOR_COST} Tablones`;
  else if (brush === 'build_bench') costSummary = `${WOOD_BENCH_COST} Madera`;
  else if (brush === 'build_mason_bench') costSummary = `${MASON_BENCH_STONE_COST} Piedra`;
  else if (brush === 'build_furnace') costSummary = '1 Horno portátil';
  else if (brush === 'build_statue') costSummary = '1 Estatua portátil';

  return {
    tileCount,
    width,
    height,
    shape,
    label: labels[brush],
    costSummary,
  };
}

/** Resume en español los bonos reales derivados de las estadísticas de un colono. */
export function formatColonistStatSummary(stats: ColonistStatsHud): string {
  const parts = [
    `Carga máx. ${stats.carryCapacity}`,
    `Paso ${stats.movePct}%`,
    `Obra ${stats.workPct}%`,
    `Oficio ${stats.craftPct}%`,
  ];
  if (stats.moraleBonusPct > 0) {
    parts.push(`Moral +${stats.moraleBonusPct}%`);
  }
  return parts.join(' · ');
}

/** Valida si se puede activar/desactivar una profesión sin superar el máximo permitido (5) ni quedar en 0 */
export function canToggleProfession(
  currentCount: number,
  alreadyAssigned: boolean,
  maxProfessions = MAX_COLONIST_PROFESSIONS
): boolean {
  if (alreadyAssigned) {
    return currentCount > 1;
  }
  return currentCount < maxProfessions;
}

/** Genera una semilla aleatoria no fija combinando entropía criptográfica y reloj de alta precisión */
export function generateCryptoRandomSeed(): number {
  let raw = 0;
  if (typeof globalThis.crypto !== 'undefined' && typeof globalThis.crypto.getRandomValues === 'function') {
    const arr = new Uint32Array(1);
    globalThis.crypto.getRandomValues(arr);
    raw = arr[0];
  } else {
    raw = Math.floor(Math.random() * 0xffff_ffff);
  }
  const timeMix = (Date.now() ^ Math.floor(Math.random() * 1_000_000)) >>> 0;
  const mixed = ((raw ^ timeMix) >>> 0) % 899_999_999;
  return mixed + 100_000;
}

export function sanitizeColonyName(raw: string, fallback = 'Valleverde'): string {
  const cleaned = raw.replace(/[\r\n\t]+/g, ' ').trim().slice(0, 28);
  return cleaned.length > 0 ? cleaned : fallback;
}

export function pickRandomColonyName(): string {
  const idx = generateCryptoRandomSeed() % RANDOM_COLONY_NAMES.length;
  return RANDOM_COLONY_NAMES[idx];
}

export function sanitizeSeedInput(raw: string, fallback = 48201): number {
  const digits = raw.replace(/\D/g, '');
  if (!digits) return fallback;
  const parsed = Number.parseInt(digits.slice(0, 9), 10);
  if (!Number.isFinite(parsed) || parsed <= 0) return fallback;
  return parsed;
}

export function computeInternalResolution(
  viewportW: number,
  viewportH: number
): { width: number; height: number } {
  const safeW = Math.max(320, viewportW);
  const safeH = Math.max(200, viewportH);
  const targetW = Math.min(720, Math.max(360, Math.floor(safeW / 2)));
  const ratio = safeH / safeW;
  const targetH = Math.max(180, Math.round(targetW * ratio));
  return { width: targetW, height: targetH };
}

export function clientToFramebufferCoords(
  clientX: number,
  clientY: number,
  rect: { left: number; top: number; width: number; height: number },
  fbWidth: number,
  fbHeight: number
): { sx: number; sy: number } {
  const w = Math.max(1, rect.width);
  const h = Math.max(1, rect.height);
  const sx = ((clientX - rect.left) / w) * fbWidth;
  const sy = ((clientY - rect.top) / h) * fbHeight;
  return { sx, sy };
}

export function formatDayPhaseLabel(timeOfDay: number): string {
  const t = ((timeOfDay % 1) + 1) % 1;
  if (t < 0.25) return 'Alba';
  if (t < 0.6) return 'Día';
  if (t < 0.82) return 'Ocaso';
  return 'Penumbra';
}

export function isPortraitWarningNeeded(width: number, height: number): boolean {
  return width < 768 && height > width * 1.05;
}

export interface FullscreenOrientationResult {
  fullscreenRequested: boolean;
  orientationLocked: boolean;
}

interface FullscreenTargetLike {
  requestFullscreen?: (options?: { navigationUI?: 'hide' | 'show' | 'auto' }) => Promise<void>;
  webkitRequestFullscreen?: () => Promise<void> | void;
}

interface DocumentFullscreenLike {
  fullscreenElement?: Element | null;
  documentElement?: FullscreenTargetLike | null;
}

interface ScreenOrientationLike {
  orientation?: {
    lock?: (orientation: 'landscape' | 'landscape-primary') => Promise<void>;
  } | null;
}

/**
 * Solicita pantalla completa ocultando la barra de navegación del móvil y bloquea orientación horizontal.
 * Maneja de forma segura navegadores sin soporte completo de Orientation Lock API.
 */
export async function requestLandscapeFullscreen(
  doc: DocumentFullscreenLike | undefined = typeof document !== 'undefined' ? document : undefined,
  scr: ScreenOrientationLike | undefined = typeof screen !== 'undefined' ? screen : undefined
): Promise<FullscreenOrientationResult> {
  let fullscreenRequested = false;
  let orientationLocked = false;

  const root = doc?.documentElement;
  if (root && !doc?.fullscreenElement) {
    try {
      if (typeof root.requestFullscreen === 'function') {
        await root.requestFullscreen({ navigationUI: 'hide' });
        fullscreenRequested = true;
      } else if (typeof root.webkitRequestFullscreen === 'function') {
        await root.webkitRequestFullscreen();
        fullscreenRequested = true;
      }
    } catch {
      fullscreenRequested = false;
    }
  } else if (doc?.fullscreenElement) {
    fullscreenRequested = true;
  }

  if (scr?.orientation && typeof scr.orientation.lock === 'function') {
    try {
      await scr.orientation.lock('landscape');
      orientationLocked = true;
    } catch {
      orientationLocked = false;
    }
  }

  return { fullscreenRequested, orientationLocked };
}
