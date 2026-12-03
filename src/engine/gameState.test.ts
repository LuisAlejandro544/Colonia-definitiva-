// gameState.test.ts — Pruebas unitarias puras en Node para validar semilla aleatoria, tamaños y coordenadas.

import assert from 'node:assert/strict';
import test from 'node:test';
import {
  ALL_PROFESSIONS,
  CROP_OPTIONS,
  MAP_SIZE_OPTIONS,
  MAX_COLONIST_PROFESSIONS,
  WOOD_WALL_COST,
  canToggleProfession,
  clientToFramebufferCoords,
  computeInternalResolution,
  createInitialHudSnapshot,
  formatDayPhaseLabel,
  generateCryptoRandomSeed,
  isPortraitWarningNeeded,
  requestLandscapeFullscreen,
  sanitizeColonyName,
  sanitizeSeedInput,
} from './gameState.ts';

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

test('CROP_OPTIONS defines Papas and Zanahorias and wooden wall cost', () => {
  assert.deepEqual(
    CROP_OPTIONS.map((c) => [c.code, c.label]),
    [
      [0, 'Papas'],
      [1, 'Zanahorias'],
    ]
  );
  assert.equal(WOOD_WALL_COST, 3);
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

test('createInitialHudSnapshot initializes biome wood species, sticks, and designations', () => {
  const hud = createInitialHudSnapshot();
  assert.equal(hud.cameraBiome, 'Bosque de Roble');
  assert.equal(hud.woodOak, 0);
  assert.equal(hud.woodPine, 0);
  assert.equal(hud.woodWillow, 0);
  assert.equal(hud.woodPalm, 0);
  assert.equal(hud.sticks, 0);
  assert.equal(hud.designatedShrubs, 0);
});
