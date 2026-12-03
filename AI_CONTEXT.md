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
  - `mod.rs` (estado `World`, `release_colonist_reservations`, `recount_storage_totals`, tests unitarios), `types.rs` (costes, recetas `0..=7`, `BenchKind::Carpenter | Mason`, stats, 8 profesiones incluyendo `Mason`), `worldgen.rs` (`contrast_fbm_2d`, guía opcional de terreno `0..=6`, mares costeros y `1..=5` lagos interiores, menas de piedra y carbón, bosques densos `grove_mask`, núcleo `3×3`, `6+6` semillas y `4` brotes iniciales), `zones.rs` (almacén, muros, puertas, suelos, mesas de carpintero/cantero, hornos/estatuas, cultivos y parcelas de reforestación), `pathfinding.rs` (BFS reutilizable, puertas transitables y eyección de muros), `sim.rs` (simulación física, entrega personal de órdenes del Líder, aura de estatua, calor de horno, crecimiento arbóreo en 3 etapas), `focus.rs` (6 nodos del Árbol de Enfoque y elección del Líder) y `render.rs` (render 2.5D, *dithering* costero/terreno, lagos, corona dorada y árboles por etapa).
- **Sin control manual de desplazamiento**: `click_screen(sx, sy)` en `lib.rs` únicamente selecciona colonos, Mesas (Carpintero/Cantero), objetos, props o cultivos. El gesto multitáctil de pellizco (`useCanvasControls.ts` + `computePinchZoom`) solo modifica el zoom de cámara.
- **Líder electo, entrega personal (`RelayOrder`) y Árbol de Enfoque (`focus.rs`)**:
  - `LeaderCriterion` (`0=Strongest`, `1=Charismatic`, `2=Enduring`) elige dinámicamente al colono líder según la estadística dominante; si empata, prefiere al primero por índice.
  - Cuando el jugador designa trabajo (`Talar`, `Minar`, `Cortar`, `Plantar`, `Cultivo`, `Pared`, `Puerta`, `Suelo`, `Mesa`, `Cantero`, `Horno`, `Estatua`), los colonos no líderes quedan con `order_confirmed = false` hasta que el Líder se acerca (`<= 44 px`, acción `RelayOrder`); existe respaldo temporal de `6.5 s` si algún obstáculo impide acercarse.
  - `FocusTreeState` acumula XP y avanza entre `6` nodos en modo automático (`auto_enabled`) o manual.
- **Carbón, Cantería (`Masón`), Hornos sin Carbón, Objetos Fabricados y Brotes (`carry_kind 0..=26`)**:
  - Menas de carbón entregan `Coal` (`21`), el cincel `ToolKind::Chisel` acelera la cantería en **Mesa de Cantero** (`MASON_BENCH_STONE_COST = 5`) para recetas `5..=7`: **Ladrillos** (`2 Piedra -> 4 Ladrillos`), **Horno** (`4 Ladrillos -> 1 Horno`, `FURNACE_COAL_COST = 0`) y **Estatua** (`5 Ladrillos -> 1 Estatua`). Todas las mesas nuevas arrancan con `auto_craft = false, queued_orders = 0`.
  - **Hornos** (`+18%` descanso) y **Estatuas** (`+12%` aura moral/trabajo cercana) se emplazan con `designate_structure_screen` / `commit_drag_brush` y exigen **`FurnaceItem`** o **`StatueItem`** en almacén (sin atajo con ladrillos crudos).
  - **Reforestación persistente (`TreeSapling = 25`)**: `set_sapling_zone_screen` marca parcelas `Plantar` cuya bandera `active` **no se borra** cuando el brote madura en `PropKind::Tree`; mientras haya árbol vivo en la loseta (`has_tree_on_tile`), Lua la omite y vuelve a plantarla tras la tala.
- **Durabilidad, Manual de Objetos y Arrastre Táctico estilo RimWorld**:
  - `FloorItem`, `WallCell`, `FloorCell`, `CarpenterBench` y `StructureCell` registran `durability`/`max_durability`; fabricar en una mesa desgasta `-1` punto hasta mínimo `1`. `click_screen` inspecciona colonos, mesas, objetos, estructuras, muros/puertas, props, parcelas y suelos, exponiendo `selectedObject` en `hud_snapshot.rs` para `ObjectManualInspector.tsx`.
  - `screen_to_tile_x/y`, `set_drag_preview` y `commit_drag_brush` implementan trazado ortogonal (`Pared`, `Puerta`), rectangular (`Suelo`, zonas, cultivos, brotes y órdenes) y loseta única (`Mesa`, `Cantero`, `Horno`, `Estatua`) con cancelación inmediata al pellizcar con dos dedos.
- **IA Lua dinámica balanceada (`default_colony.lua` + `colony_api.rs`)**:
  - `colony.get_stats()` expone `coal`, `stone_bricks`, `crafted_furnaces`, `crafted_statues`, `tree_saplings`, `free_mason_bench_blueprints`, `free_furnace_blueprints`, `free_statue_blueprints`, `free_craft_benches`, `free_mason_craft_benches`, `free_sapling_tasks`, `free_order_targets` y contadores `workers_*`.
  - `src/engine/luaPresets.ts` importa `default_colony.lua?raw` directamente como única fuente de verdad.
- **Resoluciones de sprites en `pixel_art/` y PNG (`592×848`)**:
  - **64×64 px**: Tierra (`4` + arena costera `earth[4]`), Piedra (`4`), Mar/Lagos (`4`), Árboles en 3 etapas (`trees_small`, `trees_medium`, `trees`), Refugio (`2`), Paredes 2.5D con zócalo (`16`), Puertas, Suelos, Mesa del Carpintero, Mesa de Cantero, Horno y Estatua.
  - **48×48 px**: Colonos humanos (`carry_kind: 0..=26`), Arbustos (`3`), Menas de piedra y carbón, Recursos (`0..=26`: semillas, carbón, ladrillos, brotes, etc.) y 6 Herramientas (`Shovel`, `Pickaxe`, `Sword`, `Axe`, `Hoe`, `Chisel`).
  - `export_atlas_png` mide **`592×848`** px (`11` filas). Peso actual del binario WASM release: **`894,515` bytes (`874 KiB`, `308,030` bytes con gzip)**.

## 4. Presentación WebGPU, Canvas 2D y Formato Horizontal

- **Regla crítica de `<canvas>` (`useColonyEngine.ts` + `webgpuRenderer.ts`)**: un `<canvas>` HTML no puede cambiar entre contextos incompatibles una vez adquirido el primero. Por ello **`createWebGpuPresenter(canvas)` DEBE ejecutarse antes de llamar a `canvas.getContext('2d', { alpha: false })`**. Solo si WebGPU no está disponible o falla el adaptador/device se inicializa Canvas 2D (`canvas.dataset.renderer = 'webgpu' | 'canvas2d'`).
- El `<canvas>` utiliza `touch-none` (`touch-action: none`) para que el navegador móvil entregue eventos multipuntero limpios al arrastre RimWorld y al gesto de pellizco (`computePinchZoom`).
- En dispositivos táctiles (`(pointer: coarse)`), `CameraDpad` arranca oculto por defecto y puede mostrarse u ocultarse desde `PauseModal.tsx`.
- En móvil vertical (`< 768px`), el botón `portrait-fullscreen-btn` ejecuta `requestLandscapeFullscreen()` al tocarlo.
