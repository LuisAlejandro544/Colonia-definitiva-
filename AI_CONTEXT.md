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

## 3. Reglas de Simulación Autónoma, Carpintería, Estadísticas y Pixel Art

- **Arquitectura modular del mundo (`engine-wasm/src/world/`)**:
  - `mod.rs` (estado `World`, `release_colonist_reservations`, `recount_storage_totals`, 23 tests), `types.rs` (costes, recetas, stats, enums), `worldgen.rs` (biomas con *domain warping* `0.036`, arena costera `earth[4]`, bosques densos `grove_mask`, núcleo de refugio `3×3` y `6+6` semillas iniciales), `zones.rs` (almacén, muros, puertas, suelos, mesas, cultivos con consumo de semillas y BFS agrícola), `pathfinding.rs` (BFS reutilizable, puertas transitables y eyección de muros), `sim.rs` (simulación física, entrega personal de órdenes del Líder y bonos), `focus.rs` (6 nodos del Árbol de Enfoque y elección del Líder) y `render.rs` (render 2.5D, *dithering* costero/terreno y corona dorada).
- **Sin control manual de desplazamiento**: `click_screen(sx, sy)` en `lib.rs` únicamente selecciona colonos, Mesas del Carpintero, objetos, props o cultivos.
- **Líder electo, entrega personal (`RelayOrder`) y Árbol de Enfoque (`focus.rs`)**:
  - `LeaderCriterion` (`0=Strongest`, `1=Charismatic`, `2=Enduring`) elige dinámicamente al colono líder según la estadística dominante; si empata, prefiere al primero por índice.
  - Cuando el jugador designa trabajo (`Talar`, `Minar`, `Cortar`, `Cultivo`, `Pared`, `Puerta`, `Suelo`, `Mesa`), los colonos no líderes quedan con `order_confirmed = false` hasta que el Líder se acerca (`<= 44 px`, acción `RelayOrder`); existe un respaldo temporal de `6.5 s` si algún obstáculo impide acercarse.
  - `FocusTreeState` acumula XP y avanza entre `6` nodos (`Voto del Líder`, `Voz de Mando`, `Semillero Comunal`, `Marcha Coordinada`, `Ensamble Maestro`, `Cosecha Fértil`) en modo automático (`auto_enabled`) o manual.
- **Semillas reales y objetos en piso/mano (`carry_kind 0..=20`)**:
  - Sembrar papas o zanahorias sobre tierra `Untilled` requiere `seed_count_for(crop) > 0`; cada siembra consume `1` semilla, cada cosecha genera `2 + bonus_seed_drop()` semillas, y cortar arbustos tiene `~50%` de probabilidad de soltar una semilla silvestre.
  - Sprites `48×48`: `Potato` (`8`), `Carrot` (`9`), `PotatoSeed` (`19`), `CarrotSeed` (`20`), visibles en el piso y en las manos del colono.
- **IA Lua dinámica balanceada (`default_colony.lua` + `colony_api.rs`)**:
  - `colony.get_stats()` expone `potato_seeds`, `carrot_seeds`, `free_order_targets`, `leader_id`, `leader_criterion` y `workers_*`.
  - Si `leader_id == colono.id` y `free_order_targets > 0`, `default_colony.lua` interrumpe el ocio del Líder para ejecutar `relay_order`.
  - `src/engine/luaPresets.ts` importa `default_colony.lua?raw` directamente como única fuente de verdad.
- **Mesa del Carpintero (`BenchState`, `WOOD_BENCH_COST = 6`, `CraftRecipe` `0..=4`)**:
  - Recetas: `Planks` (`2->4`), `Cup` (`1->2`), `Bucket` (`2->1`, hasta `+40%` crecimiento agrícola), `Door` (`3->1`), `Barrel` (`3->1`, junto a vasos hasta `+30%` descanso).
- **Suelos de Tablones (`PLANK_FLOOR_COST = 2`, `+25%` velocidad), Puertas (`WallState::WoodDoor`, apertura `<= 44 px`) y Estadísticas (`3..=10`)**:
  - `strength` (`3..5` carga y trabajo físico), `speed`, `dexterity`, `endurance`, `charisma` (aura `<= 140 px`).
- **Resoluciones de sprites en `pixel_art/` y PNG (`592×704`)**:
  - **64×64 px**: Tierra (`4` + `earth[4]` arena costera), Piedra (`4`), Mar (`4`), Árboles (`4`), Refugio (`2`), Tierra labrada, Papas/Zanahorias (`3` etapas), Paredes (`16`), Puertas, Suelos y Mesa del Carpintero.
  - **48×48 px**: Colonos humanos (`carry_kind: 0..=20`), Arbustos (`3`), Menas (`3`), Recursos (`0..=20`, incluidas **Semillas de Papa/Zanahoria**), y 5 Herramientas.
  - `export_atlas_png` mide **`592×704`** px (`9` filas).

## 4. Presentación WebGPU, Canvas 2D y Formato Horizontal

- **Regla crítica de `<canvas>` (`useColonyEngine.ts` + `webgpuRenderer.ts`)**: un `<canvas>` HTML no puede cambiar entre contextos incompatibles una vez adquirido el primero. Por ello **`createWebGpuPresenter(canvas)` DEBE ejecutarse antes de llamar a `canvas.getContext('2d', { alpha: false })`**. Solo si WebGPU no está disponible o falla el adaptador/device se inicializa Canvas 2D (`canvas.dataset.renderer = 'webgpu' | 'canvas2d'`).
- El juego prioriza **formato horizontal** (`16:9` / landscape) en móvil y escritorio, manteniendo >85% del viewport libre para `<canvas>` y deteniendo `step`/`render_frame` en `paused`.
- En móvil vertical (`< 768px`), el botón `portrait-fullscreen-btn` ejecuta `requestLandscapeFullscreen()` al tocarlo.
