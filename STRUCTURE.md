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
│       ├── lib.rs                # Bindings wasm-bindgen (ColonyEngine: setup_colony, zonas, paredes, cultivos, profesiones, HUD JSON)
│       ├── noise.rs              # SplitMix64, hash2d, fbm_2d y ruido toroidal tiled_fbm_2d
│       ├── pixel_art.rs          # Sprites 64x64 (terrenos, árboles, refugio, 16 variantes conectadas de paredes/planos de troncos, cultivos) y 48x48 (humanos con Sleep, menas, 5 herramientas rediseñadas, 4 maderas de bioma, Palos, papas/zanahorias)
│       ├── world.rs              # Mapas 32..88, arquetipos y biomas espaciales regionales, cercanía al spawn, anti-bloqueo, 7 profesiones (máx. 5/XP), paredes conectadas, cultivos, corte de arbustos y render 16.16
│       ├── lua_vm.rs             # VM Lua 5.5.1 embebida y API autónoma colony.* (flujo secuencial sin bloqueo, herramientas estrictas, sueño, paredes, cultivos, arbustos, almacenamiento)
│       └── png_export.rs         # Codificador PNG nativo para hoja Atlas (592x548) y mapa dinámico (biomas regionales, almacenamiento, cultivos y paredes)
├── src/
│   ├── main.tsx                  # Punto de entrada React 19
│   ├── index.css                 # Tema oscuro orgánico (Tailwind v4) y clase .pixel-canvas
│   ├── App.tsx                   # Orquestador de pantallas, bucle RAF optimizado (skip en pausa + alpha:false), aviso horizontal fullscreen y pinceles
│   ├── wasm-pkg/                 # Artefactos compilados por wasm-pack (JS glue + .wasm)
│   ├── engine/
│   │   ├── wasmBridge.ts         # Cargador asíncrono WASM y parseo de snapshots JSON
│   │   ├── gameState.ts          # Tamaños de mapa, 7 profesiones, cultivos Papas/Zanahorias, pinceles (incluyendo designate_cut) y helper requestLandscapeFullscreen
│   │   ├── gameState.test.ts     # Pruebas unitarias Node (`node:test`) de gameState.ts
│   │   ├── luaPresets.ts         # Presets autónomos en Lua 5.5.1 (flujo anti-bloqueo, corte de arbustos y paseo cercano al spawn)
│   │   └── audio.ts              # Sintetizador WebAudio sutil (clics y colocación de zonas/órdenes)
│   └── components/
│       ├── GameIcons.tsx         # Emblema SVG y glifos de recursos (incluyendo IconSticks) / colono humano
│       ├── LoadingScreen.tsx     # Pantalla de carga del binario WASM + barra de progreso
│       ├── TitleScreen.tsx       # Menú principal sobre fondo panorámico vivo del motor
│       ├── ColonySetupModal.tsx  # Modal inicial: nombre de colonia + tamaño de mapa + semilla aleatoria
│       ├── GameHud.tsx           # HUD perimetral (bioma bajo cámara, maderas/palos, +Almacén, Pared, Cultivo, Talar, Minar, Cortar, inspectores)
│       ├── AtlasModal.tsx        # Visor y descargador .PNG generado en Rust WASM (incluye 5 herramientas, Palos, 4 maderas y paredes de troncos)
│       ├── LuaEditorModal.tsx    # Editor en vivo de scripts Lua 5.5.1 con consola de salida
│       └── PauseModal.tsx        # Menú de pausa e inicio de nueva colonia aleatoria
├── index.html                    # Metadatos HTML y fuentes (Bricolage Grotesque, Plus Jakarta Sans)
├── metadata.json                 # Metadatos del applet
└── package.json                  # Scripts Vite, React 19, Tailwind CSS, TypeScript
```

## Flujo de Datos por Frame (60 FPS)

1. **`App.tsx` (`requestAnimationFrame`)** llama `engine.step(dt * speed)` y `engine.render_frame()` en Rust WASM solo cuando la simulación está activa (`title` o `playing` sin modales), evitando gasto de CPU en pausa.
2. **`world.rs`** ejecuta la simulación física autónoma (deambular tranquilo anclado al spawn, recuperación anti-atascos, sueño si `energy <= 0.01`, compatibilidad estricta herramienta-labor, tala de árboles por especie, minado, corte de arbustos -> `Palos`, construcción de paredes conectadas de troncos, siembra/cosecha de Papas y Zanahorias y acarreo), invoca `lua_vm.tick(world)` cada `0.25s`, ordena entidades por `Y` y blitea en punto fijo `16.16`.
3. **`App.tsx`** copia la vista `Uint8ClampedArray` al `<canvas>` con contexto `{ alpha: false }` e `imageSmoothingEnabled = false`.
4. Cada ~160 ms (~6 Hz), React lee `get_hud_json()` para actualizar **`GameHud.tsx`** (bioma bajo cámara, madera total/especies, palos, piedra, alimento/papas/zanahorias, órdenes activas e inspectores cerrables) sin bloquear el renderizado a 60 FPS.
