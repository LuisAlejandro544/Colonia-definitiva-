/* tslint:disable */
/* eslint-disable */

export class ColonyEngine {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Cierra la selección actual de colono/objeto/cultivo
     */
    clear_selection(): void;
    /**
     * Inspecciona colonos o zonas de cultivo al hacer clic; si hace clic afuera, cierra inspectores
     */
    click_screen(sx: number, sy: number): void;
    /**
     * Coloca un plano de pared de madera bajo la posición en pantalla
     */
    designate_wall_screen(sx: number, sy: number): boolean;
    /**
     * Designa tala (mode=1), minado de menas (mode=2), corte de arbustos (mode=3) o desmarca (mode=0)
     */
    designate_work_screen(sx: number, sy: number, mode: number): boolean;
    eval_lua(script: string): string;
    export_atlas_png(): Uint8Array;
    export_world_png(): Uint8Array;
    get_hud_json(): string;
    get_lua_source(): string;
    get_lua_version(): string;
    get_rust_version(): string;
    get_zoom(): number;
    constructor(seed: number, width: number, height: number);
    pan_camera(dx: number, dy: number): void;
    /**
     * Genera una zona de almacenamiento aleatoria sobre terreno firme
     */
    place_random_storage_zone(): boolean;
    regenerate_seed(seed: number): void;
    render_frame(): Uint8ClampedArray;
    resize(width: number, height: number): void;
    select_colonist(id: number): void;
    set_camera(x: number, y: number): void;
    /**
     * Cambia el cultivo seleccionado de una parcela o toda su zona conectada
     */
    set_farm_zone_crop(tile_idx: number, crop_code: number, apply_connected: boolean): boolean;
    /**
     * Marca o actualiza una parcela de cultivo (crop_code: 0=Papas, 1=Zanahorias) bajo el puntero
     */
    set_farm_zone_screen(sx: number, sy: number, crop_code: number): boolean;
    /**
     * Marca o elimina una celda de Zona de Almacenamiento bajo la posición en pantalla
     */
    set_storage_zone_screen(sx: number, sy: number, active: boolean): boolean;
    set_zoom(z: number): void;
    /**
     * Crea una nueva colonia con nombre, tamaño de mapa (0..=3) y semilla aleatoria
     */
    setup_colony(seed: number, size_code: number, colony_name: string): void;
    step(dt: number): void;
    /**
     * Activa o desactiva una profesión en un colono (máximo 5 profesiones)
     */
    toggle_colonist_profession(colonist_id: number, prof_code: number): boolean;
}

export function wasm_call_lua_pfunc(f: number, l: number, ud: number): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_colonyengine_free: (a: number, b: number) => void;
    readonly colonyengine_clear_selection: (a: number) => void;
    readonly colonyengine_click_screen: (a: number, b: number, c: number) => void;
    readonly colonyengine_designate_wall_screen: (a: number, b: number, c: number) => number;
    readonly colonyengine_designate_work_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_eval_lua: (a: number, b: number, c: number) => [number, number];
    readonly colonyengine_export_atlas_png: (a: number) => [number, number];
    readonly colonyengine_export_world_png: (a: number) => [number, number];
    readonly colonyengine_get_hud_json: (a: number) => [number, number];
    readonly colonyengine_get_lua_source: (a: number) => [number, number];
    readonly colonyengine_get_lua_version: (a: number) => [number, number];
    readonly colonyengine_get_rust_version: (a: number) => [number, number];
    readonly colonyengine_get_zoom: (a: number) => number;
    readonly colonyengine_new: (a: number, b: number, c: number) => number;
    readonly colonyengine_pan_camera: (a: number, b: number, c: number) => void;
    readonly colonyengine_place_random_storage_zone: (a: number) => number;
    readonly colonyengine_regenerate_seed: (a: number, b: number) => void;
    readonly colonyengine_render_frame: (a: number) => any;
    readonly colonyengine_resize: (a: number, b: number, c: number) => void;
    readonly colonyengine_select_colonist: (a: number, b: number) => void;
    readonly colonyengine_set_camera: (a: number, b: number, c: number) => void;
    readonly colonyengine_set_farm_zone_crop: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_set_farm_zone_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_set_storage_zone_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_set_zoom: (a: number, b: number) => void;
    readonly colonyengine_setup_colony: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly colonyengine_step: (a: number, b: number) => void;
    readonly colonyengine_toggle_colonist_profession: (a: number, b: number, c: number) => number;
    readonly rust_abort: () => void;
    readonly rust_alloc: (a: number) => number;
    readonly rust_f64_acos: (a: number) => number;
    readonly rust_f64_asin: (a: number) => number;
    readonly rust_f64_atan: (a: number) => number;
    readonly rust_f64_atan2: (a: number, b: number) => number;
    readonly rust_f64_ceil: (a: number) => number;
    readonly rust_f64_cos: (a: number) => number;
    readonly rust_f64_exp: (a: number) => number;
    readonly rust_f64_floor: (a: number) => number;
    readonly rust_f64_fmod: (a: number, b: number) => number;
    readonly rust_f64_ln: (a: number) => number;
    readonly rust_f64_log10: (a: number) => number;
    readonly rust_f64_log2: (a: number) => number;
    readonly rust_f64_pow: (a: number, b: number) => number;
    readonly rust_f64_round: (a: number) => number;
    readonly rust_f64_sin: (a: number) => number;
    readonly rust_f64_sqrt: (a: number) => number;
    readonly rust_f64_tan: (a: number) => number;
    readonly rust_f64_trunc: (a: number) => number;
    readonly rust_free: (a: number) => void;
    readonly rust_lua_log: (a: number, b: number) => void;
    readonly rust_realloc: (a: number, b: number) => number;
    readonly wasm_lua_throw: (a: number) => void;
    readonly wasm_lua_try: (a: number, b: number, c: number, d: number) => void;
    readonly wasm_call_lua_pfunc: (a: number, b: number, c: number) => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
