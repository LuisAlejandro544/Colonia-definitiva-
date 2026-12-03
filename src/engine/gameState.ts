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
export const PLANK_FLOOR_COST = 2;
export const WOOD_DOOR_PLANK_COST = 3;

export type CraftRecipeCode = 0 | 1 | 2 | 3 | 4;

export interface CraftRecipeOption {
  code: CraftRecipeCode;
  label: string;
  shortLabel: string;
  usesRawWood: boolean;
  costQty: number;
  costLabel: string;
  outputLabel: string;
  effectTip: string;
}

export const CARPENTER_RECIPES: CraftRecipeOption[] = [
  {
    code: 0,
    label: 'Tablones de madera',
    shortLabel: 'Tablones',
    usesRawWood: true,
    costQty: 2,
    costLabel: '2 Madera',
    outputLabel: '4 Tablones',
    effectTip: 'Material base para suelos, puertas y utensilios',
  },
  {
    code: 1,
    label: 'Vasos de madera',
    shortLabel: 'Vasos',
    usesRawWood: false,
    costQty: 1,
    costLabel: '1 Tablón',
    outputLabel: '2 Vasos',
    effectTip: 'Mejora el descanso y recuperación al dormir (+energía)',
  },
  {
    code: 2,
    label: 'Cubo de riego',
    shortLabel: 'Cubos',
    usesRawWood: false,
    costQty: 2,
    costLabel: '2 Tablones',
    outputLabel: '1 Cubo',
    effectTip: 'Acelera el crecimiento de cultivos hasta +40%',
  },
  {
    code: 3,
    label: 'Puerta de madera',
    shortLabel: 'Puertas',
    usesRawWood: false,
    costQty: 3,
    costLabel: '3 Tablones',
    outputLabel: '1 Puerta',
    effectTip: 'Se instala al instante en planos de puerta',
  },
  {
    code: 4,
    label: 'Barril artesanal',
    shortLabel: 'Barriles',
    usesRawWood: false,
    costQty: 3,
    costLabel: '3 Tablones',
    outputLabel: '1 Barril',
    effectTip: 'Conserva bebidas y refuerza el confort al dormir',
  },
];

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
  | 'add_farm';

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
  built: boolean;
  recipeCode: CraftRecipeCode;
  recipeName: string;
  autoCraft: boolean;
  queuedOrders: number;
  progressPct: number;
}

export interface ColonyHudSnapshot {
  seed: number;
  colonyName: string;
  biomeName: string;
  cameraBiome: string;
  mapSizeCode: MapSizeCode;
  mapSizeLabel: string;
  gridW: number;
  gridH: number;
  wood: number;
  woodOak: number;
  woodPine: number;
  woodWillow: number;
  woodPalm: number;
  sticks: number;
  stone: number;
  food: number;
  potatoes: number;
  carrots: number;
  potatoSeeds: number;
  carrotSeeds: number;
  planks: number;
  cups: number;
  buckets: number;
  craftedDoors: number;
  barrels: number;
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
  farmCells: number;
  farmTasks: number;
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
  luaLogs: string[];
  luaError: string | null;
}

/** Estado inicial seguro del HUD antes de recibir la primera instantánea de WebAssembly */
export function createInitialHudSnapshot(): ColonyHudSnapshot {
  return {
    seed: 0,
    colonyName: 'Valleverde',
    biomeName: 'Continente Variado',
    cameraBiome: 'Bosque de Roble',
    mapSizeCode: 1,
    mapSizeLabel: 'Mediano (44×44)',
    gridW: 44,
    gridH: 44,
    wood: 0,
    woodOak: 0,
    woodPine: 0,
    woodWillow: 0,
    woodPalm: 0,
    sticks: 0,
    stone: 0,
    food: 0,
    potatoes: 0,
    carrots: 0,
    potatoSeeds: 6,
    carrotSeeds: 6,
    planks: 0,
    cups: 0,
    buckets: 0,
    craftedDoors: 0,
    barrels: 0,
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
    farmCells: 0,
    farmTasks: 0,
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

/** Verifica si el almacén tiene materiales suficientes para fabricar la receta seleccionada. */
export function canCraftRecipe(
  recipeCode: CraftRecipeCode,
  storedWood: number,
  storedPlanks: number
): boolean {
  const recipe = CARPENTER_RECIPES.find((r) => r.code === recipeCode);
  if (!recipe) return false;
  return recipe.usesRawWood ? storedWood >= recipe.costQty : storedPlanks >= recipe.costQty;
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
