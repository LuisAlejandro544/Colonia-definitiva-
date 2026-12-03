# README_AI — Referencia Rápida para Asistentes Técnicos

Resumen compacto orientado a agentes que necesiten localizar puntos de entrada, contratos API y comandos sin explorar todo el repositorio.

## Mapa de Entrada Rápida

| Capa | Archivo clave | Responsabilidad |
| :--- | :--- | :--- |
| Orquestador UI + RAF | `src/App.tsx` | Pantalla de carga, título, partida y modales (`atlas`, `lua`, `focus`, `pause`) |
| Bucle & Presentación | `src/hooks/useColonyEngine.ts`, `useGameLoop.ts` | Carga WASM, negocia WebGPU antes de Canvas 2D (`dataset.renderer`) y ejecuta RAF 60 FPS |
| Presentador WebGPU | `src/engine/webgpuRenderer.ts` | `WEBGPU_PRESENT_WGSL` nearest-neighbor, `selectRendererKind` y fallback limpio a Canvas 2D |
| Modal de Fundación | `src/components/ColonySetupModal.tsx` | Nombre de colonia, tamaño (`Pequeño`/`Mediano`/`Grande`/`Coloso`) y semilla aleatoria |
| Puente WASM | `src/engine/wasmBridge.ts` | Carga `src/wasm-pkg/silt_raiz_engine.js` e instancia `ColonyEngine` |
| Presets Lua | `src/engine/luaPresets.ts` | Importa `default_colony.lua?raw` como fuente única del preset balanceado + presets de obra y cultivo |
| HUD / Controles | `src/components/GameHud.tsx` | TopBar (`wood`, `planks`, `sticks`, `stone`, `food`, `potatoSeeds`, `carrotSeeds`, `leader`), pinceles e inspectores |
| Árbol de Enfoque UI | `src/components/FocusTreeModal.tsx` | Selector de criterio del Líder (`Más Fuerte`, `Más Carismático`, `Más Resistente`) y 6 nodos de enfoque |
| Inspector Carpintería | `src/components/hud/CarpenterInspector.tsx` | Selector de 5 recetas (`Tablones`, `Vasos`, `Cubos`, `Puertas`, `Barriles`), cola manual y toggle `Auto` |
| Inspector Colono | `src/components/hud/ColonistInspector.tsx` | Corona de líder / espera de orden, 5 atributos reales (`Fuerza..Carisma`), carga y 7 profesiones |
| Atlas .PNG UI | `src/components/AtlasModal.tsx` | Visualiza y descarga `export_atlas_png()` (`592×704`) / `export_world_png()` |
| Editor Lua UI | `src/components/LuaEditorModal.tsx` | Edita y evalúa scripts Lua 5.5.1 en vivo |
| Motor WASM API | `engine-wasm/src/lib.rs` | Exporta `ColonyEngine` (`set_leader_criterion`, `set_focus_target`, `toggle_focus_auto`, carpintería, zonas, PNG) |
| Sprites Pixel Art | `engine-wasm/src/pixel_art/` | `64×64` terrenos (+ `earth[4]` arena costera)/árboles/paredes/puertas/suelos/mesa + `48×48` humanos (`carry_kind 0..=20`), cultivos, **semillas** y 5 herramientas |
| Mundo Modular | `engine-wasm/src/world/` | `mod.rs` (23 tests), `types.rs` (costes/recetas/`ColonistStats`), `worldgen.rs` (biomas warping/bosques densos/semillas iniciales), `zones.rs`, `pathfinding.rs`, `sim.rs` (`RelayOrder`, semillas, aura, carpintería), `focus.rs` (líder y 6 nodos), `render.rs` (dithering, corona dorada) |
| VM Lua 5.5.1 | `engine-wasm/src/lua_vm/` | `mod.rs`, `ffi.rs`, `colony_api.rs` (`free_order_targets`, `potato_seeds`, `carrot_seeds`, `leader_id`, `relay_order`, `order_confirmed`) y `default_colony.lua` |
| Ruido Procedural | `engine-wasm/src/noise.rs` | `SplitMix64`, `fbm_2d` y `tiled_fbm_2d` sin costuras |
| Exportador PNG | `engine-wasm/src/png_export.rs` | Codifica bytes PNG válidos desde Rust (`89 50 4E 47`) para Atlas (`592×704`, 9 filas) y mapa mundial |

## Superficie Pública de `ColonyEngine` (`wasm-bindgen`)

- `new(seed: u32, fb_w: u32, fb_h: u32) -> ColonyEngine`
- `setup_colony(seed: u32, size_code: u8, colony_name: &str)` (`size_code`: `0=32×32`, `1=44×44`, `2=64×64`, `3=88×88`)
- `regenerate_seed(seed: u32)` / `step(dt: f32)` / `render_frame() -> Uint8Array` / `resize(w: u32, h: u32)`
- `pan_camera(dx: f32, dy: f32)` / `set_camera(x: f32, y: f32)` / `set_zoom(zoom: f32)` / `get_zoom() -> f32`
- `set_storage_zone_screen(sx: f32, sy: f32, active: bool) -> bool` *(con `active=false` borra almacén, muros, puertas, suelos, mesas, cultivos y designaciones)*
- `designate_wall_screen(sx: f32, sy: f32) -> bool` / `designate_door_screen(sx: f32, sy: f32) -> bool` / `designate_floor_screen(sx: f32, sy: f32) -> bool` / `designate_carpenter_bench_screen(sx: f32, sy: f32) -> bool`
- `set_bench_recipe(bench_id: u32, recipe_code: u8) -> bool` (`0=Tablones, 1=Vasos, 2=Cubos, 3=Puertas, 4=Barriles`) / `queue_bench_order(bench_id: u32, delta: i32) -> bool` / `toggle_bench_auto(bench_id: u32) -> bool`
- `set_leader_criterion(criterion_code: u8) -> bool` (`0=Más Fuerte, 1=Más Carismático, 2=Más Resistente`)
- `set_focus_target(node_id: u8) -> bool` (`0..=5`) / `toggle_focus_auto() -> bool`
- `place_random_storage_zone() -> bool`
- `set_farm_zone_screen(sx: f32, sy: f32, crop_code: u8) -> bool` / `set_farm_zone_crop(tile_idx: usize, crop_code: u8, apply_connected: bool) -> bool` (`0=Papas`, `1=Zanahorias`)
- `designate_work_screen(sx: f32, sy: f32, mode: u8) -> bool` (`0=limpiar`, `1=talar`, `2=minar menas`, `3=cortar arbustos -> Palos + semillas`)
- `click_screen(sx: f32, sy: f32)` / `select_colonist(id: u32)` / `clear_selection()`
- `toggle_colonist_profession(colonist_id: u32, prof_code: u8) -> bool` (`0..=6`, máx. 5 por colono)
- `eval_lua(source: &str) -> String` / `get_lua_source() -> String`
- `get_hud_json() -> String` *(incluye `potatoSeeds`, `carrotSeeds`, `leader`, `focusTree`, `selected.{isLeader, awaitingOrder, relayingOrder}`, `selected.stats`, `selectedBench`, `selectedFarm`)*
- `export_atlas_png() -> Vec<u8>` (`592×704`) / `export_world_png() -> Vec<u8>`
- `get_lua_version() -> String` / `get_rust_version() -> String`

## API Lua `colony.*` (dentro de `on_tick(dt, tick)`)

- `colony.get_stats()` -> incluye inventario (`wood`, `wood_*`, `sticks`, `stone`, `food`, `potatoes`, `carrots`, **`potato_seeds`, `carrot_seeds`**, `planks`, `cups`, `buckets`, `crafted_doors`, `barrels`), contadores libres (`free_wall_blueprints`, `free_door_blueprints`, `free_floor_blueprints`, `free_bench_blueprints`, `free_craft_benches`, `free_farm_tasks`, `free_loose_items`, **`free_order_targets`**), **`leader_id`, `leader_criterion`**, costes y trabajadores vivos (`workers_chop` .. `workers_haul`).
- `colony.get_colonists()` -> arreglo de colonos (`id`, `name`, `role`, `x`, `y`, `home_x`, `home_y`, `energy`, `carrying`, `carrying_wood`, `carrying_planks`, `carrying_door`, `strength`, `speed`, `dexterity`, `endurance`, `charisma`, `carry_capacity`, `morale_bonus`, **`is_leader`, `awaiting_order`, `relaying_order`**, `tool`, `busy`, `state`, `has_*`).
- `colony.find_nearest(x, y, kind)` -> `kind`: `"tree" | "designated_tree" | "ore" | "designated_ore" | "shrub" | "designated_shrub" | "stone" | "berry" | "refuge" | "tool" | "axe" | "pickaxe" | "hoe" | "shovel" | "sword" | "loose_item" | "storage_slot" | "wall_blueprint" | "door_blueprint" | "floor_blueprint" | "bench_blueprint" | "craft_bench" | "farm_task" | "order_target"` -> `(ok, id, px, py)`.
- `colony.command(id, action, target_id, tx, ty)` -> `action`: `"gather_wood" | "gather_stone" | "cut_shrub" | "gather_food" | "equip_tool" | "pickup_item" | "haul_to_storage" | "build_wall" | "build_floor" | "build_bench" | "craft_carpenter" | "tend_farm" | "relay_order" | "rest" | "sleep" | "wander"`. *(Los colonos no líderes solo reciben trabajo cuando `order_confirmed` está activo tras la entrega personal del Líder).*
- `colony.set_biome(sea_level, forest_density, stone_density)` / `colony.log(mensaje)`
