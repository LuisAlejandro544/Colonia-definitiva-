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

export type ZoneBrushMode =
  | 'inspect'
  | 'add_zone'
  | 'remove_zone'
  | 'designate_chop'
  | 'designate_mine';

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
  maxProfessions: number;
  professions: ColonistProfessionHud[];
}

export interface ColonyHudSnapshot {
  seed: number;
  colonyName: string;
  biomeName: string;
  mapSizeCode: MapSizeCode;
  mapSizeLabel: string;
  gridW: number;
  gridH: number;
  wood: number;
  stone: number;
  food: number;
  looseItems: number;
  storedItems: number;
  storageCells: number;
  designatedTrees: number;
  designatedOres: number;
  cycle: number;
  timeOfDay: number;
  colonists: number;
  refugeX: number;
  refugeY: number;
  camX: number;
  camY: number;
  zoom: number;
  selected: SelectedColonistHud | null;
  luaLogs: string[];
  luaError: string | null;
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
