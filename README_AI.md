# README_AI — Referencia Rápida para Asistentes Técnicos

Resumen compacto orientado a agentes que necesiten localizar puntos de entrada, contratos API y comandos sin explorar todo el repositorio.

## Mapa de Entrada Rápida

| Capa | Archivo clave | Responsabilidad |
| :--- | :--- | :--- |
| Orquestador UI + RAF | `src/App.tsx` | Bucle 60 FPS, fundación de colonia, pintado de zonas e inspección |
| Modal de Fundación | `src/components/ColonySetupModal.tsx` | Nombre de colonia, tamaño (`Pequeño`/`Mediano`/`Grande`/`Coloso`) y semilla aleatoria |
| Puente WASM | `src/engine/wasmBridge.ts` | Carga `src/wasm-pkg/silt_raiz_engine.js` e instancia `ColonyEngine` |
| HUD / Controles | `src/components/GameHud.tsx` | Bioma, almacén/órdenes, pinceles (`+ Almacén`, `Talar`, `Minar`), inspector cerrable (profesiones XP), cruceta |
| Atlas .PNG UI | `src/components/AtlasModal.tsx` | Visualiza y descarga `export_atlas_png()` (`592×474`) / `export_world_png()` |
| Editor Lua UI | `src/components/LuaEditorModal.tsx` | Edita y evalúa scripts Lua 5.5.1 en vivo |
| Motor WASM API | `engine-wasm/src/lib.rs` | Exporta `ColonyEngine` (`setup_colony`, `designate_work_screen`, `toggle_colonist_profession`, `clear_selection`) |
| Sprites Pixel Art | `engine-wasm/src/pixel_art.rs` | `64×64` terrenos/árboles/refugio + `48×48` humanos, arbustos, 3 menas de roca y 5 herramientas |
| Mundo + Renderer | `engine-wasm/src/world.rs` | Mapas `32/44/64/88`, 6 arquetipos de bioma, 7 profesiones (`máx. 5`/XP), zonas, `FloorItem`, BFS y `Y-sort` |
| VM Lua 5.5.1 | `engine-wasm/src/lua_vm.rs` | Registra tabla global `colony` y ejecuta `on_world_init` / `on_tick` |
| Ruido Procedural | `engine-wasm/src/noise.rs` | `SplitMix64`, `fbm_2d` y `tiled_fbm_2d` sin costuras |
| Exportador PNG | `engine-wasm/src/png_export.rs` | Codifica bytes PNG válidos desde Rust (`89 50 4E 47`) |

## Superficie Pública de `ColonyEngine` (`wasm-bindgen`)

- `new(seed: u32, fb_w: u32, fb_h: u32) -> ColonyEngine`
- `setup_colony(seed: u32, size_code: u8, colony_name: &str)` (`size_code`: `0=32×32`, `1=44×44`, `2=64×64`, `3=88×88`)
- `regenerate_seed(seed: u32)` / `step(dt: f32)` / `render_frame() -> Uint8Array` / `resize(w: u32, h: u32)`
- `pan_camera(dx: f32, dy: f32)` / `set_camera(x: f32, y: f32)` / `set_zoom(zoom: f32)` / `get_zoom() -> f32`
- `set_storage_zone_screen(sx: f32, sy: f32, active: bool) -> bool` / `place_random_storage_zone() -> bool`
- `designate_work_screen(sx: f32, sy: f32, mode: u8) -> bool` (`0=limpiar`, `1=talar`, `2=minar menas`)
- `click_screen(sx: f32, sy: f32)` *(inspecciona colono/objeto; limpia colono al clicar fuera)* / `select_colonist(id: u32)` / `clear_selection()`
- `toggle_colonist_profession(colonist_id: u32, prof_code: u8) -> bool` (`0..=6`, máx. 5 por colono)
- `eval_lua(source: &str) -> String` / `get_lua_source() -> String`
- `get_hud_json() -> String` *(incluye `biomeName`, `designatedTrees`, `designatedOres`, `storageCells`, `selected.professions[]` con nivel y XP)*
- `export_atlas_png() -> Vec<u8>` / `export_world_png() -> Vec<u8>`
- `get_lua_version() -> String` / `get_rust_version() -> String`

## API Lua `colony.*` (dentro de `on_tick(dt, tick)`)

- `colony.get_stats()` -> `{ seed, biome, wood, stone, food, loose_items, stored_items, storage_cells, designated_trees, designated_ores, cycle, time_of_day, colonist_count }`
- `colony.get_colonists()` -> arreglo de colonos (`id`, `name`, `role`, `x`, `y`, `energy`, `carrying`, `tool`, `busy`, `state`, `has_lumberjack`, `has_miner`, `has_farmer`, `has_doctor`, `has_hauler`, `has_builder`, `has_cook`)
- `colony.find_nearest(x, y, kind)` -> `kind`: `"tree" | "designated_tree" | "ore" | "designated_ore" | "stone" | "berry" | "refuge" | "tool" | "loose_item" | "storage_slot"` -> `(ok, id, px, py)` *(árboles y menas solo devuelven objetivos designados)*
- `colony.command(id, action, target_id, tx, ty)` -> `action`: `"gather_wood" | "gather_stone" | "gather_food" | "equip_tool" | "pickup_item" | "haul_to_storage" | "rest" | "wander"`
- `colony.set_biome(sea_level, forest_density, stone_density)`
- `colony.log(mensaje)`
