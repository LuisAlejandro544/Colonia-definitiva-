# STRUCTURE — Arquitectura de Carpetas y Módulos

```text
.
├── .github/workflows/
│   └── rust-wasm-check.yml       # CI GitHub Actions: Rust 1.100.1 + Lua 5.5.1 + wasm-pack y reporte crudo (.txt)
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
│       │   ├── terrain.rs        # Tierra/arena/musgo suavizado/piedra/mar/lagos/ríos (64x64), árboles en 3 etapas, refugio y arbustos
│       │   ├── items.rs          # 6 herramientas (incluye Cincel), 4 maderas, palos, menas (piedra/carbón), cultivos, semillas, ladrillos y brotes (48x48)
│       │   └── walls.rs          # Paredes 2.5D con zócalo/corona NESW, puertas, suelos, Mesas orientables (0..=3), Horno y Estatua (64x64)
│       ├── world/                # Simulación del mundo modularizada por subcarpetas sin duplicación
│       │   ├── mod.rs            # Struct World, constructor guiado, rotación previa, scratch buffers y enlace de submódulos
│       │   ├── inventory.rs      # Recuento unificado de almacenes, zonas, planos, insumos entregados, brotes y reservas
│       │   ├── save_load.rs      # Codificador/decodificador SILT_RAIZ_SAVE_V1 del estado completo del mundo y Lua para OPFS
│       │   ├── tests.rs          # Pruebas unitarias del núcleo del mundo (generación, tala final, sed/ríos, rotación, logística y OPFS)
│       │   ├── types/            # Tipos, constantes y catálogos del mundo modularizados
│       │   │   ├── mod.rs        # Constantes globales, dimensiones de mapa, TileKind, TileBiome y re-exportaciones
│       │   │   ├── structures.rs # Props, muros, puertas, suelos, hornos, estatuas, parcelas y partículas
│       │   │   ├── recipes.rs    # Mesas artesanales (Carpintero/Cantero) y CraftRecipe (0..=7)
│       │   │   ├── items.rs      # FloorItemKind (0..=26), durabilidad, categoría y uso manual
│       │   │   └── colonist.rs   # Colonist, ColonistStats, ColonistIntent y 8 profesiones (Masón)
│       │   ├── worldgen/         # Generación procedural por semilla y guía de bioma
│       │   │   ├── mod.rs        # Orquestador regenerate_with_guided_config y consultas de costa/terreno
│       │   │   ├── terrain.rs    # Elevación FBM contrastada, lagos orgánicos y claro del refugio
│       │   │   ├── biomes_and_flora.rs # Macro-biomas, variantes de loseta, bosques, arbustos y menas (carbón/roca)
│       │   │   └── spawns.rs     # Herramientas iniciales (Cincel), semillas, brotes y colonos con stats
│       │   ├── zones/            # Zonas, planos, talleres y herramientas tácticas
│       │   │   ├── mod.rs        # Guardas compartidas de colocación, bioma en cámara y toggle de profesiones
│       │   │   ├── storage_and_orders.rs # Zonas de almacenamiento, consumo de stock/semillas y designaciones
│       │   │   ├── buildings.rs  # Planos de muros, puertas NESW, suelos, talleres, hornos y estatuas
│       │   │   ├── farming_and_flora.rs # Parcelas agrícolas (BFS contiguo) y zonas de siembra forestal
│       │   │   └── drag_brush.rs # Trazado ortogonal/rectangular estilo RimWorld y borrado con reembolso
│       │   ├── pathfinding.rs    # Terreno transitable (puertas abiertas), eyección de muros unificada y BFS reutilizable
│       │   ├── sim/              # Bucle de simulación autónomo (60 Hz)
│       │   │   ├── mod.rs        # SimContext con préstamos disjuntos y orquestación step_simulation
│       │   │   ├── environment.rs # Ciclo solar, flora, chispas, aura de moral, caché de rutas y eventos post-paso
│       │   │   ├── colonist_lifecycle.rs # Sueño, espera del Líder, validación de objetivo y movimiento con deslizamiento
│       │   │   ├── tasks_gather.rs # Equipamiento, hidratación en río, tala en golpe final, minería, arbustos, agricultura y brotes
│       │   │   └── tasks_build.rs # Acarreo físico a obra/talleres (SupplyBuild/SupplyBench), construcción, fabricación y entrega del Líder
│       │   ├── focus.rs          # Árbol de Enfoque (6 nodos), progresión automática/manual y elección del Líder por atributo
│       │   └── render/           # Renderizador por software 2.5D en punto fijo 16.16
│       │       ├── mod.rs        # Coordinador render_to_buffer y recorte de cámara RenderView
│       │       ├── primitives.rs # Blit 16.16, dígitos bitmap 3×5, rectángulos con alfa, anillos de selección y corona del Líder
│       │       ├── terrain_pass.rs # Losetas, ríos/lagos, transiciones orgánicas, acantilados, suelos, almacenes y cultivos
│       │       ├── entities_pass.rs # Ordenación por profundidad Y, ítems con cantidad, talleres rotados e insignias de entrega
│       │       └── overlays.rs   # Previsualización viva de arrastre RimWorld, partículas y tinte día/atardecer
│       ├── lua_vm/               # Máquina virtual Lua 5.5.1 embebida y puente de IA autónoma
│       │   ├── mod.rs            # Ciclo de vida LuaVm (carga/eval/tick), Drop y pruebas unitarias Lua (incluye cantería y brotes)
│       │   ├── ffi.rs            # Declaraciones extern "C" hacia Lua 5.5.1 y utilidades seguras de pila
│       │   ├── colony_api/       # Puente modular colony.* hacia el mundo activo
│       │   │   ├── mod.rs        # ACTIVE_WORLD, logs circulares, versión, bioma y registro global
│       │   │   ├── stats.rs      # colony.get_stats() y colony.get_colonists() con carga y profesiones
│       │   │   ├── queries.rs    # colony.find_nearest() con reparto anti-aglomeración y verificación de stock
│       │   │   └── commands.rs   # colony.command() con reservas exclusivas y entrega personal del Líder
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
│   │   ├── gameState.ts          # Fachada modular que reexporta constantes, tipos HUD, arrastre, reglas y viewport
│   │   ├── colonyConstants.ts    # Tamaños, guías de bioma, costes, recetas (0..=7), pinceles, profesiones y liderazgo
│   │   ├── hudTypes.ts           # Interfaces JSON del snapshot HUD (~6 Hz) y createInitialHudSnapshot
│   │   ├── dragGeometry.ts       # Categorías de barra y geometría de arrastre táctico estilo RimWorld
│   │   ├── colonyHelpers.ts      # Validadores de recetas/semillas/profesiones, rotación de mesas (0..3), semillas y formateadores
│   │   ├── opfsStorage.ts        # Persistencia local en Origin Private File System (OPFS) con ranuras con metadatos
│   │   ├── viewportUtils.ts      # Resolución pixel-art, coordenadas framebuffer, pinch-zoom y pantalla completa móvil
│   │   ├── gameState.test.ts     # 19 pruebas unitarias Node (`node:test`) de la lógica modular, OPFS, rotación y selectRendererKind
│   │   ├── luaPresets.ts         # Presets autónomos en Lua 5.5.1 (importa default_colony.lua sin duplicar)
│   │   └── audio.ts              # Sintetizador WebAudio sutil (clics y colocación de zonas/órdenes)
│   ├── hooks/
│   │   ├── useColonyEngine.ts    # Arranque WASM, vista previa PNG, serialización OPFS, WebGPU vs Canvas 2D y HUD
│   │   ├── useGameLoop.ts        # Bucle RAF a 60 FPS (WebGPU o Canvas 2D fallback), paneo WASD y atajos (P, M, R)
│   │   └── useCanvasControls.ts  # Manejadores de puntero, arrastre táctico RimWorld, pellizco multitáctil, rueda y selección
│   └── components/
│       ├── GameIcons.tsx         # Emblema SVG y glifos de recursos (`IconCoal`, `IconBricks`, `IconFurnace`, `IconStatue`, `IconSapling`, etc.)
│       ├── LoadingScreen.tsx     # Pantalla de carga del binario WASM + barra de progreso
│       ├── TitleScreen.tsx       # Menú principal con carga directa de partidas guardadas en OPFS
│       ├── ColonySetupModal.tsx  # Modal inicial: nombre, tamaño, guía opcional de terreno y vista previa PNG en vivo
│       ├── FocusTreeModal.tsx    # Modal de Árbol de Enfoque (6 nodos, auto/manual) y selector de criterio del Líder
│       ├── GameHud.tsx           # Contenedor perimetral del HUD con insignia de arrastre vivo, inspectores y cruceta condicional
│       ├── hud/                  # Subcomponentes modulares del HUD en partida
│       │   ├── HudTopBar.tsx     # Barra clicable (Resumen de Recursos con ríos/sed), bioma, líder, menú Más y alerta de sed
│       │   ├── ColonistInspector.tsx # Inspector cerrable de colono (energía, hidratación, corona, 5 stats, carga y 8 profesiones)
│       │   ├── CarpenterInspector.tsx # Inspector de taller (Carpintero/Cantero) con rotación 90°, insumos en obra/mesa y Auto: No
│       │   ├── FarmInspector.tsx # Inspector cerrable de parcela agrícola mostrando semillas disponibles de Papa y Zanahoria
│       │   ├── ObjectManualInspector.tsx # Manual cerrable de objetos/muros/puertas/suelos/estructuras con progreso de materiales en obra
│       │   ├── BrushToolbar.tsx  # Barra compacta de 1 fila con 3 pestañas, orientación previa de mesas y botón Inspeccionar
│       │   └── CameraDpad.tsx    # Cruceta direccional 3x3 (oculta por defecto en pantallas táctiles)
│       ├── AtlasModal.tsx        # Visor y descargador .PNG generado en Rust WASM (`592×848`)
│       ├── LuaEditorModal.tsx    # Editor en vivo de scripts Lua 5.5.1 con consola de salida
│       └── PauseModal.tsx        # Menú de pausa con guardado/carga/borrado OPFS, cruceta táctil e inicio de colonia
├── index.html                    # Metadatos HTML y fuentes (Bricolage Grotesque, Plus Jakarta Sans)
├── metadata.json                 # Metadatos del applet
└── package.json                  # Scripts Vite, React 19, Tailwind CSS, TypeScript
```

## Flujo de Datos por Frame (60 FPS)

1. **`useGameLoop.ts` (`requestAnimationFrame`)** llama `engine.step(dt * speed)` y `engine.render_frame()` en Rust WASM solo cuando la simulación está activa (`title` o `playing` sin modales).
2. **`world/sim/`** aplica multiplicadores de **`ColonistStats`**, bonos del **`Árbol de Enfoque`**, entrega personal de órdenes por el **Líder** (`RelayOrder`), velocidades sobre **suelo de tablones (`+25%`)**, riego agrícola con **cubos**, siembra con consumo de **semillas**, crecimiento de **brotes de árbol** en 3 etapas, calor de **hornos** (`+18%`), aura de **estatuas** (`+12%`), carpintería/cantería, e invoca `lua_vm.tick(world)` cada `0.25s`. **`world/render/`** blitea en punto fijo `16.16`.
3. **`useColonyEngine.ts` + `useGameLoop.ts`** negocian **`createWebGpuPresenter(canvas)`** al inicializar; si hay soporte, **`webgpuRenderer.ts`** sube el buffer RGBA vía `queue.writeTexture` y lo dibuja con muestreo *nearest-neighbor*; en caso contrario, usa Canvas 2D (`{ alpha: false }`, `imageSmoothingEnabled = false`).
4. Cada ~160 ms (~6 Hz), React lee `get_hud_json()` (generado por **`hud_snapshot.rs`**) para actualizar **`GameHud.tsx`** y **`FocusTreeModal.tsx`** sin bloquear los 60 FPS.
