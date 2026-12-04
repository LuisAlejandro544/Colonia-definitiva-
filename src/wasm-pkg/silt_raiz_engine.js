/* @ts-self-types="./silt_raiz_engine.d.ts" */
import { wasm_lua_throw_js, wasm_lua_try_js } from './snippets/silt-raiz-engine-c76bddd38bcd8429/inline0.js';


/**
 * Fachada pública del motor compilado a WebAssembly e invocada desde React.
 */
export class ColonyEngine {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ColonyEngineFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_colonyengine_free(ptr, 0);
    }
    /**
     * Cierra la selección actual de colono/objeto/cultivo/mesa/muro/suelo/estructura.
     */
    clear_selection() {
        wasm.colonyengine_clear_selection(this.__wbg_ptr);
    }
    /**
     * Inspecciona colonos, mesas, objetos del piso, estructuras, muros/puertas, props, cultivos o suelos al hacer clic.
     * @param {number} sx
     * @param {number} sy
     */
    click_screen(sx, sy) {
        wasm.colonyengine_click_screen(this.__wbg_ptr, sx, sy);
    }
    /**
     * Ejecuta la construcción/designación al soltar el arrastre (línea ortogonal, caja o loseta única).
     * @param {number} tool_code
     * @param {number} x0
     * @param {number} y0
     * @param {number} x1
     * @param {number} y1
     * @param {number} crop_code
     * @returns {boolean}
     */
    commit_drag_brush(tool_code, x0, y0, x1, y1, crop_code) {
        const ret = wasm.colonyengine_commit_drag_brush(this.__wbg_ptr, tool_code, x0, y0, x1, y1, crop_code);
        return ret !== 0;
    }
    /**
     * Coloca un plano de Mesa del Carpintero bajo la posición en pantalla.
     * @param {number} sx
     * @param {number} sy
     * @returns {boolean}
     */
    designate_carpenter_bench_screen(sx, sy) {
        const ret = wasm.colonyengine_designate_carpenter_bench_screen(this.__wbg_ptr, sx, sy);
        return ret !== 0;
    }
    /**
     * Coloca un plano de puerta de madera transitable bajo la posición en pantalla.
     * @param {number} sx
     * @param {number} sy
     * @returns {boolean}
     */
    designate_door_screen(sx, sy) {
        const ret = wasm.colonyengine_designate_door_screen(this.__wbg_ptr, sx, sy);
        return ret !== 0;
    }
    /**
     * Coloca un plano de suelo de tablones de madera bajo la posición en pantalla.
     * @param {number} sx
     * @param {number} sy
     * @returns {boolean}
     */
    designate_floor_screen(sx, sy) {
        const ret = wasm.colonyengine_designate_floor_screen(this.__wbg_ptr, sx, sy);
        return ret !== 0;
    }
    /**
     * Coloca un plano de Mesa de Cantero bajo la posición en pantalla.
     * @param {number} sx
     * @param {number} sy
     * @returns {boolean}
     */
    designate_mason_bench_screen(sx, sy) {
        const ret = wasm.colonyengine_designate_mason_bench_screen(this.__wbg_ptr, sx, sy);
        return ret !== 0;
    }
    /**
     * Coloca un plano de Horno de piedra (`is_statue=false`) o Estatua tallada (`is_statue=true`).
     * @param {number} sx
     * @param {number} sy
     * @param {boolean} is_statue
     * @returns {boolean}
     */
    designate_structure_screen(sx, sy, is_statue) {
        const ret = wasm.colonyengine_designate_structure_screen(this.__wbg_ptr, sx, sy, is_statue);
        return ret !== 0;
    }
    /**
     * Coloca un plano de pared de madera bajo la posición en pantalla.
     * @param {number} sx
     * @param {number} sy
     * @returns {boolean}
     */
    designate_wall_screen(sx, sy) {
        const ret = wasm.colonyengine_designate_wall_screen(this.__wbg_ptr, sx, sy);
        return ret !== 0;
    }
    /**
     * Designa tala (mode=1), minado de menas (mode=2), corte de arbustos (mode=3) o desmarca (mode=0).
     * @param {number} sx
     * @param {number} sy
     * @param {number} mode
     * @returns {boolean}
     */
    designate_work_screen(sx, sy, mode) {
        const ret = wasm.colonyengine_designate_work_screen(this.__wbg_ptr, sx, sy, mode);
        return ret !== 0;
    }
    /**
     * Compila y activa un nuevo script Lua 5.5.1 sobre el mundo en ejecución.
     * @param {string} script
     * @returns {string}
     */
    eval_lua(script) {
        let deferred2_0;
        let deferred2_1;
        try {
            const ptr0 = passStringToWasm0(script, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len0 = WASM_VECTOR_LEN;
            const ret = wasm.colonyengine_eval_lua(this.__wbg_ptr, ptr0, len0);
            deferred2_0 = ret[0];
            deferred2_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
        }
    }
    /**
     * Exporta la hoja de sprites Atlas en formato PNG válido desde Rust.
     * @returns {Uint8Array}
     */
    export_atlas_png() {
        const ret = wasm.colonyengine_export_atlas_png(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * Genera una miniatura .PNG para la pantalla de creación de partida.
     * @param {number} seed
     * @param {number} size_code
     * @param {number} biome_guide
     * @returns {Uint8Array}
     */
    export_preview_png(seed, size_code, biome_guide) {
        const ret = wasm.colonyengine_export_preview_png(this.__wbg_ptr, seed, size_code, biome_guide);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * Exporta el estado completo del mundo y su script Lua activo para almacenamiento en OPFS.
     * @returns {string}
     */
    export_save_data() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.colonyengine_export_save_data(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Exporta la vista cenital del mapa actual en formato PNG válido desde Rust.
     * @returns {Uint8Array}
     */
    export_world_png() {
        const ret = wasm.colonyengine_export_world_png(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * Devuelve la orientación actual de previsualización (0..=3) para mesas nuevas.
     * @returns {number}
     */
    get_bench_rotation_preview() {
        const ret = wasm.colonyengine_get_bench_rotation_preview(this.__wbg_ptr);
        return ret;
    }
    /**
     * Devuelve la instantánea JSON del estado actual para el HUD React.
     * @returns {string}
     */
    get_hud_json() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.colonyengine_get_hud_json(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @returns {string}
     */
    get_lua_source() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.colonyengine_get_lua_source(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @returns {string}
     */
    get_lua_version() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.colonyengine_get_lua_version(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @returns {string}
     */
    get_rust_version() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.colonyengine_get_rust_version(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @returns {number}
     */
    get_zoom() {
        const ret = wasm.colonyengine_get_zoom(this.__wbg_ptr);
        return ret;
    }
    /**
     * Restaura el mundo y su IA Lua desde datos previamente exportados para OPFS.
     * @param {string} raw
     * @returns {boolean}
     */
    import_save_data(raw) {
        const ptr0 = passStringToWasm0(raw, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.colonyengine_import_save_data(this.__wbg_ptr, ptr0, len0);
        return ret !== 0;
    }
    /**
     * Inicializa un nuevo motor de colonia con semilla y resolución de framebuffer dadas.
     * @param {number} seed
     * @param {number} width
     * @param {number} height
     */
    constructor(seed, width, height) {
        const ret = wasm.colonyengine_new(seed, width, height);
        this.__wbg_ptr = ret;
        ColonyEngineFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Desplaza la cámara dentro de los límites válidos del mapa.
     * @param {number} dx
     * @param {number} dy
     */
    pan_camera(dx, dy) {
        wasm.colonyengine_pan_camera(this.__wbg_ptr, dx, dy);
    }
    /**
     * Genera una zona de almacenamiento aleatoria sobre terreno firme.
     * @returns {boolean}
     */
    place_random_storage_zone() {
        const ret = wasm.colonyengine_place_random_storage_zone(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Añade o resta encargos manuales a una Mesa artesanal.
     * @param {number} bench_id
     * @param {number} delta
     * @returns {boolean}
     */
    queue_bench_order(bench_id, delta) {
        const ret = wasm.colonyengine_queue_bench_order(this.__wbg_ptr, bench_id, delta);
        return ret !== 0;
    }
    /**
     * Regenera el mundo manteniendo tamaño y nombre de colonia con nueva semilla.
     * @param {number} seed
     */
    regenerate_seed(seed) {
        wasm.colonyengine_regenerate_seed(this.__wbg_ptr, seed);
    }
    /**
     * Renderiza el cuadro actual y devuelve una vista directa al framebuffer RGBA.
     * @returns {Uint8ClampedArray}
     */
    render_frame() {
        const ret = wasm.colonyengine_render_frame(this.__wbg_ptr);
        return ret;
    }
    /**
     * Redimensiona el framebuffer interno del renderizador por software.
     * @param {number} width
     * @param {number} height
     */
    resize(width, height) {
        wasm.colonyengine_resize(this.__wbg_ptr, width, height);
    }
    /**
     * Rota 90° en sentido horario una mesa artesanal (plano o construida) existente.
     * @param {number} bench_id
     * @returns {boolean}
     */
    rotate_bench(bench_id) {
        const ret = wasm.colonyengine_rotate_bench(this.__wbg_ptr, bench_id);
        return ret !== 0;
    }
    /**
     * Devuelve el índice de loseta X bajo las coordenadas de pantalla.
     * @param {number} sx
     * @param {number} sy
     * @returns {number}
     */
    screen_to_tile_x(sx, sy) {
        const ret = wasm.colonyengine_screen_to_tile_x(this.__wbg_ptr, sx, sy);
        return ret;
    }
    /**
     * Devuelve el índice de loseta Y bajo las coordenadas de pantalla.
     * @param {number} sx
     * @param {number} sy
     * @returns {number}
     */
    screen_to_tile_y(sx, sy) {
        const ret = wasm.colonyengine_screen_to_tile_y(this.__wbg_ptr, sx, sy);
        return ret;
    }
    /**
     * Selecciona un colono por su ID y centra la cámara en su posición actual.
     * @param {number} id
     */
    select_colonist(id) {
        wasm.colonyengine_select_colonist(this.__wbg_ptr, id);
    }
    /**
     * Cambia la receta activa de una Mesa del Carpintero o Cantero.
     * @param {number} bench_id
     * @param {number} recipe_code
     * @returns {boolean}
     */
    set_bench_recipe(bench_id, recipe_code) {
        const ret = wasm.colonyengine_set_bench_recipe(this.__wbg_ptr, bench_id, recipe_code);
        return ret !== 0;
    }
    /**
     * Ajusta la orientación previa (0=Sur, 1=Este, 2=Norte, 3=Oeste) al emplazar mesas nuevas.
     * @param {number} rot
     */
    set_bench_rotation_preview(rot) {
        wasm.colonyengine_set_bench_rotation_preview(this.__wbg_ptr, rot);
    }
    /**
     * Centra la cámara en coordenadas absolutas del mundo.
     * @param {number} x
     * @param {number} y
     */
    set_camera(x, y) {
        wasm.colonyengine_set_camera(this.__wbg_ptr, x, y);
    }
    /**
     * Actualiza o cancela la previsualización de arrastre estilo RimWorld en el motor.
     * @param {boolean} active
     * @param {number} tool_code
     * @param {number} x0
     * @param {number} y0
     * @param {number} x1
     * @param {number} y1
     */
    set_drag_preview(active, tool_code, x0, y0, x1, y1) {
        wasm.colonyengine_set_drag_preview(this.__wbg_ptr, active, tool_code, x0, y0, x1, y1);
    }
    /**
     * Cambia el cultivo seleccionado de una parcela o toda su zona conectada.
     * @param {number} tile_idx
     * @param {number} crop_code
     * @param {boolean} apply_connected
     * @returns {boolean}
     */
    set_farm_zone_crop(tile_idx, crop_code, apply_connected) {
        const ret = wasm.colonyengine_set_farm_zone_crop(this.__wbg_ptr, tile_idx, crop_code, apply_connected);
        return ret !== 0;
    }
    /**
     * Marca o actualiza una parcela de cultivo (`crop_code`: 0=Papas, 1=Zanahorias) bajo el puntero.
     * @param {number} sx
     * @param {number} sy
     * @param {number} crop_code
     * @returns {boolean}
     */
    set_farm_zone_screen(sx, sy, crop_code) {
        const ret = wasm.colonyengine_set_farm_zone_screen(this.__wbg_ptr, sx, sy, crop_code);
        return ret !== 0;
    }
    /**
     * Selecciona manualmente el nodo activo en el Árbol de Enfoque.
     * @param {number} node_id
     * @returns {boolean}
     */
    set_focus_target(node_id) {
        const ret = wasm.colonyengine_set_focus_target(this.__wbg_ptr, node_id);
        return ret !== 0;
    }
    /**
     * Cambia el criterio de elección del Líder (0=Fuerte, 1=Carismático, 2=Resistente).
     * @param {number} criterion_code
     * @returns {boolean}
     */
    set_leader_criterion(criterion_code) {
        const ret = wasm.colonyengine_set_leader_criterion(this.__wbg_ptr, criterion_code);
        return ret !== 0;
    }
    /**
     * Marca una parcela de tierra para plantar un brote de árbol (`species >= 4` infiere del bioma).
     * @param {number} sx
     * @param {number} sy
     * @param {number} species
     * @returns {boolean}
     */
    set_sapling_zone_screen(sx, sy, species) {
        const ret = wasm.colonyengine_set_sapling_zone_screen(this.__wbg_ptr, sx, sy, species);
        return ret !== 0;
    }
    /**
     * Marca o elimina una celda de Zona de Almacenamiento bajo la posición en pantalla.
     * @param {number} sx
     * @param {number} sy
     * @param {boolean} active
     * @returns {boolean}
     */
    set_storage_zone_screen(sx, sy, active) {
        const ret = wasm.colonyengine_set_storage_zone_screen(this.__wbg_ptr, sx, sy, active);
        return ret !== 0;
    }
    /**
     * Ajusta el nivel de zoom acotado al rango pixel-perfect soportado.
     * @param {number} z
     */
    set_zoom(z) {
        wasm.colonyengine_set_zoom(this.__wbg_ptr, z);
    }
    /**
     * Crea una nueva colonia con nombre, tamaño de mapa (0..=3) y semilla aleatoria.
     * @param {number} seed
     * @param {number} size_code
     * @param {string} colony_name
     */
    setup_colony(seed, size_code, colony_name) {
        const val2 = +seed;
        const val3 = +size_code;
        const ptr0 = passStringToWasm0(colony_name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.colonyengine_setup_colony(this.__wbg_ptr, val2, val3, ptr0, len0);
    }
    /**
     * Crea una nueva colonia permitiendo una guía opcional de bioma/terreno (0=Auto, 1..=6).
     * @param {number} seed
     * @param {number} size_code
     * @param {number} biome_guide
     * @param {string} colony_name
     */
    setup_colony_guided(seed, size_code, biome_guide, colony_name) {
        const val2 = +seed;
        const val3 = +size_code;
        const val4 = +biome_guide;
        const ptr0 = passStringToWasm0(colony_name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.colonyengine_setup_colony_guided(this.__wbg_ptr, val2, val3, val4, ptr0, len0);
    }
    /**
     * Avanza la simulación física y ejecuta la IA Lua 5.5.1 cada 0.25s simulados.
     * @param {number} dt
     */
    step(dt) {
        wasm.colonyengine_step(this.__wbg_ptr, dt);
    }
    /**
     * Alterna fabricación automática continua en una Mesa artesanal.
     * @param {number} bench_id
     * @returns {boolean}
     */
    toggle_bench_auto(bench_id) {
        const ret = wasm.colonyengine_toggle_bench_auto(this.__wbg_ptr, bench_id);
        return ret !== 0;
    }
    /**
     * Activa o desactiva una profesión en un colono (máximo 5 profesiones).
     * @param {number} colonist_id
     * @param {number} prof_code
     * @returns {boolean}
     */
    toggle_colonist_profession(colonist_id, prof_code) {
        const ret = wasm.colonyengine_toggle_colonist_profession(this.__wbg_ptr, colonist_id, prof_code);
        return ret !== 0;
    }
    /**
     * Alterna el progreso automático del Árbol de Enfoque.
     * @returns {boolean}
     */
    toggle_focus_auto() {
        const ret = wasm.colonyengine_toggle_focus_auto(this.__wbg_ptr);
        return ret !== 0;
    }
}
if (Symbol.dispose) ColonyEngine.prototype[Symbol.dispose] = ColonyEngine.prototype.free;

/**
 * Genera una previsualización PNG rápida del mundo sin instanciar aún la partida.
 * @param {number} seed
 * @param {number} size_code
 * @param {number} biome_guide
 * @returns {Uint8Array}
 */
export function preview_world_png(seed, size_code, biome_guide) {
    const ret = wasm.preview_world_png(seed, size_code, biome_guide);
    var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    return v1;
}

/**
 * Invoca el puntero de función protegido pasado desde JS por `__siltLuaCall`.
 * @param {number} f
 * @param {number} l
 * @param {number} ud
 */
export function wasm_call_lua_pfunc(f, l, ud) {
    wasm.wasm_call_lua_pfunc(f, l, ud);
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_wasm_lua_throw_js_218f132efe3c466b: function(arg0) {
            wasm_lua_throw_js(arg0 >>> 0);
        },
        __wbg_wasm_lua_try_js_b58cbbb04936a9a6: function(arg0, arg1, arg2, arg3) {
            wasm_lua_try_js(arg0 >>> 0, arg1 >>> 0, arg2 >>> 0, arg3 >>> 0);
        },
        __wbindgen_generic_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Ref(Slice(U8)) -> NamedExternref("Uint8ClampedArray")`.
            const ret = getArrayU8FromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./silt_raiz_engine_bg.js": import0,
    };
}

const ColonyEngineFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_colonyengine_free(ptr, 1));

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('silt_raiz_engine_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
