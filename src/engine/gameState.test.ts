// gameState.test.ts — Pruebas unitarias puras en Node para validar semilla aleatoria, tamaños y coordenadas.

import assert from 'node:assert/strict';
import test from 'node:test';
import {
  ALL_PROFESSIONS,
  BIOME_GUIDE_OPTIONS,
  BRUSH_CATEGORIES,
  CARPENTER_RECIPES,
  CROP_OPTIONS,
  FURNACE_BRICK_COST,
  FURNACE_COAL_COST,
  LEADER_CRITERIA,
  MAP_SIZE_OPTIONS,
  MASON_BENCH_STONE_COST,
  MASON_RECIPES,
  MAX_COLONIST_PROFESSIONS,
  PLANK_FLOOR_COST,
  STATUE_BRICK_COST,
  WOOD_BENCH_COST,
  WOOD_DOOR_PLANK_COST,
  WOOD_WALL_COST,
  canCraftRecipe,
  canPlantCropWithSeeds,
  canToggleProfession,
  clientToFramebufferCoords,
  computeInternalResolution,
  computeOrthogonalLineTiles,
  computePinchZoom,
  computeRectTiles,
  createInitialHudSnapshot,
  formatBenchRotationLabel,
  formatColonistStatSummary,
  formatDayPhaseLabel,
  formatSeedSummary,
  generateCryptoRandomSeed,
  getBrushDragShape,
  getBrushToolCode,
  getCategoryForBrush,
  getDragSelectionSummary,
  isPortraitWarningNeeded,
  nextBenchRotation,
  requestLandscapeFullscreen,
  sanitizeColonyName,
  sanitizeSeedInput,
} from './gameState.ts';
import {
  OPFS_SAVES_DIR,
  formatSaveTimestampEs,
  normalizeSaveSlotKey,
  parseSaveSlotMeta,
} from './opfsStorage.ts';
import { WEBGPU_PRESENT_WGSL, selectRendererKind } from './webgpuRenderer.ts';

test('generateCryptoRandomSeed produces valid non-zero varying seeds', () => {
  const a = generateCryptoRandomSeed();
  const b = generateCryptoRandomSeed();
  assert.ok(a >= 100_000 && a < 900_100_000);
  assert.ok(b >= 100_000 && b < 900_100_000);
  assert.notEqual(a, b);
});

test('sanitizeColonyName cleans whitespace and falls back cleanly', () => {
  assert.equal(sanitizeColonyName('  Puerto   Musgo \n '), 'Puerto   Musgo');
  assert.equal(sanitizeColonyName('   ', 'Valleverde'), 'Valleverde');
});

test('MAP_SIZE_OPTIONS and BIOME_GUIDE_OPTIONS cover expected presets', () => {
  assert.deepEqual(
    MAP_SIZE_OPTIONS.map((o) => [o.label, o.tiles]),
    [
      ['Pequeño', 32],
      ['Mediano', 44],
      ['Grande', 64],
      ['Coloso', 88],
    ]
  );
  assert.equal(BIOME_GUIDE_OPTIONS.length, 7);
  assert.equal(BIOME_GUIDE_OPTIONS[0].label, 'Aleatorio');
  assert.ok(BIOME_GUIDE_OPTIONS.some((b) => b.label === 'Llanuras'));
  assert.ok(BIOME_GUIDE_OPTIONS.some((b) => b.label === 'Archipiélago'));
});

test('ALL_PROFESSIONS exposes the 8 professions including Mason and caps at 5 per colonist', () => {
  assert.deepEqual(
    ALL_PROFESSIONS.map((p) => p.label),
    ['Leñador', 'Minero', 'Granjero', 'Médico', 'Transportador', 'Constructor', 'Cocinero', 'Masón']
  );
  assert.equal(MAX_COLONIST_PROFESSIONS, 5);
  assert.equal(canToggleProfession(4, false), true);
  assert.equal(canToggleProfession(5, false), false);
  assert.equal(canToggleProfession(5, true), true);
  assert.equal(canToggleProfession(1, true), false);
});

test('CROP_OPTIONS, carpentry and masonry construction costs match engine constants', () => {
  assert.deepEqual(
    CROP_OPTIONS.map((c) => [c.code, c.label]),
    [
      [0, 'Papas'],
      [1, 'Zanahorias'],
    ]
  );
  assert.equal(WOOD_WALL_COST, 3);
  assert.equal(WOOD_BENCH_COST, 6);
  assert.equal(MASON_BENCH_STONE_COST, 5);
  assert.equal(PLANK_FLOOR_COST, 2);
  assert.equal(WOOD_DOOR_PLANK_COST, 3);
  assert.equal(FURNACE_BRICK_COST, 4);
  assert.equal(FURNACE_COAL_COST, 0);
  assert.equal(STATUE_BRICK_COST, 5);
  assert.deepEqual(
    CARPENTER_RECIPES.map((r) => r.shortLabel),
    ['Tablones', 'Vasos', 'Cubos', 'Puertas', 'Barriles']
  );
  assert.deepEqual(
    MASON_RECIPES.map((r) => r.shortLabel),
    ['Ladrillos', 'Horno', 'Estatua']
  );
});

test('canCraftRecipe validates carpentry wood/planks and masonry stone/bricks without coal on furnace', () => {
  assert.equal(canCraftRecipe(0, 2, 0), true);
  assert.equal(canCraftRecipe(0, 1, 10), false);
  assert.equal(canCraftRecipe(1, 0, 1), true);
  assert.equal(canCraftRecipe(2, 10, 1), false);
  assert.equal(canCraftRecipe(3, 0, 3), true);
  assert.equal(canCraftRecipe(4, 0, 3), true);
  assert.equal(canCraftRecipe(5, 0, 0, 2, 0, 0), true);
  assert.equal(canCraftRecipe(5, 0, 0, 1, 0, 0), false);
  assert.equal(canCraftRecipe(6, 0, 0, 0, 4, 0), true);
  assert.equal(canCraftRecipe(6, 0, 0, 0, 3, 5), false);
  assert.equal(canCraftRecipe(7, 0, 0, 0, 5, 0), true);
  assert.equal(canCraftRecipe(7, 0, 0, 0, 4, 0), false);
});

test('computePinchZoom scales zoom smoothly and clamps inside engine bounds', () => {
  assert.equal(computePinchZoom(1.0, 100, 150), 1.5);
  assert.equal(computePinchZoom(1.0, 200, 100), 0.65);
  assert.equal(computePinchZoom(1.6, 100, 200), 2.2);
  assert.equal(computePinchZoom(1.1, 0, 150), 1.1);
});

test('formatColonistStatSummary formats live stat modifiers and optional morale', () => {
  const plain = formatColonistStatSummary({
    strength: 7,
    speed: 6,
    dexterity: 5,
    endurance: 6,
    charisma: 4,
    carryCapacity: 4,
    movePct: 100,
    workPct: 105,
    craftPct: 96,
    moraleBonusPct: 0,
  });
  assert.equal(plain, 'Carga máx. 4 · Paso 100% · Obra 105% · Oficio 96%');

  const inspired = formatColonistStatSummary({
    strength: 9,
    speed: 8,
    dexterity: 7,
    endurance: 7,
    charisma: 9,
    carryCapacity: 5,
    movePct: 109,
    workPct: 115,
    craftPct: 106,
    moraleBonusPct: 13,
  });
  assert.ok(inspired.includes('Moral +13%'));
  assert.ok(inspired.includes('Carga máx. 5'));
});

test('sanitizeSeedInput parses numeric seeds and falls back safely', () => {
  assert.equal(sanitizeSeedInput('12345'), 12345);
  assert.equal(sanitizeSeedInput('abc987xyz'), 987);
  assert.equal(sanitizeSeedInput('000', 777), 777);
});

test('computeInternalResolution keeps aspect ratio and pixel-art bounds', () => {
  const desktop = computeInternalResolution(1280, 720);
  assert.equal(desktop.width, 640);
  assert.equal(desktop.height, 360);

  const mobile = computeInternalResolution(844, 390);
  assert.ok(mobile.width >= 360 && mobile.width <= 720);
  assert.ok(mobile.height >= 180);
});

test('clientToFramebufferCoords projects viewport click to internal framebuffer', () => {
  const { sx, sy } = clientToFramebufferCoords(
    500,
    250,
    { left: 100, top: 50, width: 800, height: 400 },
    640,
    360
  );
  assert.equal(sx, 320);
  assert.equal(sy, 180);
});

test('formatDayPhaseLabel and isPortraitWarningNeeded cover all cases', () => {
  assert.equal(formatDayPhaseLabel(0.1), 'Alba');
  assert.equal(formatDayPhaseLabel(0.45), 'Día');
  assert.equal(formatDayPhaseLabel(0.75), 'Ocaso');
  assert.equal(formatDayPhaseLabel(0.92), 'Penumbra');
  assert.equal(isPortraitWarningNeeded(390, 844), true);
  assert.equal(isPortraitWarningNeeded(844, 390), false);
});

test('requestLandscapeFullscreen requests fullscreen and landscape lock safely', async () => {
  let fsOpts: unknown = null;
  let lockArg: unknown = null;
  const res = await requestLandscapeFullscreen(
    {
      fullscreenElement: null,
      documentElement: {
        requestFullscreen: async (opts) => {
          fsOpts = opts;
        },
      },
    },
    {
      orientation: {
        lock: async (orientation) => {
          lockArg = orientation;
        },
      },
    }
  );
  assert.deepEqual(res, { fullscreenRequested: true, orientationLocked: true });
  assert.deepEqual(fsOpts, { navigationUI: 'hide' });
  assert.equal(lockArg, 'landscape');

  const fallback = await requestLandscapeFullscreen(
    {
      fullscreenElement: null,
      documentElement: {
        requestFullscreen: async () => {
          throw new Error('denied');
        },
      },
    },
    {
      orientation: {
        lock: async () => {
          throw new Error('unsupported');
        },
      },
    }
  );
  assert.deepEqual(fallback, { fullscreenRequested: false, orientationLocked: false });
});

test('createInitialHudSnapshot initializes biome wood species, carpentry items, and designations', () => {
  const hud = createInitialHudSnapshot();
  assert.equal(hud.cameraBiome, 'Bosque de Roble');
  assert.equal(hud.woodOak, 0);
  assert.equal(hud.woodPine, 0);
  assert.equal(hud.woodWillow, 0);
  assert.equal(hud.woodPalm, 0);
  assert.equal(hud.sticks, 0);
  assert.equal(hud.planks, 0);
  assert.equal(hud.cups, 0);
  assert.equal(hud.buckets, 0);
  assert.equal(hud.craftedDoors, 0);
  assert.equal(hud.barrels, 0);
  assert.equal(hud.potatoSeeds, 6);
  assert.equal(hud.carrotSeeds, 6);
  assert.equal(hud.leader.criterionLabel, 'Más Fuerte');
  assert.equal(hud.focusTree.autoEnabled, true);
  assert.equal(hud.selectedBench, null);
  assert.equal(hud.selectedObject, null);
  assert.equal(hud.designatedShrubs, 0);
});

test('selectRendererKind picks webgpu only when gpu+adapter+device exist and falls back to canvas2d', () => {
  assert.equal(selectRendererKind(true, true, true), 'webgpu');
  assert.equal(selectRendererKind(false, true, true), 'canvas2d');
  assert.equal(selectRendererKind(true, false, true), 'canvas2d');
  assert.equal(selectRendererKind(true, true, false), 'canvas2d');
  assert.ok(WEBGPU_PRESENT_WGSL.includes('@fragment'));
  assert.ok(WEBGPU_PRESENT_WGSL.includes('textureSample'));
});

test('seed helpers and leader criteria reflect planting requirements and election options', () => {
  assert.equal(canPlantCropWithSeeds(0, 3, 0), true);
  assert.equal(canPlantCropWithSeeds(0, 0, 5), false);
  assert.equal(canPlantCropWithSeeds(1, 5, 2), true);
  assert.equal(canPlantCropWithSeeds(1, 5, 0), false);
  assert.equal(formatSeedSummary(6, 4), '6P · 4Z');
  assert.deepEqual(
    LEADER_CRITERIA.map((c) => c.label),
    ['Más Fuerte', 'Más Carismático', 'Más Resistente']
  );
});

test('BRUSH_CATEGORIES and RimWorld drag helpers compute line, rect and single summaries accurately', () => {
  assert.equal(BRUSH_CATEGORIES.length, 3);
  assert.equal(getCategoryForBrush('build_wall'), 'construir');
  assert.equal(getCategoryForBrush('plant_tree'), 'zonas');
  assert.equal(getCategoryForBrush('designate_mine'), 'ordenes');

  assert.equal(getBrushToolCode('build_wall'), 6);
  assert.equal(getBrushToolCode('add_farm'), 14);
  assert.equal(getBrushDragShape('build_wall'), 'line');
  assert.equal(getBrushDragShape('add_zone'), 'rect');
  assert.equal(getBrushDragShape('build_furnace'), 'single');
  assert.equal(getBrushDragShape('inspect'), 'none');

  assert.deepEqual(computeOrthogonalLineTiles(10, 10, 13, 11, 44, 44), [
    [10, 10],
    [11, 10],
    [12, 10],
    [13, 10],
  ]);
  assert.deepEqual(computeOrthogonalLineTiles(10, 10, 11, 8, 44, 44), [
    [10, 8],
    [10, 9],
    [10, 10],
  ]);
  assert.equal(computeRectTiles(5, 5, 7, 6, 44, 44).length, 6);

  const wallDrag = getDragSelectionSummary('build_wall', 10, 10, 14, 11, 44, 44);
  assert.equal(wallDrag.tileCount, 5);
  assert.equal(wallDrag.costSummary, '15 Madera');

  const floorDrag = getDragSelectionSummary('build_floor', 5, 5, 7, 6, 44, 44);
  assert.equal(floorDrag.tileCount, 6);
  assert.equal(floorDrag.width, 3);
  assert.equal(floorDrag.height, 2);
  assert.equal(floorDrag.costSummary, '12 Tablones');

  const furnaceDrag = getDragSelectionSummary('build_furnace', 8, 8, 12, 12, 44, 44);
  assert.equal(furnaceDrag.tileCount, 1);
  assert.equal(furnaceDrag.costSummary, '1 Horno portátil');
});

test('bench rotation helpers cycle 4 cardinal orientations and HUD snapshot defaults rivers and thirst', () => {
  assert.equal(formatBenchRotationLabel(0), 'Sur');
  assert.equal(formatBenchRotationLabel(1), 'Este');
  assert.equal(formatBenchRotationLabel(2), 'Norte');
  assert.equal(formatBenchRotationLabel(3), 'Oeste');
  assert.equal(formatBenchRotationLabel(-1), 'Oeste');

  assert.equal(nextBenchRotation(0), 1);
  assert.equal(nextBenchRotation(1), 2);
  assert.equal(nextBenchRotation(2), 3);
  assert.equal(nextBenchRotation(3), 0);

  const hud = createInitialHudSnapshot();
  assert.equal(hud.riverTiles, 0);
  assert.equal(hud.benchPlacementRotation, 0);
  assert.equal(hud.thirstyColonists, 0);
});

test('OPFS save slot key normalization, timestamp formatting and metadata parser validate safely', () => {
  assert.equal(OPFS_SAVES_DIR, 'silt-raiz-saves');
  assert.equal(normalizeSaveSlotKey('  Colonia Río Áureo #1 '), 'colonia-rio-aureo-1');
  assert.equal(normalizeSaveSlotKey('***'), 'colonia');
  assert.match(formatSaveTimestampEs(Date.UTC(2026, 4, 10, 14, 5)), /\d{2}\/\d{2} \d{2}:\d{2}/);
  assert.equal(formatSaveTimestampEs(-1), 'Fecha desconocida');

  const validJson = JSON.stringify({
    slotId: 'valleverde',
    colonyName: 'Valleverde',
    biomeName: 'Continente Templado',
    mapSizeLabel: 'Mediano (44×44)',
    seed: 123456,
    cycle: 4,
    colonists: 6,
    savedAtMs: 1700000000000,
    payload: 'SILT_RAIZ_SAVE_V1\nMETA|123456',
  });
  const parsed = parseSaveSlotMeta(validJson);
  assert.ok(parsed);
  assert.equal(parsed?.colonyName, 'Valleverde');
  assert.equal(parsed?.cycle, 4);

  assert.equal(parseSaveSlotMeta('{invalid json'), null);
  assert.equal(parseSaveSlotMeta(JSON.stringify({ slotId: 'x', colonyName: 'Y', payload: 'BAD' })), null);
});

