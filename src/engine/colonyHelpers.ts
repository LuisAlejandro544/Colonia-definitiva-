// colonyHelpers.ts — Validadores puros, generadores de semilla y formateadores de estado.
// Desacopla reglas de recetas, semillas, profesiones, estadísticas y ciclo del día.

import {
  ALL_CRAFT_RECIPES,
  CraftRecipeCode,
  CropKindCode,
  MAX_COLONIST_PROFESSIONS,
  RANDOM_COLONY_NAMES,
} from './colonyConstants';
import type { ColonistStatsHud } from './hudTypes';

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

/** Valida si se puede activar/desactivar una profesión sin superar el máximo permitido (5) ni quedar en 0. */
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

/** Genera una semilla aleatoria no fija combinando entropía criptográfica y reloj de alta precisión. */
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

/** Limpia espacios y acota la longitud del nombre de la colonia. */
export function sanitizeColonyName(raw: string, fallback = 'Valleverde'): string {
  const cleaned = raw.replace(/[\r\n\t]+/g, ' ').trim().slice(0, 28);
  return cleaned.length > 0 ? cleaned : fallback;
}

/** Selecciona aleatoriamente un nombre base para una colonia nueva. */
export function pickRandomColonyName(): string {
  const idx = generateCryptoRandomSeed() % RANDOM_COLONY_NAMES.length;
  return RANDOM_COLONY_NAMES[idx];
}

/** Extrae dígitos válidos de una entrada de semilla y aplica respaldo seguro si es inválida. */
export function sanitizeSeedInput(raw: string, fallback = 48201): number {
  const digits = raw.replace(/\D/g, '');
  if (!digits) return fallback;
  const parsed = Number.parseInt(digits.slice(0, 9), 10);
  if (!Number.isFinite(parsed) || parsed <= 0) return fallback;
  return parsed;
}

/** Traduce el avance normalizado del día (0..1) a una etiqueta legible del HUD. */
export function formatDayPhaseLabel(timeOfDay: number): string {
  const t = ((timeOfDay % 1) + 1) % 1;
  if (t < 0.25) return 'Alba';
  if (t < 0.6) return 'Día';
  if (t < 0.82) return 'Ocaso';
  return 'Penumbra';
}

/** Orientaciones cardinales válidas (0=Sur, 1=Este, 2=Norte, 3=Oeste) para mesas artesanales. */
export type BenchRotationCode = 0 | 1 | 2 | 3;

/** Etiquetas en español para las cuatro orientaciones de Mesa de Carpintero y Mesa de Cantero. */
export const BENCH_ROTATION_LABELS = ['Sur', 'Este', 'Norte', 'Oeste'] as const;

/** Devuelve el nombre cardinal en español correspondiente a un código de rotación de mesa. */
export function formatBenchRotationLabel(rot: number): string {
  const normalized = ((Math.trunc(rot) % 4) + 4) % 4;
  return BENCH_ROTATION_LABELS[normalized];
}

/** Avanza 90° en sentido horario la orientación de una mesa artesanal (0 -> 1 -> 2 -> 3 -> 0). */
export function nextBenchRotation(rot: number): BenchRotationCode {
  return (((Math.trunc(rot) % 4) + 4 + 1) % 4) as BenchRotationCode;
}

