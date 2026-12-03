# README_AI — Referencia Rápida para Asistentes Técnicos

Resumen compacto orientado a agentes que necesiten localizar puntos de entrada, contratos API y comandos sin explorar todo el repositorio.

## Mapa de Entrada Rápida

| Capa | Archivo clave | Responsabilidad |
| :--- | :--- | :--- |
| Orquestador UI + RAF | `src/App.tsx` | Bucle 60 FPS optimizado (`alpha:false`, skip en pausa), botón horizontal fullscreen móvil y pinceles |
| Modal de Fundación | `src/components/ColonySetupModal.tsx` | Nombre de colonia, tamaño (`Pequeño`/`Mediano`/`Grande`/`Coloso`) y semilla aleatoria |
| Puente WASM | `src/engine/wasmBridge.ts` | Carga `src/wasm-pkg/silt_raiz_engine.js` e instancia `ColonyEngine` |
| HUD / Controles | `src/components/GameHud.tsx` | Bioma bajo cámara, recursos (`wood`, `sticks`, `stone`, `food`, `P/Z`), pinceles (`+ Almacén`, `Pared`, `Cultivo`, `Talar`, `Minar`, `Cortar`), inspectores |
| Atlas .PNG UI | `src/components/AtlasModal.tsx` | Visualiza y descarga `export_atlas_png()` (`592×548`) / `export_world_png()` |
| Editor Lua UI | `src/components/LuaEditorModal.tsx` | Edita y evalúa scripts Lua 5.5.1 en vivo |
| Motor WASM API | `engine-wasm/src/lib.rs` | Exporta `ColonyEngine` (`designate_wall_screen`, `set_farm_zone_screen`, `set_farm_zone_crop`, `designate_work_screen`, etc.) |
| Sprites Pixel Art | `engine-wasm/src/pixel_art.rs` | `64×64` terrenos/árboles/16 paredes conectadas de troncos/cultivos + `48×48` humanos (`Idle..Sleep`), menas, 4 maderas, `Palos` y 5 herramientas |
| Mundo + Renderer | `engine-wasm/src/world.rs` | Biomas espaciales, cercanía al spawn, profesiones (`máx. 5`), paredes conectadas, cultivos, corte arbustos, sueño, caché perezosa y render 16.16 |
| VM Lua 5.5.1 | `engine-wasm/src/lua_vm.rs` | Registra tabla global `colony` y ejecuta `on_world_init` / `on_tick` sin bloqueos |
| Ruido Procedural | `engine-wasm/src/noise.rs` | `SplitMix64`, `fbm_2d` y `tiled_fbm_2d` sin costuras |
| Exportador PNG | `engine-wasm/src/png_export.rs` | Codifica bytes PNG válidos desde Rust (`89 50 4E 47`) |

## Superficie Pública de `ColonyEngine` (`wasm-bindgen`)

- `new(seed: u32, fb_w: u32, fb_h: u32) -> ColonyEngine`
- `setup_colony(seed: u32, size_code: u8, colony_name: &str)` (`size_code`: `0=32×32`, `1=44×44`, `2=64×64`, `3=88×88`)
- `regenerate_seed(seed: u32)` / `step(dt: f32)` / `render_frame() -> Uint8Array` / `resize(w: u32, h: u32)`
- `pan_camera(dx: f32, dy: f32)` / `set_camera(x: f32, y: f32)` / `set_zoom(zoom: f32)` / `get_zoom() -> f32`
- `set_storage_zone_screen(sx: f32, sy: f32, active: bool) -> bool` *(con `active=false` borra también capas de pared/cultivo y designaciones)*
- `designate_wall_screen(sx: f32, sy: f32) -> bool` / `place_random_storage_zone() -> bool`
- `set_farm_zone_screen(sx: f32, sy: f32, crop_code: u8) -> bool` / `set_farm_zone_crop(tile_idx: usize, crop_code: u8, apply_connected: bool) -> bool` (`0=Papas`, `1=Zanahorias`)
- `designate_work_screen(sx: f32, sy: f32, mode: u8) -> bool` (`0=limpiar`, `1=talar`, `2=minar menas`, `3=cortar arbustos -> Palos`)
- `click_screen(sx: f32, sy: f32)` *(inspecciona colono/objeto/prop o parcela de cultivo; limpia al clicar fuera)* / `select_colonist(id: u32)` / `clear_selection()`
- `toggle_colonist_profession(colonist_id: u32, prof_code: u8) -> bool` (`0..=6`, máx. 5 por colono)
- `eval_lua(source: &str) -> String` / `get_lua_source() -> String`
- `get_hud_json() -> String` *(incluye `cameraBiome`, `woodOak..woodPalm`, `sticks`, `designatedShrubs`, `potatoes`, `carrots`, `wallBlueprints`, `builtWalls`, `farmCells`, `selected`, `selectedFarm`)*
- `export_atlas_png() -> Vec<u8>` / `export_world_png() -> Vec<u8>`
- `get_lua_version() -> String` / `get_rust_version() -> String`

## API Lua `colony.*` (dentro de `on_tick(dt, tick)`)

- `colony.get_stats()` -> `{ seed, biome, wood, wood_oak, wood_pine, wood_willow, wood_palm, sticks, stone, food, potatoes, carrots, loose_items, free_loose_items, stored_items, storage_cells, designated_trees, designated_ores, designated_shrubs, wall_blueprints, free_wall_blueprints, built_walls, farm_cells, farm_tasks, free_farm_tasks, wood_wall_cost, cycle, time_of_day, colonist_count }`
- `colony.get_colonists()` -> arreglo de colonos (`id`, `name`, `role`, `x`, `y`, `home_x`, `home_y`, `energy`, `carrying`, `carrying_wood`, `tool`, `busy`, `state`, `has_*`)
- `colony.find_nearest(x, y, kind)` -> `kind`: `"tree" | "designated_tree" | "ore" | "designated_ore" | "shrub" | "designated_shrub" | "stone" | "berry" | "refuge" | "tool" | "axe" | "pickaxe" | "hoe" | "shovel" | "sword" | "loose_item" | "storage_slot" | "wall_blueprint" | "farm_task"` -> `(ok, id, px, py)`
- `colony.command(id, action, target_id, tx, ty)` -> `action`: `"gather_wood" | "gather_stone" | "cut_shrub" | "gather_food" | "equip_tool" | "pickup_item" | "haul_to_storage" | "build_wall" | "tend_farm" | "rest" | "sleep" | "wander"` *(rechaza automáticamente herramientas incompatibles y acota `wander` alrededor de `home_x/home_y`)*
- `colony.set_biome(sea_level, forest_density, stone_density)`
- `colony.log(mensaje)`
