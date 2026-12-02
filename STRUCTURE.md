# STRUCTURE — Arquitectura de Carpetas y Módulos

```text
.
├── engine-wasm/                  # Núcleo nativo en Rust 1.100.1 + Lua 5.5.1 (compila a WASM)
│   ├── Cargo.toml                # Dependencias permisivas: wasm-bindgen, js-sys, png, libm, cc
│   ├── build.rs                  # Compila Lua 5.5.1 + wasm_libc para wasm32 o host nativo
│   ├── vendor/lua-5.5.1/         # Código fuente C y cabeceras .h obligatorias en compilación de Lua 5.5.1
│   ├── wasm_libc/                # Sandbox C99 mínimo para compilar Lua sin WASI/sistema operativo
│   │   ├── include/              # Cabeceras C (.h) mínimas necesarias para clang (stdio, stdlib, math, setjmp, etc.)
│   │   ├── wasm_lua_cfg.h        # Trampolín de excepciones LUAI_TRY/LUAI_THROW vía JS
│   │   ├── lua_bridge.c          # Helpers C para registrar colony.* y ejecutar pcall desde Rust
│   │   └── wasm_libc.c           # Asignador (delega a Rust) y stubs seguros de stdio/time/math
│   └── src/
│       ├── lib.rs                # Bindings wasm-bindgen (ColonyEngine: setup_colony, zonas, designaciones, profesiones, HUD JSON)
│       ├── noise.rs              # SplitMix64, hash2d, fbm_2d y ruido toroidal tiled_fbm_2d
│       ├── pixel_art.rs          # Sprites 64x64 y 48x48 (humanos, 3 menas de roca, 5 herramientas y carga en mano)
│       ├── world.rs              # Mapas 32..88, 6 biomas estilo RimWorld, 7 profesiones (máx. 5/XP), zonas, FloorItem y render Y-sort
│       ├── lua_vm.rs             # VM Lua 5.5.1 embebida y API autónoma colony.* (órdenes designadas y profesiones)
│       └── png_export.rs         # Codificador PNG nativo para hoja Atlas (592x474) y mapa dinámico
├── src/
│   ├── main.tsx                  # Punto de entrada React 19
│   ├── index.css                 # Tema oscuro orgánico (Tailwind v4) y clase .pixel-canvas
│   ├── App.tsx                   # Orquestador de pantallas, bucle RAF 60 FPS, pinceles de almacén/tala/minería e inspección
│   ├── wasm-pkg/                 # Artefactos compilados por wasm-pack (JS glue + .wasm)
│   ├── engine/
│   │   ├── wasmBridge.ts         # Cargador asíncrono WASM y parseo de snapshots JSON
│   │   ├── gameState.ts          # Tamaños de mapa (32/44/64/88), 7 profesiones (máx. 5), pinceles (almacén/talar/minar)
│   │   ├── gameState.test.ts     # Pruebas unitarias Node (`node:test`) de gameState.ts
│   │   ├── luaPresets.ts         # Presets autónomos en Lua 5.5.1 (Tranquilo/Designado, Leñador/Minero, Acarreo)
│   │   └── audio.ts              # Sintetizador WebAudio sutil (clics y colocación de zonas/órdenes)
│   └── components/
│       ├── GameIcons.tsx         # Emblema SVG y glifos de recursos / colono humano
│       ├── LoadingScreen.tsx     # Pantalla de carga del binario WASM + barra de progreso
│       ├── TitleScreen.tsx       # Menú principal sobre fondo panorámico vivo del motor
│       ├── ColonySetupModal.tsx  # Modal inicial: nombre de colonia + tamaño de mapa + semilla aleatoria
│       ├── GameHud.tsx           # HUD perimetral (bioma, almacén, pinceles Talar/Minar/+Almacén, inspector cerrable con profesiones)
│       ├── AtlasModal.tsx        # Visor y descargador .PNG generado en Rust WASM (incluye 5 herramientas)
│       ├── LuaEditorModal.tsx    # Editor en vivo de scripts Lua 5.5.1 con consola de salida
│       └── PauseModal.tsx        # Menú de pausa e inicio de nueva colonia aleatoria
├── index.html                    # Metadatos HTML y fuentes (Bricolage Grotesque, Plus Jakarta Sans)
├── metadata.json                 # Metadatos del applet
└── package.json                  # Scripts Vite, React 19, Tailwind CSS, TypeScript
```

## Flujo de Datos por Frame (60 FPS)

1. **`App.tsx` (`requestAnimationFrame`)** llama `engine.step(dt * speed)` y `engine.render_frame()` en Rust WASM.
2. **`world.rs`** ejecuta la simulación física autónoma (deambular tranquilo por defecto, talar árboles o minar menas designadas, sumar XP y subir niveles de profesión, recoger objetos del suelo, acarrear al almacén), invoca `lua_vm.tick(world)` cada `0.25s`, ordena props, objetos del piso y colonos por coordenada `Y`, y dibuja directamente sobre `framebuffer: Vec<u8>`.
3. **`App.tsx`** copia la vista `Uint8ClampedArray` al `<canvas>` con `imageSmoothingEnabled = false`.
4. Cada ~160 ms (~6 Hz), React lee `get_hud_json()` para actualizar **`GameHud.tsx`** (bioma, órdenes activas, almacén e inspector opcional de colono) sin bloquear el renderizado a 60 FPS.
