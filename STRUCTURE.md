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
│       ├── lib.rs                # Fachada wasm-bindgen (ColonyEngine: ciclo de vida, cámara, pinceles, carpintería, profesiones y PNG)
│       ├── wasm_runtime.rs       # Símbolos C/JS para memoria (rust_alloc/free/realloc), trigonometría libm y trampolines de error Lua en WASM
│       ├── hud_snapshot.rs       # Serialización JSON estructurada del estado de colonia, colonos (con stats), mesas de carpintero y parcelas (~6 Hz)
│       ├── noise.rs              # SplitMix64, hash2d, fbm_2d y ruido toroidal tiled_fbm_2d
│       ├── pixel_art/            # Generación procedural de sprites pixel art (64x64 y 48x48)
│       │   ├── mod.rs            # Tipos base Rgba/Sprite, composición PixelAtlas, re-exportaciones y pruebas de dimensiones
│       │   ├── colonist.rs        # Animaciones humanas (Sleep/Walk/Work/Carry/Swim), corona del Líder y carga de ítems 0..=20 (48x48)
│       │   ├── terrain.rs        # Baldosas de tierra/arena costera/piedra/mar (64x64), árboles por bioma, refugio y arbustos (48x48)
│       │   ├── items.rs          # 5 herramientas, 4 maderas, palos, menas, cultivos, semillas (Papa/Zanahoria) y 5 ítems de carpintería (48x48)
│       │   └── walls.rs          # Paredes conectadas NESW, puertas de madera, suelos de tablones y Mesa del Carpintero (64x64)
│       ├── world/                # Simulación del mundo modularizada sin duplicación
│       │   ├── mod.rs            # Struct World, constructor, regeneración, reservas unificadas y 23 pruebas unitarias
│       │   ├── types.rs          # Constantes de coste, CraftRecipe (0..=4), WallState/FloorState, ColonistStats (3..=10) y profesiones
│       │   ├── worldgen.rs       # Generación orgánica por semilla, arena costera, bosques densos FBM, stats y semillas iniciales
│       │   ├── zones.rs          # Almacenamiento, muros, puertas, suelos, mesas, cultivos (consumo de semillas) y borrado
│       │   ├── pathfinding.rs    # Terreno transitable (puertas abiertas), eyección de muros unificada y BFS reutilizable
│       │   ├── sim.rs            # Paso físico 60Hz, entrega personal de órdenes por el Líder (RelayOrder), bonos y sueño
│       │   ├── focus.rs          # Árbol de Enfoque (6 nodos), progresión automática/manual y elección del Líder por atributo
│       │   └── render.rs         # Renderizador 2.5D 16.16, dithering de terreno, bordes de zona, corona dorada y aura moral
│       ├── lua_vm/               # Máquina virtual Lua 5.5.1 embebida y puente de IA autónoma
│       │   ├── mod.rs            # Ciclo de vida LuaVm (carga/eval/tick), Drop y pruebas unitarias Lua (incluye relevo del Líder)
│       │   ├── ffi.rs            # Declaraciones extern "C" hacia Lua 5.5.1 y utilidades seguras de pila
│       │   ├── colony_api.rs     # Puente host colony.* (workers_*, semillas, líder, orden pendiente, anti-aglomeración)
│       │   └── default_colony.lua # Script autónomo multi-tarea en Lua 5.5.1 (prioriza entrega de órdenes del Líder)
│       └── png_export.rs         # Codificador PNG nativo para hoja Atlas (592x704, 9 filas) y mapa dinámico de semilla
├── src/
│   ├── main.tsx                  # Punto de entrada React 19
│   ├── index.css                 # Tema oscuro orgánico (Tailwind v4) y clase .pixel-canvas
│   ├── App.tsx                   # Orquestador ligero de pantallas, modales y composición de hooks WASM/canvas
│   ├── wasm-pkg/                 # Artefactos compilados por wasm-pack (JS glue + .wasm)
│   ├── engine/
│   │   ├── wasmBridge.ts         # Cargador asíncrono WASM y parseo de snapshots JSON
│   │   ├── webgpuRenderer.ts     # Presentador WebGPU pixel-perfect (WGSL) con selección hacia Canvas 2D
│   │   ├── gameState.ts          # Tamaños de mapa, recetas, stats HUD, semillas, criterios de líder, enfoque y pantalla completa
│   │   ├── gameState.test.ts     # 15 pruebas unitarias Node (`node:test`) de gameState.ts y selectRendererKind
│   │   ├── luaPresets.ts         # Presets autónomos en Lua 5.5.1 (importa default_colony.lua sin duplicar)
│   │   └── audio.ts              # Sintetizador WebAudio sutil (clics y colocación de zonas/órdenes)
│   ├── hooks/
│   │   ├── useColonyEngine.ts    # Arranque WASM, negociación WebGPU vs Canvas 2D (`dataset.renderer`), aviso móvil y HUD
│   │   ├── useGameLoop.ts        # Bucle RAF a 60 FPS (WebGPU o Canvas 2D fallback), paneo WASD y atajos de teclado
│   │   └── useCanvasControls.ts  # Manejadores de puntero, arrastre de cámara, rueda de zoom y aplicación de pinceles
│   └── components/
│       ├── GameIcons.tsx         # Emblema SVG y glifos de recursos (`IconSeeds`, `IconCrown`, `IconFocus`, `IconPlank`, etc.)
│       ├── LoadingScreen.tsx     # Pantalla de carga del binario WASM + barra de progreso
│       ├── TitleScreen.tsx       # Menú principal sobre fondo panorámico vivo del motor
│       ├── ColonySetupModal.tsx  # Modal inicial: nombre de colonia + tamaño de mapa + semilla aleatoria
│       ├── FocusTreeModal.tsx    # Modal de Árbol de Enfoque (6 nodos, auto/manual) y selector de criterio del Líder
│       ├── GameHud.tsx           # Contenedor perimetral del HUD que compone barra superior, inspectores, pinceles y cruceta
│       ├── hud/                  # Subcomponentes modulares del HUD en partida
│       │   ├── HudTopBar.tsx     # Bioma, semillas (P/Z), badge del Líder + botón Enfoque, inventario y velocidad
│       │   ├── ColonistInspector.tsx # Inspector cerrable de colono (corona/espera de orden, 5 stats, carga y 7 profesiones)
│       │   ├── CarpenterInspector.tsx # Inspector cerrable de Mesa del Carpintero (5 recetas, encargos y toggle Auto)
│       │   ├── FarmInspector.tsx # Inspector cerrable de parcela agrícola mostrando semillas disponibles de Papa y Zanahoria
│       │   ├── BrushToolbar.tsx  # Selector de semilla (+ botón Enfoque) y pinceles del mapa
│       │   └── CameraDpad.tsx    # Cruceta direccional 3x3 para mover la cámara en pantalla táctil o escritorio
│       ├── AtlasModal.tsx        # Visor y descargador .PNG generado en Rust WASM (`592×704`)
│       ├── LuaEditorModal.tsx    # Editor en vivo de scripts Lua 5.5.1 con consola de salida
│       └── PauseModal.tsx        # Menú de pausa e inicio de nueva colonia aleatoria
├── index.html                    # Metadatos HTML y fuentes (Bricolage Grotesque, Plus Jakarta Sans)
├── metadata.json                 # Metadatos del applet
└── package.json                  # Scripts Vite, React 19, Tailwind CSS, TypeScript
```

## Flujo de Datos por Frame (60 FPS)

1. **`useGameLoop.ts` (`requestAnimationFrame`)** llama `engine.step(dt * speed)` y `engine.render_frame()` en Rust WASM solo cuando la simulación está activa (`title` o `playing` sin modales).
2. **`world/sim.rs`** aplica multiplicadores de **`ColonistStats`**, bonos del **`Árbol de Enfoque`**, entrega personal de órdenes por el **Líder** (`RelayOrder`), velocidades sobre **suelo de tablones (`+25%`)**, riego agrícola con **cubos**, siembra con consumo de **semillas**, descanso con **vasos + barriles**, apertura automática de **puertas**, carpintería, e invoca `lua_vm.tick(world)` cada `0.25s`. **`world/render.rs`** blitea en punto fijo `16.16`.
3. **`useColonyEngine.ts` + `useGameLoop.ts`** negocian **`createWebGpuPresenter(canvas)`** al inicializar; si hay soporte, **`webgpuRenderer.ts`** sube el buffer RGBA vía `queue.writeTexture` y lo dibuja con muestreo *nearest-neighbor*; en caso contrario, usa Canvas 2D (`{ alpha: false }`, `imageSmoothingEnabled = false`).
4. Cada ~160 ms (~6 Hz), React lee `get_hud_json()` (generado por **`hud_snapshot.rs`**) para actualizar **`GameHud.tsx`** y **`FocusTreeModal.tsx`** sin bloquear los 60 FPS.
