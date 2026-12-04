// wasmBridge.ts — Cargador asíncrono por fases del módulo WebAssembly (Rust 1.100.1 + Lua 5.5.1).
// Registra el trampolín de excepciones de Lua en globalThis antes de instanciar ColonyEngine.

import initWasm, {
  ColonyEngine,
  preview_world_png,
  wasm_call_lua_pfunc,
} from '../wasm-pkg/silt_raiz_engine.js';
import type { BiomeGuideCode, ColonyHudSnapshot, MapSizeCode } from './gameState';

export interface LoadPhaseInfo {
  progress: number;
  label: string;
}

export interface EngineBundle {
  engine: ColonyEngine;
  rustVersion: string;
  luaVersion: string;
}

export async function bootColonyEngine(
  seed: number,
  width: number,
  height: number,
  onPhase: (info: LoadPhaseInfo) => void
): Promise<EngineBundle> {
  onPhase({ progress: 18, label: 'Cargando binario WebAssembly (Rust 1.100.1)...' });
  await initWasm();

  // Registrar el trampolín requerido por Lua 5.5.1 en wasm32 para capturar errores lua_pcall
  (globalThis as unknown as { __siltLuaCall?: typeof wasm_call_lua_pfunc }).__siltLuaCall =
    wasm_call_lua_pfunc;

  onPhase({ progress: 52, label: 'Inicializando VM Lua 5.5.1 y biomas...' });
  await new Promise((r) => setTimeout(r, 40));

  onPhase({ progress: 82, label: 'Sintetizando atlas pixel art 64×64 y 48×48...' });
  const engine = new ColonyEngine(seed, width, height);

  onPhase({ progress: 100, label: 'Mundo procedural listo en vista centinela' });
  return {
    engine,
    rustVersion: engine.get_rust_version(),
    luaVersion: engine.get_lua_version(),
  };
}

/** Genera una miniatura .PNG procedural para una semilla, tamaño y guía de terreno dada. */
export function renderWorldPreviewPng(
  seed: number,
  sizeCode: MapSizeCode,
  biomeGuide: BiomeGuideCode
): Uint8Array {
  return preview_world_png(seed >>> 0, sizeCode, biomeGuide);
}

/** Deserializa la instantánea JSON emitida por Rust WASM asegurando campos opcionales del HUD. */
export function parseHudSnapshot(engine: ColonyEngine): ColonyHudSnapshot {
  const parsed = JSON.parse(engine.get_hud_json()) as ColonyHudSnapshot;
  return {
    ...parsed,
    riverTiles: parsed.riverTiles ?? 0,
    benchPlacementRotation: parsed.benchPlacementRotation ?? 0,
    thirstyColonists: parsed.thirstyColonists ?? 0,
    selected: parsed.selected
      ? {
          ...parsed.selected,
          hydration: parsed.selected.hydration ?? 1,
        }
      : null,
    selectedBench: parsed.selectedBench
      ? {
          ...parsed.selectedBench,
          rotation: parsed.selectedBench.rotation ?? 0,
          rotationLabel: parsed.selectedBench.rotationLabel ?? 'Sur',
          buildDelivered: parsed.selectedBench.buildDelivered ?? 0,
          buildRequired: parsed.selectedBench.buildRequired ?? 0,
          craftInputStock: parsed.selectedBench.craftInputStock ?? 0,
          craftInputRequired: parsed.selectedBench.craftInputRequired ?? 0,
          craftInputLabel: parsed.selectedBench.craftInputLabel ?? '',
        }
      : null,
    selectedObject: parsed.selectedObject
      ? {
          ...parsed.selectedObject,
          materialStatus: parsed.selectedObject.materialStatus ?? null,
        }
      : null,
  };
}
