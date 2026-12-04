/* tslint:disable */
/* eslint-disable */

/**
 * Fachada pública del motor compilado a WebAssembly e invocada desde React.
 */
export class ColonyEngine {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Cierra la selección actual de colono/objeto/cultivo/mesa/muro/suelo/estructura.
     */
    clear_selection(): void;
    /**
     * Inspecciona colonos, mesas, objetos del piso, estructuras, muros/puertas, props, cultivos o suelos al hacer clic.
     */
    click_screen(sx: number, sy: number): void;
    /**
     * Ejecuta la construcción/designación al soltar el arrastre (línea ortogonal, caja o loseta única).
     */
    commit_drag_brush(tool_code: number, x0: number, y0: number, x1: number, y1: number, crop_code: number): boolean;
    /**
     * Coloca un plano de Mesa del Carpintero bajo la posición en pantalla.
     */
    designate_carpenter_bench_screen(sx: number, sy: number): boolean;
    /**
     * Coloca un plano de puerta de madera transitable bajo la posición en pantalla.
     */
    designate_door_screen(sx: number, sy: number): boolean;
    /**
     * Coloca un plano de suelo de tablones de madera bajo la posición en pantalla.
     */
    designate_floor_screen(sx: number, sy: number): boolean;
    /**
     * Coloca un plano de Mesa de Cantero bajo la posición en pantalla.
     */
    designate_mason_bench_screen(sx: number, sy: number): boolean;
    /**
     * Coloca un plano de Horno de piedra (`is_statue=false`) o Estatua tallada (`is_statue=true`).
     */
    designate_structure_screen(sx: number, sy: number, is_statue: boolean): boolean;
    /**
     * Coloca un plano de pared de madera bajo la posición en pantalla.
     */
    designate_wall_screen(sx: number, sy: number): boolean;
    /**
     * Designa tala (mode=1), minado de menas (mode=2), corte de arbustos (mode=3) o desmarca (mode=0).
     */
    designate_work_screen(sx: number, sy: number, mode: number): boolean;
    /**
     * Compila y activa un nuevo script Lua 5.5.1 sobre el mundo en ejecución.
     */
    eval_lua(script: string): string;
    /**
     * Exporta la hoja de sprites Atlas en formato PNG válido desde Rust.
     */
    export_atlas_png(): Uint8Array;
    /**
     * Genera una miniatura .PNG para la pantalla de creación de partida.
     */
    export_preview_png(seed: number, size_code: number, biome_guide: number): Uint8Array;
    /**
     * Exporta el estado completo del mundo y su script Lua activo para almacenamiento en OPFS.
     */
    export_save_data(): string;
    /**
     * Exporta la vista cenital del mapa actual en formato PNG válido desde Rust.
     */
    export_world_png(): Uint8Array;
    /**
     * Devuelve la orientación actual de previsualización (0..=3) para mesas nuevas.
     */
    get_bench_rotation_preview(): number;
    /**
     * Devuelve la instantánea JSON del estado actual para el HUD React.
     */
    get_hud_json(): string;
    get_lua_source(): string;
    get_lua_version(): string;
    get_rust_version(): string;
    get_zoom(): number;
    /**
     * Restaura el mundo y su IA Lua desde datos previamente exportados para OPFS.
     */
    import_save_data(raw: string): boolean;
    /**
     * Inicializa un nuevo motor de colonia con semilla y resolución de framebuffer dadas.
     */
    constructor(seed: number, width: number, height: number);
    /**
     * Desplaza la cámara dentro de los límites válidos del mapa.
     */
    pan_camera(dx: number, dy: number): void;
    /**
     * Genera una zona de almacenamiento aleatoria sobre terreno firme.
     */
    place_random_storage_zone(): boolean;
    /**
     * Añade o resta encargos manuales a una Mesa artesanal.
     */
    queue_bench_order(bench_id: number, delta: number): boolean;
    /**
     * Regenera el mundo manteniendo tamaño y nombre de colonia con nueva semilla.
     */
    regenerate_seed(seed: number): void;
    /**
     * Renderiza el cuadro actual y devuelve una vista directa al framebuffer RGBA.
     */
    render_frame(): Uint8ClampedArray;
    /**
     * Redimensiona el framebuffer interno del renderizador por software.
     */
    resize(width: number, height: number): void;
    /**
     * Rota 90° en sentido horario una mesa artesanal (plano o construida) existente.
     */
    rotate_bench(bench_id: number): boolean;
    /**
     * Devuelve el índice de loseta X bajo las coordenadas de pantalla.
     */
    screen_to_tile_x(sx: number, sy: number): number;
    /**
     * Devuelve el índice de loseta Y bajo las coordenadas de pantalla.
     */
    screen_to_tile_y(sx: number, sy: number): number;
    /**
     * Selecciona un colono por su ID y centra la cámara en su posición actual.
     */
    select_colonist(id: number): void;
    /**
     * Cambia la receta activa de una Mesa del Carpintero o Cantero.
     */
    set_bench_recipe(bench_id: number, recipe_code: number): boolean;
    /**
     * Ajusta la orientación previa (0=Sur, 1=Este, 2=Norte, 3=Oeste) al emplazar mesas nuevas.
     */
    set_bench_rotation_preview(rot: number): void;
    /**
     * Centra la cámara en coordenadas absolutas del mundo.
     */
    set_camera(x: number, y: number): void;
    /**
     * Actualiza o cancela la previsualización de arrastre estilo RimWorld en el motor.
     */
    set_drag_preview(active: boolean, tool_code: number, x0: number, y0: number, x1: number, y1: number): void;
    /**
     * Cambia el cultivo seleccionado de una parcela o toda su zona conectada.
     */
    set_farm_zone_crop(tile_idx: number, crop_code: number, apply_connected: boolean): boolean;
    /**
     * Marca o actualiza una parcela de cultivo (`crop_code`: 0=Papas, 1=Zanahorias) bajo el puntero.
     */
    set_farm_zone_screen(sx: number, sy: number, crop_code: number): boolean;
    /**
     * Selecciona manualmente el nodo activo en el Árbol de Enfoque.
     */
    set_focus_target(node_id: number): boolean;
    /**
     * Cambia el criterio de elección del Líder (0=Fuerte, 1=Carismático, 2=Resistente).
     */
    set_leader_criterion(criterion_code: number): boolean;
    /**
     * Marca una parcela de tierra para plantar un brote de árbol (`species >= 4` infiere del bioma).
     */
    set_sapling_zone_screen(sx: number, sy: number, species: number): boolean;
    /**
     * Marca o elimina una celda de Zona de Almacenamiento bajo la posición en pantalla.
     */
    set_storage_zone_screen(sx: number, sy: number, active: boolean): boolean;
    /**
     * Ajusta el nivel de zoom acotado al rango pixel-perfect soportado.
     */
    set_zoom(z: number): void;
    /**
     * Crea una nueva colonia con nombre, tamaño de mapa (0..=3) y semilla aleatoria.
     */
    setup_colony(seed: number, size_code: number, colony_name: string): void;
    /**
     * Crea una nueva colonia permitiendo una guía opcional de bioma/terreno (0=Auto, 1..=6).
     */
    setup_colony_guided(seed: number, size_code: number, biome_guide: number, colony_name: string): void;
    /**
     * Avanza la simulación física y ejecuta la IA Lua 5.5.1 cada 0.25s simulados.
     */
    step(dt: number): void;
    /**
     * Alterna fabricación automática continua en una Mesa artesanal.
     */
    toggle_bench_auto(bench_id: number): boolean;
    /**
     * Activa o desactiva una profesión en un colono (máximo 5 profesiones).
     */
    toggle_colonist_profession(colonist_id: number, prof_code: number): boolean;
    /**
     * Alterna el progreso automático del Árbol de Enfoque.
     */
    toggle_focus_auto(): boolean;
}

/**
 * Genera una previsualización PNG rápida del mundo sin instanciar aún la partida.
 */
export function preview_world_png(seed: number, size_code: number, biome_guide: number): Uint8Array;

/**
 * Invoca el puntero de función protegido pasado desde JS por `__siltLuaCall`.
 */
export function wasm_call_lua_pfunc(f: number, l: number, ud: number): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_colonyengine_free: (a: number, b: number) => void;
    readonly colonyengine_clear_selection: (a: number) => void;
    readonly colonyengine_click_screen: (a: number, b: number, c: number) => void;
    readonly colonyengine_commit_drag_brush: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => number;
    readonly colonyengine_designate_carpenter_bench_screen: (a: number, b: number, c: number) => number;
    readonly colonyengine_designate_door_screen: (a: number, b: number, c: number) => number;
    readonly colonyengine_designate_floor_screen: (a: number, b: number, c: number) => number;
    readonly colonyengine_designate_mason_bench_screen: (a: number, b: number, c: number) => number;
    readonly colonyengine_designate_structure_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_designate_wall_screen: (a: number, b: number, c: number) => number;
    readonly colonyengine_designate_work_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_eval_lua: (a: number, b: number, c: number) => [number, number];
    readonly colonyengine_export_atlas_png: (a: number) => [number, number];
    readonly colonyengine_export_preview_png: (a: number, b: number, c: number, d: number) => [number, number];
    readonly colonyengine_export_save_data: (a: number) => [number, number];
    readonly colonyengine_export_world_png: (a: number) => [number, number];
    readonly colonyengine_get_bench_rotation_preview: (a: number) => number;
    readonly colonyengine_get_hud_json: (a: number) => [number, number];
    readonly colonyengine_get_lua_source: (a: number) => [number, number];
    readonly colonyengine_get_lua_version: (a: number) => [number, number];
    readonly colonyengine_get_rust_version: (a: number) => [number, number];
    readonly colonyengine_get_zoom: (a: number) => number;
    readonly colonyengine_import_save_data: (a: number, b: number, c: number) => number;
    readonly colonyengine_new: (a: number, b: number, c: number) => number;
    readonly colonyengine_pan_camera: (a: number, b: number, c: number) => void;
    readonly colonyengine_place_random_storage_zone: (a: number) => number;
    readonly colonyengine_queue_bench_order: (a: number, b: number, c: number) => number;
    readonly colonyengine_regenerate_seed: (a: number, b: number) => void;
    readonly colonyengine_render_frame: (a: number) => any;
    readonly colonyengine_resize: (a: number, b: number, c: number) => void;
    readonly colonyengine_rotate_bench: (a: number, b: number) => number;
    readonly colonyengine_screen_to_tile_x: (a: number, b: number, c: number) => number;
    readonly colonyengine_screen_to_tile_y: (a: number, b: number, c: number) => number;
    readonly colonyengine_select_colonist: (a: number, b: number) => void;
    readonly colonyengine_set_bench_recipe: (a: number, b: number, c: number) => number;
    readonly colonyengine_set_bench_rotation_preview: (a: number, b: number) => void;
    readonly colonyengine_set_camera: (a: number, b: number, c: number) => void;
    readonly colonyengine_set_drag_preview: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly colonyengine_set_farm_zone_crop: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_set_farm_zone_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_set_focus_target: (a: number, b: number) => number;
    readonly colonyengine_set_leader_criterion: (a: number, b: number) => number;
    readonly colonyengine_set_sapling_zone_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_set_storage_zone_screen: (a: number, b: number, c: number, d: number) => number;
    readonly colonyengine_set_zoom: (a: number, b: number) => void;
    readonly colonyengine_setup_colony: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly colonyengine_setup_colony_guided: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly colonyengine_step: (a: number, b: number) => void;
    readonly colonyengine_toggle_bench_auto: (a: number, b: number) => number;
    readonly colonyengine_toggle_colonist_profession: (a: number, b: number, c: number) => number;
    readonly colonyengine_toggle_focus_auto: (a: number) => number;
    readonly preview_world_png: (a: number, b: number, c: number) => [number, number];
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
