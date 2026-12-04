# README_AI — Referencia Rápida para Asistentes Técnicos

Resumen compacto orientado a agentes que necesiten localizar puntos de entrada, contratos API y comandos sin explorar todo el repositorio.

## Mapa de Entrada Rápida

| Capa | Archivo clave | Responsabilidad |
| :--- | :--- | :--- |
| Orquestador UI + RAF | `src/App.tsx` | Pantalla de carga, título, partida y modales (`atlas`, `lua`, `focus`, `pause`) |
| Bucle & Presentación | `src/hooks/useColonyEngine.ts`, `useGameLoop.ts` | Carga WASM, negocia WebGPU antes de Canvas 2D (`dataset.renderer`) y ejecuta RAF 60 FPS |
| Presentador WebGPU | `src/engine/webgpuRenderer.ts` | `WEBGPU_PRESENT_WGSL` nearest-neighbor, `selectRendererKind` y fallback limpio a Canvas 2D |
| Modal de Fundación | `src/components/ColonySetupModal.tsx` | Nombre, tamaño (`32..88`), guía opcional de terreno (`0..=6`) y vista previa `.PNG` en vivo por semilla |
| Puente WASM | `src/engine/wasmBridge.ts` | Carga `src/wasm-pkg/silt_raiz_engine.js`, expone `renderWorldPreviewPng` e instancia `ColonyEngine` |
| Presets Lua | `src/engine/luaPresets.ts` | Importa `default_colony.lua?raw` como fuente única del preset balanceado + presets de obra y cultivo |
| Archivo / Puente OPFS | `src/engine/opfsStorage.ts` | Ranuras locales OPFS (`silt-raiz-saves`), validadores puros y carga/borrado en Pausa y Título |
| HUD / Controles | `src/components/GameHud.tsx` | TopBar clicable (`Resumen de Recursos`, ríos/sed), barra en 3 pestañas + rotación previa, insignia de arrastre e inspectores |
| Inspector Manual | `src/components/hud/ObjectManualInspector.tsx` | Manual de objeto/muro/puerta/suelo/estructura/flora con categoría, durabilidad, materiales en obra, uso y origen |
| Árbol de Enfoque UI | `src/components/FocusTreeModal.tsx` | Selector de criterio del Líder (`Más Fuerte`, `Más Carismático`, `Más Resistente`) y 6 nodos de enfoque |
| Inspector Talleres | `src/components/hud/CarpenterInspector.tsx` | Selector para Carpintero (`0..=4`) y Cantero (`5..=7`), botón Rotar 90° (`R`), insumos en obra/mesa y `Auto: No` |
| Inspector Colono | `src/components/hud/ColonistInspector.tsx` | Corona de líder, energía, hidratación (%), 5 atributos reales, carga y 8 profesiones (incluye `Masón`) |
| Atlas .PNG UI | `src/components/AtlasModal.tsx` | Visualiza y descarga `export_atlas_png()` (`592×848`) / `export_world_png()` |
| Editor Lua UI | `src/components/LuaEditorModal.tsx` | Edita y evalúa scripts Lua 5.5.1 en vivo |
| Motor WASM API | `engine-wasm/src/lib.rs` | Exporta `ColonyEngine` (`setup_colony_guided`, `rotate_bench`, `set_bench_rotation_preview`, `export_save_data`, `import_save_data`, arrastre RimWorld, inspección y PNG) y `preview_world_png` |
| Sprites Pixel Art | `engine-wasm/src/pixel_art/` | `64×64` terrenos/ríos/lagos/árboles en 3 etapas/paredes 2.5D/mesas rotadas/horno/estatua + `48×48` humanos (`0..=26`), carbón, ladrillos, brotes y 6 herramientas (`Chisel`) |
| Mundo Modular | `engine-wasm/src/world/` | `mod.rs`, `types/`, `worldgen/` (mares/lagos/ríos), `zones/`, `pathfinding.rs`, `sim/` (tala final, sed, acarreo físico), `focus.rs`, `save_load.rs` y `render/` (dígitos bitmap 3×5) |
| VM Lua 5.5.1 | `engine-wasm/src/lua_vm/` | `mod.rs`, `ffi.rs`, `colony_api/` (`river_tiles`, `thirsty_colonists`, `free_supply_build_targets`, `free_supply_bench_targets`, `drink_water`, `supply_build`, `supply_bench`) y `default_colony.lua` |
| Ruido Procedural | `engine-wasm/src/noise.rs` | `SplitMix64`, `hash2d`, `fbm_2d`, `contrast_fbm_2d` y `tiled_fbm_2d` sin costuras |
| Exportador PNG | `engine-wasm/src/png_export.rs` | Codifica bytes PNG válidos desde Rust para Atlas (`592×848`, 11 filas), mapa mundial y `preview_world_map_png` |

## Superficie Pública de `ColonyEngine` (`wasm-bindgen`)

- `new(seed: u32, fb_w: u32, fb_h: u32) -> ColonyEngine` / `preview_world_png(seed, size_code, biome_guide) -> Vec<u8>`
- `setup_colony(seed, size_code, colony_name)` / `setup_colony_guided(seed, size_code, biome_guide, colony_name)` (`size_code`: `0..=3`, `biome_guide`: `0=Aleatorio, 1..=6`)
- `export_save_data() -> String` / `import_save_data(raw: &str) -> bool` *(formato `SILT_RAIZ_SAVE_V1` para OPFS)*
- `export_preview_png(seed, size_code, biome_guide) -> Vec<u8>` / `export_atlas_png() -> Vec<u8>` (`592×848`) / `export_world_png() -> Vec<u8>`
- `regenerate_seed(seed: u32)` / `step(dt: f32)` / `render_frame() -> Uint8Array` / `resize(w: u32, h: u32)`
- `pan_camera(dx: f32, dy: f32)` / `set_camera(x: f32, y: f32)` / `set_zoom(zoom: f32)` / `get_zoom() -> f32` *(enlazado a rueda y pellizco multitáctil)*
- `set_bench_rotation_preview(rot: u8)` / `get_bench_rotation_preview() -> u8` / `rotate_bench(bench_id: u32) -> bool` *(`0=Sur, 1=Este, 2=Norte, 3=Oeste`)*
- `screen_to_tile_x(sx, sy) -> usize` / `screen_to_tile_y(sx, sy) -> usize` / `set_drag_preview(active, tool_code, x0, y0, x1, y1)` / `commit_drag_brush(tool_code, x0, y0, x1, y1, crop_code) -> bool`
- `set_storage_zone_screen(sx, sy, active) -> bool` *(con `active=false` reembolsa materiales ya entregados en planos y desmarca órdenes)*
- `designate_wall_screen(sx, sy)` / `designate_door_screen(sx, sy)` / `designate_floor_screen(sx, sy)` / `designate_carpenter_bench_screen(sx, sy)` / `designate_mason_bench_screen(sx, sy)` / `designate_structure_screen(sx, sy, is_statue)`
- `set_bench_recipe(bench_id, recipe_code) -> bool` *(reembolsa insumos cargados al cambiar de receta)* / `queue_bench_order(bench_id, delta)` / `toggle_bench_auto(bench_id)`
- `set_leader_criterion(criterion_code: u8) -> bool` (`0=Más Fuerte, 1=Más Carismático, 2=Más Resistente`)
- `set_focus_target(node_id: u8) -> bool` (`0..=5`) / `toggle_focus_auto() -> bool`
- `place_random_storage_zone() -> bool`
- `set_farm_zone_screen(sx, sy, crop_code)` / `set_farm_zone_crop(tile_idx, crop_code, apply_connected)` / `set_sapling_zone_screen(sx, sy, species)` *(zona persistente tras talar; `species >= 4` infiere del bioma)*
- `designate_work_screen(sx, sy, mode)` (`0=limpiar, 1=talar en golpe final, 2=minar piedra/carbón, 3=cortar arbustos -> Palos + semillas/brotes`)
- `click_screen(sx, sy)` *(selecciona colono, mesa, ítem, estructura, muro/puerta, recurso natural, cultivo o suelo)* / `select_colonist(id)` / `clear_selection()` / `toggle_colonist_profession(colonist_id, prof_code)` (`0..=7`, máx. 5 por colono)
- `eval_lua(source: &str) -> String` / `get_lua_source() -> String` / `get_hud_json() -> String`
- `get_lua_version() -> String` / `get_rust_version() -> String`

## API Lua `colony.*` (dentro de `on_tick(dt, tick)`)

- `colony.get_stats()` -> inventario (`wood`, `sticks`, `stone`, `coal`, `stone_bricks`, `food`, `potatoes`, `carrots`, `potato_seeds`, `carrot_seeds`, `tree_saplings`, `planks`, `cups`, `buckets`, `crafted_doors`, `barrels`, `crafted_furnaces`, `crafted_statues`), hidrología/sed (`river_tiles`, `thirsty_colonists`), logística física (`free_supply_build_targets`, `free_supply_bench_targets`, `free_ready_*`, `workers_supply_build`, `workers_supply_bench`, `workers_drink`), contadores libres, `leader_id`, `leader_criterion`, costes y trabajadores vivos (`workers_*`).
- `colony.get_colonists()` -> arreglo de colonos (`id`, `name`, `role`, `x`, `y`, `energy`, `hydration`, `carrying*`, stats, `is_leader`, `awaiting_order`, `relaying_order`, `tool`, `busy`, `has_*` incluyendo `has_mason`).
- `colony.find_nearest(x, y, kind)` -> incluye `"river"`, `"supply_build"`, `"supply_bench"`, `"mason_bench_blueprint"`, `"craft_mason_bench"`, `"furnace_blueprint"`, `"statue_blueprint"`, `"sapling_task"`, `"chisel"` además de los objetivos clásicos.
- `colony.command(id, action, target_id, tx, ty)` -> incluye `"drink_water"`, `"supply_build"`, `"supply_bench"`, `"build_structure"` y `"plant_tree"` además de `"gather_wood" | "gather_stone" | "cut_shrub" | "gather_food" | "equip_tool" | "pickup_item" | "haul_to_storage" | "build_wall" | "build_floor" | "build_bench" | "craft_carpenter" | "tend_farm" | "relay_order" | "rest" | "sleep" | "wander"`.
- `colony.set_biome(sea_level, forest_density, stone_density)` / `colony.log(mensaje)`
