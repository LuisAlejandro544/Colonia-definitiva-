// hudTypes.ts — Interfaces TypeScript del snapshot JSON emitido por Rust WASM (~6 Hz)
// y constructor del estado inicial seguro del HUD antes de arrancar la simulación.

import type {
  BenchKindCode,
  BiomeGuideCode,
  CraftRecipeCode,
  CropKindCode,
  LeaderCriterionCode,
  MapSizeCode,
} from './colonyConstants';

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
  hydration: number;
  carrying: number;
  carryingLabel: string | null;
  isLeader: boolean;
  awaitingOrder: boolean;
  relayingOrder: boolean;
  maxProfessions: number;
  stats: ColonistStatsHud;
  professions: ColonistProfessionHud[];
}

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
  rotation: number;
  rotationLabel: string;
  buildDelivered: number;
  buildRequired: number;
  craftInputStock: number;
  craftInputRequired: number;
  craftInputLabel: string;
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
  materialStatus: string | null;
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
  riverTiles: number;
  benchPlacementRotation: number;
  thirstyColonists: number;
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

/** Estado inicial seguro del HUD antes de recibir la primera instantánea de WebAssembly. */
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
    riverTiles: 0,
    benchPlacementRotation: 0,
    thirstyColonists: 0,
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
