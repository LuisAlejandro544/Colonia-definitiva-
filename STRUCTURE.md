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
│       ├── lib.rs                # Fachada wasm-bindgen (ColonyEngine: guía de bioma, arrastre RimWorld, inspección universal y PNG)
│       ├── wasm_runtime.rs       # Símbolos C/JS para memoria (rust_alloc/free/realloc), trigonometría libm y trampolines de error Lua en WASM
│       ├── hud_snapshot.rs       # Serialización JSON de colonia, carbón, cantería, brotes, durabilidad y manual `selectedObject` (~6 Hz)
│       ├── noise.rs              # SplitMix64, hash2d, fbm_2d, contrast_fbm_2d y ruido toroidal tiled_fbm_2d
│       ├── pixel_art/            # Generación procedural de sprites pixel art (64x64 y 48x48)
│       │   ├── mod.rs            # Tipos base Rgba/Sprite, composición PixelAtlas, re-exportaciones y pruebas de dimensiones
│       │   ├── colonist.rs        # Animaciones humanas (Sleep/Walk/Work/Carry/Swim), corona del Líder, Cincel y carga de ítems 0..=26 (48x48)
│       │   ├── terrain.rs        # Tierra/arena/musgo suavizado/piedra/mar/lagos (64x64), árboles en 3 etapas, refugio y arbustos
│       │   ├── items.rs          # 6 herramientas (incluye Cincel), 4 maderas, palos, menas (piedra/carbón), cultivos, semillas, ladrillos y brotes (48x48)
│       │   └── walls.rs          # Paredes 2.5D con zócalo/corona NESW, puertas, suelos, Mesa Carpintero, Mesa Cantero, Horno y Estatua (64x64)
│       ├── world/                # Simulación del mundo modularizada sin duplicación
│       │   ├── mod.rs            # Struct World, constructor guiado, regeneración, reservas unificadas y pruebas unitarias
│       │   ├── types.rs          # Costes, CraftRecipe (0..=7), durabilidad/categoría/uso por ítem, DragPreviewState y 8 profesiones (Masón)
│       │   ├── worldgen.rs       # Generación única con guía opcional, mares, lagos interiores, menas de carbón, bosques densos y brotes iniciales
│       │   ├── zones.rs          # Almacén, muros, puertas, suelos, talleres (auto_craft=false), hornos, estatuas, siembra persistente y arrastre RimWorld
│       │   ├── pathfinding.rs    # Terreno transitable (puertas abiertas), eyección de muros unificada y BFS reutilizable
│       │   ├── sim.rs            # Paso físico 60Hz, entrega personal de órdenes por el Líder, desgaste artesanal y crecimiento arbóreo
│       │   ├── focus.rs          # Árbol de Enfoque (6 nodos), progresión automática/manual y elección del Líder por atributo
│       │   └── render.rs         # Render 2.5D 16.16, zócalos de suelo, musgo suavizado, previsualización de arrastre y árboles por etapa
│       ├── lua_vm/               # Máquina virtual Lua 5.5.1 embebida y puente de IA autónoma
│       │   ├── mod.rs            # Ciclo de vida LuaVm (carga/eval/tick), Drop y pruebas unitarias Lua (incluye cantería y brotes)
│       │   ├── ffi.rs            # Declaraciones extern "C" hacia Lua 5.5.1 y utilidades seguras de pila
│       │   ├── colony_api.rs     # Puente host colony.* (carbón, cantería por objeto fabricado, siembra persistente, líder y anti-aglomeración)
│       │   └── default_colony.lua # Script autónomo multi-tarea en Lua 5.5.1 (prioriza entrega de órdenes del Líder)
│       └── png_export.rs         # Codificador PNG nativo para hoja Atlas (592x848, 11 filas), mapa mundial y preview_world_map_png
├── src/
│   ├── main.tsx                  # Punto de entrada React 19
│   ├── index.css                 # Tema oscuro orgánico (Tailwind v4) y clase .pixel-canvas
│   ├── App.tsx                   # Orquestador de pantallas, modales, cruceta auto-ocultable en táctil y enlace con WASM
│   ├── wasm-pkg/                 # Artefactos compilados por wasm-pack (JS glue + .wasm)
│   ├── engine/
│   │   ├── wasmBridge.ts         # Cargador asíncrono WASM, vista previa PNG y parseo seguro de snapshots JSON
│   │   ├── webgpuRenderer.ts     # Presentador WebGPU pixel-perfect (WGSL) con selección hacia Canvas 2D
│   │   ├── gameState.ts          # Tamaños, guías de bioma, recetas (0..=7), categorías de barra, arrastre RimWorld, pinch-zoom y stats HUD
│   │   ├── gameState.test.ts     # 17 pruebas unitarias Node (`node:test`) de gameState.ts, arrastre RimWorld y selectRendererKind
│   │   ├── luaPresets.ts         # Presets autónomos en Lua 5.5.1 (importa default_colony.lua sin duplicar)
│   │   └── audio.ts              # Sintetizador WebAudio sutil (clics y colocación de zonas/órdenes)
│   ├── hooks/
│   │   ├── useColonyEngine.ts    # Arranque WASM, vista previa PNG, negociación WebGPU vs Canvas 2D, aviso móvil y HUD
│   │   ├── useGameLoop.ts        # Bucle RAF a 60 FPS (WebGPU o Canvas 2D fallback), paneo WASD y atajos de teclado
│   │   └── useCanvasControls.ts  # Manejadores de puntero, arrastre táctico RimWorld, pellizco multitáctil, rueda y selección
│   └── components/
│       ├── GameIcons.tsx         # Emblema SVG y glifos de recursos (`IconCoal`, `IconBricks`, `IconFurnace`, `IconStatue`, `IconSapling`, etc.)
│       ├── LoadingScreen.tsx     # Pantalla de carga del binario WASM + barra de progreso
│       ├── TitleScreen.tsx       # Menú principal sobre fondo panorámico vivo del motor
│       ├── ColonySetupModal.tsx  # Modal inicial: nombre, tamaño, guía opcional de terreno y vista previa PNG en vivo
│       ├── FocusTreeModal.tsx    # Modal de Árbol de Enfoque (6 nodos, auto/manual) y selector de criterio del Líder
│       ├── GameHud.tsx           # Contenedor perimetral del HUD con insignia de arrastre vivo, inspectores y cruceta condicional
│       ├── hud/                  # Subcomponentes modulares del HUD en partida
│       │   ├── HudTopBar.tsx     # Barra clicable (Resumen de Recursos), bioma, líder, menú Más en móvil y controles
│       │   ├── ColonistInspector.tsx # Inspector cerrable de colono (corona, 5 stats, carga y 8 profesiones con Masón)
│       │   ├── CarpenterInspector.tsx # Inspector de taller (Carpintero/Cantero) con durabilidad, cola manual y Auto: No por defecto
│       │   ├── FarmInspector.tsx # Inspector cerrable de parcela agrícola mostrando semillas disponibles de Papa y Zanahoria
│       │   ├── ObjectManualInspector.tsx # Manual cerrable de objetos/muros/puertas/suelos/estructuras con categoría, durabilidad, uso y receta
│       │   ├── BrushToolbar.tsx  # Barra compacta de 1 fila con 3 pestañas (Construir, Zonas y Flora, Órdenes) + botón Inspeccionar
│       │   └── CameraDpad.tsx    # Cruceta direccional 3x3 (oculta por defecto en pantallas táctiles)
│       ├── AtlasModal.tsx        # Visor y descargador .PNG generado en Rust WASM (`592×848`)
│       ├── LuaEditorModal.tsx    # Editor en vivo de scripts Lua 5.5.1 con consola de salida
│       └── PauseModal.tsx        # Menú de pausa con interruptor de cruceta táctil e inicio de nueva colonia aleatoria
├── index.html                    # Metadatos HTML y fuentes (Bricolage Grotesque, Plus Jakarta Sans)
├── metadata.json                 # Metadatos del applet
└── package.json                  # Scripts Vite, React 19, Tailwind CSS, TypeScript
```

## Flujo de Datos por Frame (60 FPS)

1. **`useGameLoop.ts` (`requestAnimationFrame`)** llama `engine.step(dt * speed)` y `engine.render_frame()` en Rust WASM solo cuando la simulación está activa (`title` o `playing` sin modales).
2. **`world/sim.rs`** aplica multiplicadores de **`ColonistStats`**, bonos del **`Árbol de Enfoque`**, entrega personal de órdenes por el **Líder** (`RelayOrder`), velocidades sobre **suelo de tablones (`+25%`)**, riego agrícola con **cubos**, siembra con consumo de **semillas**, crecimiento de **brotes de árbol** en 3 etapas, calor de **hornos** (`+18%`), aura de **estatuas** (`+12%`), carpintería/cantería, e invoca `lua_vm.tick(world)` cada `0.25s`. **`world/render.rs`** blitea en punto fijo `16.16`.
3. **`useColonyEngine.ts` + `useGameLoop.ts`** negocian **`createWebGpuPresenter(canvas)`** al inicializar; si hay soporte, **`webgpuRenderer.ts`** sube el buffer RGBA vía `queue.writeTexture` y lo dibuja con muestreo *nearest-neighbor*; en caso contrario, usa Canvas 2D (`{ alpha: false }`, `imageSmoothingEnabled = false`).
4. Cada ~160 ms (~6 Hz), React lee `get_hud_json()` (generado por **`hud_snapshot.rs`**) para actualizar **`GameHud.tsx`** y **`FocusTreeModal.tsx`** sin bloquear los 60 FPS.
