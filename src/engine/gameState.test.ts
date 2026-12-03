// gameState.test.ts — Pruebas unitarias puras en Node para validar semilla aleatoria, tamaños y coordenadas.

import assert from 'node:assert/strict';
import test from 'node:test';
import {
  ALL_PROFESSIONS,
  CARPENTER_RECIPES,
  CROP_OPTIONS,
  LEADER_CRITERIA,
  MAP_SIZE_OPTIONS,
  MAX_COLONIST_PROFESSIONS,
  PLANK_FLOOR_COST,
  WOOD_BENCH_COST,
  WOOD_DOOR_PLANK_COST,
  WOOD_WALL_COST,
  canCraftRecipe,
  canPlantCropWithSeeds,
  canToggleProfession,
  clientToFramebufferCoords,
  computeInternalResolution,
  createInitialHudSnapshot,
  formatColonistStatSummary,
  formatDayPhaseLabel,
  formatSeedSummary,
  generateCryptoRandomSeed,
  isPortraitWarningNeeded,
  requestLandscapeFullscreen,
  sanitizeColonyName,
  sanitizeSeedInput,
} from './gameState.ts';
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

test('MAP_SIZE_OPTIONS defines Pequeno, Mediano, Grande and Coloso', () => {
  assert.deepEqual(
    MAP_SIZE_OPTIONS.map((o) => [o.label, o.tiles]),
    [
      ['Pequeño', 32],
      ['Mediano', 44],
      ['Grande', 64],
      ['Coloso', 88],
    ]
  );
});

test('ALL_PROFESSIONS exposes the 7 professions and enforces max 5 per colonist', () => {
  assert.deepEqual(
    ALL_PROFESSIONS.map((p) => p.label),
    ['Leñador', 'Minero', 'Granjero', 'Médico', 'Transportador', 'Constructor', 'Cocinero']
  );
  assert.equal(MAX_COLONIST_PROFESSIONS, 5);
  assert.equal(canToggleProfession(4, false), true);
  assert.equal(canToggleProfession(5, false), false);
  assert.equal(canToggleProfession(5, true), true);
  assert.equal(canToggleProfession(1, true), false);
});

test('CROP_OPTIONS and carpentry construction costs match engine constants', () => {
  assert.deepEqual(
    CROP_OPTIONS.map((c) => [c.code, c.label]),
    [
      [0, 'Papas'],
      [1, 'Zanahorias'],
    ]
  );
  assert.equal(WOOD_WALL_COST, 3);
  assert.equal(WOOD_BENCH_COST, 6);
  assert.equal(PLANK_FLOOR_COST, 2);
  assert.equal(WOOD_DOOR_PLANK_COST, 3);
  assert.deepEqual(
    CARPENTER_RECIPES.map((r) => r.shortLabel),
    ['Tablones', 'Vasos', 'Cubos', 'Puertas', 'Barriles']
  );
});

test('canCraftRecipe checks raw wood vs planks stock accurately', () => {
  assert.equal(canCraftRecipe(0, 2, 0), true);
  assert.equal(canCraftRecipe(0, 1, 10), false);
  assert.equal(canCraftRecipe(1, 0, 1), true);
  assert.equal(canCraftRecipe(2, 10, 1), false);
  assert.equal(canCraftRecipe(3, 0, 3), true);
  assert.equal(canCraftRecipe(4, 0, 3), true);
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
