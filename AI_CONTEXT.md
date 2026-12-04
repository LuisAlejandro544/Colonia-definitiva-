# AI_CONTEXT — Contexto Técnico del Proyecto

Este archivo resume las invariantes técnicas críticas para modificar **Silt & Raíz** sin romper la compilación WebAssembly ni la integración con Lua 5.5.1.

## 1. Cadena de Compilación y Versiones

- **Rust**: `1.100.1` (`edition = "2024"`), target `wasm32-unknown-unknown`, empaquetado con `wasm-pack 0.13.1` hacia `src/wasm-pkg/`. *(Nota Rust 2024: `gen` es palabra reservada, por lo que el módulo de generación se llama `worldgen.rs`).*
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

## 3. Reglas de Simulación Autónoma, Carpintería, Cantería, Reforestación y Pixel Art

- **Arquitectura modular del mundo (`engine-wasm/src/world/`)**:
  - `mod.rs` (estado `World`, `bench_placement_rotation`, `release_colonist_reservations`, `recount_storage_totals`), `types/` (costes, recetas `0..=7`, `BenchKind::Carpenter | Mason`, rotación `0..=3`, stats, `hydration` y 8 profesiones), `worldgen/` (`contrast_fbm_2d`, guía opcional `0..=6`, mares costeros, `1..=5` lagos interiores, ríos dulces `TileKind::River`, menas de piedra y carbón, bosques densos `grove_mask`, núcleo `3×3`, `6+6` semillas y `4` brotes iniciales), `zones/` (almacén, muros, puertas, suelos, mesas orientables, hornos/estatuas, cultivos, parcelas de reforestación y reembolso físico al cancelar), `pathfinding.rs` (BFS reutilizable, puertas transitables y eyección de muros), `sim/` (tala realista en golpe final, sed e hidratación en ríos `DrinkWater`, acarreo físico `SupplyBuild`/`SupplyBench`, entrega personal del Líder, aura de estatua, calor de horno y crecimiento arbóreo en 3 etapas), `focus.rs` (6 nodos del Árbol de Enfoque y elección del Líder), `save_load.rs` (formato `SILT_RAIZ_SAVE_V1` para OPFS) y `render/` (render 2.5D, dígitos bitmap `3×5` sobre `FloorItem`, insignias de materiales entregados, ríos/lagos, mesas rotadas, corona dorada y árboles por etapa).
- **Sin control manual de desplazamiento**: `click_screen(sx, sy)` en `lib.rs` únicamente selecciona colonos, Mesas (Carpintero/Cantero), objetos, props o cultivos. El gesto multitáctil de pellizco (`useCanvasControls.ts` + `computePinchZoom`) solo modifica el zoom de cámara.
- **Tala Realista, Ríos Dulces y Sed (`tasks_gather.rs` / `colonist_lifecycle.rs`)**:
  - `PropKind::Tree` solo deposita madera (`5`, `6` con Hacha) y `1` `TreeSapling` en el golpe final (`tree.amount == 0`); `OreVein` continúa entregando piedra/carbón progresivamente por golpe.
  - `TileKind::River` aporta agua dulce bebible en orilla (`river_adjacent_walkable`). `Colonist.hydration` desciende con el tiempo y trabajo; por debajo de `0.36` (o emergencia `< 0.18`) Lua asigna `drink_water` hacia el río más cercano.
- **Mesas Rotables (`0..=3`), Números en Suelo y Acarreo Físico Obligatorio (`tasks_build.rs`)**:
  - `set_bench_rotation_preview`, `get_bench_rotation_preview` y `rotate_bench` permiten rotar mesas (`0=Sur, 1=Este, 2=Norte, 3=Oeste`) antes y después de emplazarlas (`KeyR` en PC y botones en HUD).
  - Construir muros, puertas, suelos, mesas, hornos y estatuas requiere que transportistas (`SupplyBuild`) lleven primero los materiales a `delivered_materials`; fabricar recetas exige llevar primero los ingredientes a `craft_input_stock` (`SupplyBench`). Cambiar de receta o borrar un plano devuelve al suelo el material ya entregado.
- **Líder electo, entrega personal (`RelayOrder`) y Árbol de Enfoque (`focus.rs`)**:
  - `LeaderCriterion` (`0=Strongest`, `1=Charismatic`, `2=Enduring`) elige dinámicamente al colono líder según la estadística dominante; si empata, prefiere al primero por índice.
  - Cuando el jugador designa trabajo (`Talar`, `Minar`, `Cortar`, `Plantar`, `Cultivo`, `Pared`, `Puerta`, `Suelo`, `Mesa`, `Cantero`, `Horno`, `Estatua`), los colonos no líderes quedan con `order_confirmed = false` hasta que el Líder se acerca (`<= 44 px`, acción `RelayOrder`); existe respaldo temporal de `6.5 s` si algún obstáculo impide acercarse. El Líder evita sobreescribir tareas críticas ya asignadas en el mismo tick gracias al seguimiento `leader_assigned` en Lua.
  - `FocusTreeState` acumula XP y avanza entre `6` nodos en modo automático (`auto_enabled`) o manual.
- **Carbón, Cantería (`Masón`), Hornos sin Carbón, Objetos Fabricados y Brotes (`carry_kind 0..=26`)**:
  - Menas de carbón entregan `Coal` (`21`), el cincel `ToolKind::Chisel` acelera la cantería en **Mesa de Cantero** (`MASON_BENCH_STONE_COST = 5`) para recetas `5..=7`: **Ladrillos** (`2 Piedra -> 4 Ladrillos`), **Horno** (`4 Ladrillos -> 1 Horno`, `FURNACE_COAL_COST = 0`) y **Estatua** (`5 Ladrillos -> 1 Estatua`). Todas las mesas nuevas arrancan con `auto_craft = false, queued_orders = 0`.
  - **Hornos** (`+18%` descanso) y **Estatuas** (`+12%` aura moral/trabajo cercana) se emplazan con `designate_structure_screen` / `commit_drag_brush` y exigen **`FurnaceItem`** o **`StatueItem`** transportado a obra.
  - **Reforestación persistente (`TreeSapling = 25`)**: `set_sapling_zone_screen` marca parcelas `Plantar` cuya bandera `active` **no se borra** cuando el brote madura en `PropKind::Tree`; mientras haya árbol vivo en la loseta (`has_tree_on_tile`), Lua la omite y vuelve a plantarla tras la tala.
- **Durabilidad, Manual de Objetos, Arrastre Táctico y OPFS (`save_load.rs` + `opfsStorage.ts`)**:
  - `FloorItem`, `WallCell`, `FloorCell`, `CarpenterBench` y `StructureCell` registran `durability`/`max_durability`; fabricar en una mesa desgasta `-1` punto hasta mínimo `1`. `click_screen` inspecciona colonos, mesas, objetos, estructuras, muros/puertas, props, parcelas y suelos, exponiendo `selectedObject` con `materialStatus` en `hud_snapshot.rs`.
  - `screen_to_tile_x/y`, `set_drag_preview` y `commit_drag_brush` implementan trazado ortogonal (`Pared`, `Puerta`), rectangular (`Suelo`, zonas, cultivos, brotes y órdenes) y loseta única (`Mesa`, `Cantero`, `Horno`, `Estatua`).
  - `export_save_data()` / `import_save_data(raw)` serializan todo el mundo (`SILT_RAIZ_SAVE_V1`) hacia `src/engine/opfsStorage.ts` en el Origin Private File System del navegador.
- **IA Lua dinámica balanceada (`default_colony.lua` + `colony_api/`)**:
  - `colony.get_stats()` expone `river_tiles`, `thirsty_colonists`, `free_supply_build_targets`, `free_supply_bench_targets`, `coal`, `stone_bricks`, `crafted_furnaces`, `crafted_statues`, `tree_saplings`, `free_*` y contadores `workers_*`.
  - `src/engine/luaPresets.ts` importa `default_colony.lua?raw` directamente como única fuente de verdad.
- **Resoluciones de sprites en `pixel_art/` y PNG (`592×848`)**:
  - **64×64 px**: Tierra (`4` + arena costera `earth[4]`), Piedra (`4`), Mar/Lagos/Ríos (`4`), Árboles en 3 etapas (`trees_small`, `trees_medium`, `trees`), Refugio (`2`), Paredes 2.5D con zócalo (`16`), Puertas, Suelos, Mesas orientables (`0..=3`), Horno y Estatua.
  - **48×48 px**: Colonos humanos (`carry_kind: 0..=26`), Arbustos (`3`), Menas de piedra y carbón, Recursos (`0..=26`: semillas, carbón, ladrillos, brotes, etc.) y 6 Herramientas (`Shovel`, `Pickaxe`, `Sword`, `Axe`, `Hoe`, `Chisel`).
  - `export_atlas_png` mide **`592×848`** px (`11` filas).

## 4. Presentación WebGPU, Canvas 2D y Formato Horizontal

- **Regla crítica de `<canvas>` (`useColonyEngine.ts` + `webgpuRenderer.ts`)**: un `<canvas>` HTML no puede cambiar entre contextos incompatibles una vez adquirido el primero. Por ello **`createWebGpuPresenter(canvas)` DEBE ejecutarse antes de llamar a `canvas.getContext('2d', { alpha: false })`**. Solo si WebGPU no está disponible o falla el adaptador/device se inicializa Canvas 2D (`canvas.dataset.renderer = 'webgpu' | 'canvas2d'`).
- El `<canvas>` utiliza `touch-none` (`touch-action: none`) para que el navegador móvil entregue eventos multipuntero limpios al arrastre RimWorld y al gesto de pellizco (`computePinchZoom`).
- En dispositivos táctiles (`(pointer: coarse)`), `CameraDpad` arranca oculto por defecto y puede mostrarse u ocultarse desde `PauseModal.tsx`.
- En móvil vertical (`< 768px`), el botón `portrait-fullscreen-btn` ejecuta `requestLandscapeFullscreen()` al tocarlo.
