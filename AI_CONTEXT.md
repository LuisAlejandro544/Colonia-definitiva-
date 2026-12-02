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

## 3. Reglas de Simulación Autónoma, Designaciones, Profesiones y Pixel Art

- **Sin control manual de desplazamiento**: `click_screen(sx, sy)` en `lib.rs` únicamente selecciona/inspecciona colonos, objetos del piso o props (y limpia `selected_colonist_id` al hacer clic fuera de un colono). Toda locomoción y asignación de tareas ocurre dentro de `lua_vm.rs` + `world.rs`.
- **Estado inicial limpio de colonia**:
  - `selected_colonist_id = None` al fundar la colonia (el menú del colono no aparece abierto por defecto; se cierra con la `X` o haciendo clic fuera).
  - `storage_cells_count = 0` al inicio (sin zona de almacenamiento precreada).
  - Todos los árboles y menas de roca nacen con `designated = false`; los colonos pasean tranquilos (`Wander`) hasta que el jugador designa `Talar`, `Minar` o pinta un almacén.
- **Tamaños de mapa dinámicos (`map_size_code`: `0..=3`)**:
  - `0` -> **Pequeño** (`32×32`, 5 colonos)
  - `1` -> **Mediano** (`44×44`, 6 colonos)
  - `2` -> **Grande** (`64×64`, 8 colonos)
  - `3` -> **Coloso** (`88×88`, 10 colonos)
- **Generación procedural variada (`BiomeArchetype`)**:
  - Cada semilla no fija (`generateCryptoRandomSeed()`) selecciona un arquetipo (`TemperateContinent`, `MountainRidge`, `Archipelago`, `CoastalPeninsula`, `LushWetland`, `AridPlateau`) con *domain warping* para que cada mundo tenga proporciones reales distintas de tierra, costa y montaña.
- **Profesiones (`ProfessionKind`, máx. 5 por colono)**:
  - `0=Leñador`, `1=Minero`, `2=Granjero`, `3=Médico`, `4=Transportador`, `5=Constructor`, `6=Cocinero`.
  - Cada colono acepta entre `1` y `5` profesiones activas (`MAX_COLONIST_PROFESSIONS = 5`), ganando XP al completar tareas bien y subiendo de nivel (`xp_to_next(level) = 60 + (level - 1) * 40`).
- **Resoluciones de sprites en `pixel_art.rs`**:
  - **64×64 px**: Tierra (4 variantes sin costuras vía `tiled_fbm_2d`), Piedra (4 variantes), Mar (profundo y costero estáticos), Árboles (4 especies), Refugio.
  - **48×48 px**: Colonos humanos procedurales (con manos articuladas, herramienta equipada y objeto acarreado `carry_kind: 0..=7`), Arbustos (3 especies), **Menas de roca (`ores`: 3 variantes `48×48`)**, Recursos (3 tipos), y **5 Herramientas (`ToolKind`)**: `Shovel` (Pala), `Pickaxe` (Pico), `Sword` (Espada), `Axe` (Hacha), `Hoe` (Azada).
- **Hoja Atlas PNG (`export_atlas_png`)**: Dimensiones fijas `592×474` px distribuidas en 6 filas (incluyendo herramientas `48×48` en Fila 4 y colonos con herramientas/cargas en Filas 5–6).

## 4. Diseño UI y Formato Horizontal

- El juego prioriza **formato horizontal** (`16:9` / landscape) en móvil y escritorio, manteniendo >85% del viewport libre para el lienzo `<canvas>` pixel-perfect (`image-rendering: pixelated`).
- En móvil vertical (`< 768px`), la barra superior se envuelve limpiamente y el aviso de rotación (`portraitHint`) se ubica debajo de la barra superior sin tapar el inspector ni los pinceles de zona/designación.
