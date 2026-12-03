# AI_CONTEXT — Contexto Técnico del Proyecto

Este archivo resume las invariantes técnicas críticas para modificar **Silt & Raíz** sin romper la compilación WebAssembly ni la integración con Lua 5.5.1.

## 1. Cadena de Compilación y Versiones

- **Rust**: `1.100.1` (`edition = "2024"`), target `wasm32-unknown-unknown`, empaquetado con `wasm-pack 0.13.1` hacia `src/wasm-pkg/`.
- **Lua**: `5.5.1` (código fuente `.c` y cabeceras `.h` oficiales en `engine-wasm/vendor/lua-5.5.1/`, sin `lua.c`/`luac.c`).
- **Compilador C**: `clang` con `--target=wasm32-unknown-unknown` invocado desde `engine-wasm/build.rs`.
- **Frontend**: React `19.0.1` + TypeScript + Vite `8.3` + Tailwind CSS `4.3`.

## 2. Reglas Críticas del Sandbox Lua 5.5.1 en WASM

1. **Los archivos `.h` son obligatorios en compilación (nunca borrarlos)**: Aunque el navegador solo carga el `.wasm` final, `clang` requiere `vendor/lua-5.5.1/*.h`, `wasm_libc/include/*.h` y `wasm_lua_cfg.h` para compilar Lua 5.5.1 sin libc del sistema operativo.
2. **No definir `LUA_32BITS` ni `LUA_USE_C89` en `build.rs`**: Mantenerlo sin definir conserva `lua_Integer` de 64 bits y `lua_Number` (`f64`) alineados con el ABI de Rust.
3. **Mantener `-include wasm_lua_cfg.h` en `build.rs`**: Garantiza que `LUAI_TRY` / `LUAI_THROW` usen `wasm_lua_throw_js` para que errores en scripts Lua no aborten WebAssembly con `unreachable`.
4. **Prohibido usar métodos `f64` de `std` dentro de `rust_f64_*` en `lib.rs`**: Usar siempre `libm::sin`, `libm::pow`, `libm::fmod`, etc., para evitar recursión infinita contra `wasm_libc.c`.
5. **Cualquier cambio en `engine-wasm/`** exige reconstruir `src/wasm-pkg/` con:
   ```bash
   . "$HOME/.cargo/env" && wasm-pack build engine-wasm --target web --out-dir ../src/wasm-pkg --release
   ```

## 3. Reglas de Simulación Autónoma, Herramientas, Paredes, Cultivos y Pixel Art

- **Sin control manual de desplazamiento**: `click_screen(sx, sy)` en `lib.rs` únicamente selecciona/inspecciona colonos, objetos del piso, props o parcelas de cultivo (`selected_farm_tile`), y limpia `selected_colonist_id` al hacer clic fuera. Toda locomoción y asignación de tareas ocurre dentro de `lua_vm.rs` + `world.rs`.
- **Cercanía al spawn y anti-bloqueo**:
  - Cada colono guarda `(home_x, home_y)`; `COLONIST_WANDER_RADIUS = 175.0`, `COLONIST_HOME_LEASH_RADIUS = 250.0` y las búsquedas autónomas están acotadas en radio (`480.0`) para no cruzar el mapa innecesariamente.
  - `stuck_timer` libera reservas atascadas tras `2.6s` sin progreso y retorna a `Idle` (`idle_timer >= 0.75` dispara un paseo corto dentro del radio hogareño). En Lua, `DEFAULT_COLONY_LUA` usa guardas secuenciales `local assigned = false` y contadores `free_wall_blueprints`, `free_farm_tasks`, `free_loose_items`.
- **Biomas espaciales regionales (`TileBiome`) y especies de madera**:
  - Cada mapa genera regiones espaciales (`OakForest`, `PineTaiga`, `WillowSwamp`, `PalmCoast`, `RockyHighland`) mediante FBM de baja frecuencia. Los árboles y troncos sueltos heredan su especie (`FloorItemKind::Wood`, `WoodPine`, `WoodWillow`, `WoodPalm`), todos contabilizados en `wood` y utilizables para construir paredes.
- **Corte de arbustos (`CutShrub` / `designate_work_screen(..., 3)`)**:
  - `PropKind::Shrub` designados se talan en `CutShrub`, desaparecen del mapa y generan `FloorItemKind::Sticks` (`Palos`), sumados a `world.sticks` al almacenarse.
- **Compatibilidad estricta herramienta ↔ labor (`tool_compatible_with_intent`)**:
  - `GatherWood` solo permite `ToolKind::Axe | ToolKind::None` (nunca con `Pickaxe`, `Hoe`, `Shovel` o `Sword`).
  - `GatherStone` solo permite `ToolKind::Pickaxe | ToolKind::None` (nunca con `Axe`, `Hoe`, `Shovel` o `Sword`).
  - `CutShrub` permite `ToolKind::Axe | ToolKind::Sword | ToolKind::Hoe | ToolKind::None`.
  - `TendFarm` solo permite `ToolKind::Hoe | ToolKind::Shovel | ToolKind::None`.
  - Esta invariante se aplica tanto en `lua_colony_command` (`lua_vm.rs`) como en `step_simulation` (`world.rs`).
- **Sueño por agotamiento**:
  - Cuando `col.energy <= 0.01`, `world.rs` interrumpe cualquier orden, libera reservas en `floor_items` / `walls` / `farm_plots`, suelta cualquier ítem acarreado en el suelo, activa `ColonistIntent::Sleep` (`ColonistAnim::Sleep` acostado sobre petate) y recupera energía hasta `1.0`.
- **Paredes conectadas de troncos (`WallState` / `WOOD_WALL_COST = 3` / `16` máscaras NESW)**:
  - Los planos `WallState::WoodBlueprint` se colocan en terreno firme libre y pasan a `WallState::WoodWall` al completarse con `3` unidades de cualquier madera (`is_wood()`). Tanto planos como muros calculan `wall_connection_mask(gx, gy)` (`N=1, E=2, S=4, W=8`) para unir troncos cilíndricos sin costuras; bloquean el BFS y se demuelen con `- Zona`.
- **Zonas de cultivo (`CropKind::Potato = 0` Papas, `CropKind::Carrot = 1` Zanahorias)**:
  - Etapas: `Untilled -> Planted -> Growing -> Mature`. Al cosechar (`TendFarm`), el colono recoge `3` unidades de `FloorItemKind::Potato` (`8`) o `FloorItemKind::Carrot` (`9`).
- **Estado inicial limpio de colonia**:
  - `selected_colonist_id = None` y `selected_farm_tile = None` al fundar la colonia; el refugio se ubica en un valle con suficiente cobertura `TileKind::Earth` alrededor.
  - `storage_cells_count = 0` al inicio; árboles, menas y arbustos nacen con `designated = false`.
- **Tamaños de mapa dinámicos (`map_size_code`: `0..=3`)**: `0=32×32` (5 colonos), `1=44×44` (6 colonos), `2=64×64` (8 colonos), `3=88×88` (10 colonos).
- **Optimización móvil y PC**:
  - `Colonist::frames` usa caché perezosa de 96 ranuras (`Vec<Option<Sprite>>`); `World` reutiliza `bfs_parent`, `bfs_queue`, `waypoints_scratch`, `draw_list_scratch` y caché de waypoint (`wp_refresh_timer`); `blit_sprite` usa punto fijo `16.16` entero.
- **Resoluciones de sprites en `pixel_art.rs`**:
  - **64×64 px**: Tierra (4), Piedra (4), Mar (4), Árboles (4 especies), Refugio (2), Tierra labrada, Papas/Zanahorias (3 etapas), `wall_wood_variants[0..16]` y `wall_blueprint_variants[0..16]`.
  - **48×48 px**: Colonos humanos (`Idle`, `Walk`, `Work`, `Carry`, `Swim`, `Sleep`; `carry_kind: 0..=13`), Arbustos (3), Menas (3), Recursos (Roble, Pino, Sauce, Palma, Palos, Piedra, Bayas, Papas, Zanahorias) y 5 Herramientas (incluyendo **Pala** y **Hacha** rediseñadas).
- **Hoja Atlas PNG (`export_atlas_png`)**: `592×548` px (incluye tira conectada de troncos en fila 7); `export_world_png` colorea biomas regionales, almacenamiento, cultivos y paredes.

## 4. Diseño UI y Formato Horizontal Automático

- El juego prioriza **formato horizontal** (`16:9` / landscape) en móvil y escritorio, manteniendo >85% del viewport libre para `<canvas>` (`getContext('2d', { alpha: false })`) y deteniendo `step`/`render_frame` en `paused`.
- En móvil vertical (`< 768px`), el botón interactivo `portrait-fullscreen-btn` ejecuta `requestLandscapeFullscreen()` (`requestFullscreen({ navigationUI: 'hide' })` + `screen.orientation.lock('landscape')`) al tocarlo para ocultar barras del navegador y pasar automáticamente a horizontal.
