// opfsStorage.ts — Persistencia local de colonias en Origin Private File System (OPFS).
// Provee serialización de ranuras de guardado con metadatos en español y helpers puros testeables.

/** Directorio raíz dentro de OPFS donde se almacenan las colonias guardadas. */
export const OPFS_SAVES_DIR = 'silt-raiz-saves';

/** Metadatos completos de una ranura guardada en OPFS junto con la carga útil del motor. */
export interface SavedColonySlotMeta {
  slotId: string;
  colonyName: string;
  biomeName: string;
  mapSizeLabel: string;
  seed: number;
  cycle: number;
  colonists: number;
  savedAtMs: number;
  payload: string;
}

/** Datos de entrada para crear o sobrescribir una ranura de guardado en OPFS. */
export interface SaveColonyInput {
  slotName?: string;
  colonyName: string;
  biomeName: string;
  mapSizeLabel: string;
  seed: number;
  cycle: number;
  colonists: number;
  payload: string;
}

/** Normaliza un nombre de ranura hacia un identificador de archivo seguro para OPFS. */
export function normalizeSaveSlotKey(rawName: string): string {
  const withoutDiacritics = rawName
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();
  const slug = withoutDiacritics
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 36);
  return slug.length > 0 ? slug : 'colonia';
}

/** Formatea una marca de tiempo en milisegundos como fecha corta legible en español. */
export function formatSaveTimestampEs(savedAtMs: number): string {
  if (!Number.isFinite(savedAtMs) || savedAtMs <= 0) {
    return 'Fecha desconocida';
  }
  const date = new Date(savedAtMs);
  if (Number.isNaN(date.getTime())) {
    return 'Fecha desconocida';
  }
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${pad(date.getDate())}/${pad(date.getMonth() + 1)} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** Valida y deserializa el JSON de una ranura de guardado; devuelve null si está corrupto. */
export function parseSaveSlotMeta(rawJson: string): SavedColonySlotMeta | null {
  if (typeof rawJson !== 'string' || !rawJson.trim()) {
    return null;
  }
  try {
    const parsed = JSON.parse(rawJson) as Record<string, unknown>;
    if (!parsed || typeof parsed !== 'object') return null;

    const slotId = typeof parsed.slotId === 'string' ? parsed.slotId.trim() : '';
    const colonyName = typeof parsed.colonyName === 'string' ? parsed.colonyName.trim() : '';
    const biomeName = typeof parsed.biomeName === 'string' ? parsed.biomeName : 'Bioma mixto';
    const mapSizeLabel = typeof parsed.mapSizeLabel === 'string' ? parsed.mapSizeLabel : 'Mediano';
    const seed = typeof parsed.seed === 'number' && Number.isFinite(parsed.seed) ? parsed.seed : 0;
    const cycle = typeof parsed.cycle === 'number' && Number.isFinite(parsed.cycle) ? parsed.cycle : 1;
    const colonists =
      typeof parsed.colonists === 'number' && Number.isFinite(parsed.colonists)
        ? parsed.colonists
        : 0;
    const savedAtMs =
      typeof parsed.savedAtMs === 'number' && Number.isFinite(parsed.savedAtMs)
        ? parsed.savedAtMs
        : 0;
    const payload = typeof parsed.payload === 'string' ? parsed.payload : '';

    if (!slotId || !colonyName || !payload.startsWith('SILT_RAIZ_SAVE_V1')) {
      return null;
    }

    return {
      slotId,
      colonyName,
      biomeName,
      mapSizeLabel,
      seed,
      cycle,
      colonists,
      savedAtMs,
      payload,
    };
  } catch {
    return null;
  }
}

/** Indica si el navegador actual expone la API estándar de Origin Private File System (OPFS). */
export function isOpfsSupported(): boolean {
  return (
    typeof navigator !== 'undefined' &&
    Boolean(navigator.storage) &&
    typeof navigator.storage.getDirectory === 'function'
  );
}

/** Obtiene (o crea) la carpeta de guardados dentro de OPFS. */
async function getSavesDirectory(): Promise<FileSystemDirectoryHandle> {
  const root = await navigator.storage.getDirectory();
  return root.getDirectoryHandle(OPFS_SAVES_DIR, { create: true });
}

/** Lista todas las colonias guardadas en OPFS ordenadas de más reciente a más antigua. */
export async function listColonySaves(): Promise<SavedColonySlotMeta[]> {
  if (!isOpfsSupported()) return [];
  try {
    const dir = await getSavesDirectory();
    const entries = (
      dir as FileSystemDirectoryHandle & {
        values: () => AsyncIterable<FileSystemHandle>;
      }
    ).values();
    const saves: SavedColonySlotMeta[] = [];
    for await (const handle of entries) {
      if (handle.kind !== 'file' || !handle.name.endsWith('.json')) continue;
      const file = await (handle as FileSystemFileHandle).getFile();
      const text = await file.text();
      const meta = parseSaveSlotMeta(text);
      if (meta) {
        saves.push(meta);
      }
    }
    saves.sort((a, b) => b.savedAtMs - a.savedAtMs);
    return saves;
  } catch {
    return [];
  }
}

/** Guarda o actualiza una ranura de colonia en OPFS con fecha actual y retorna sus metadatos. */
export async function saveColonyToOpfs(input: SaveColonyInput): Promise<SavedColonySlotMeta> {
  if (!isOpfsSupported()) {
    throw new Error('Este navegador no soporta almacenamiento local OPFS.');
  }
  const slotId = normalizeSaveSlotKey(input.slotName || input.colonyName);
  const meta: SavedColonySlotMeta = {
    slotId,
    colonyName: input.colonyName.trim() || 'Colonia',
    biomeName: input.biomeName,
    mapSizeLabel: input.mapSizeLabel,
    seed: input.seed,
    cycle: input.cycle,
    colonists: input.colonists,
    savedAtMs: Date.now(),
    payload: input.payload,
  };
  const dir = await getSavesDirectory();
  const fileHandle = await dir.getFileHandle(`${slotId}.json`, { create: true });
  const writable = await fileHandle.createWritable();
  await writable.write(JSON.stringify(meta));
  await writable.close();
  return meta;
}

/** Lee y valida una ranura específica almacenada en OPFS. */
export async function loadColonyFromOpfs(slotId: string): Promise<SavedColonySlotMeta | null> {
  if (!isOpfsSupported()) return null;
  try {
    const safeId = normalizeSaveSlotKey(slotId);
    const dir = await getSavesDirectory();
    const fileHandle = await dir.getFileHandle(`${safeId}.json`);
    const file = await fileHandle.getFile();
    const text = await file.text();
    return parseSaveSlotMeta(text);
  } catch {
    return null;
  }
}

/** Elimina permanentemente una ranura guardada en OPFS. */
export async function deleteColonyFromOpfs(slotId: string): Promise<boolean> {
  if (!isOpfsSupported()) return false;
  try {
    const safeId = normalizeSaveSlotKey(slotId);
    const dir = await getSavesDirectory();
    await dir.removeEntry(`${safeId}.json`);
    return true;
  } catch {
    return false;
  }
}
