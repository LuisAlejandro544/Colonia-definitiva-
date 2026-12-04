# Silt & Raíz — Motor de Colonia Autónoma en Rust WASM + Lua

**Silt & Raíz** es un juego web de colonias autónomas estilo RimWorld en formato horizontal (diseñado para PC y móvil) con estética pixel art en **Vista Centinela** (3/4 cenital). La generación procedural de mapas por semilla aleatoria, el renderizador RGBA pixel-perfect, la exportación nativa `.PNG` y la máquina virtual **Lua 5.5.1** en C corren directamente dentro de **Rust 1.100.1 (WebAssembly)**.

## Características principales

- **Generación Procedural Única, Mares, Lagos Interiores y Vista Previa en Vivo**:
  - Al pulsar **Iniciar Colonia**, el jugador elige el **nombre de la colonia**, el **tamaño del mapa** (`Pequeño 32×32`, `Mediano 44×44`, `Grande 64×64` o `Coloso 88×88`), y de forma opcional una **Guía del Terreno** (`Aleatorio`, `Llanuras`, `Cordillera`, `Archipiélago`, `Península`, `Humedal` o `Meseta Árida`).
  - Antes de iniciar la partida, `ColonySetupModal.tsx` renderiza en tiempo real una **vista previa `.PNG` exacta** de la isla desde Rust WASM (`export_preview_png`) con botón para rotar semillas hasta encontrar el mapa deseado.
  - Cada semilla genera un continente, archipiélago o península irrepetible combinando **ruido FBM contrastado**, **mar costero**, **1 a 5 lagos dulces interiores**, **arena costera** (`earth[4]`), **biomas espaciales** con *domain warping* (`Bosque de Roble`, `Taiga de Pinos`, `Pantano de Sauces`, `Costa de Palmas`, `Sierra Rocosa`) y **bosques densos** (`grove_mask`) alrededor del núcleo seguro `3×3`.
- **Renderizado WebGPU con Respaldo Automático Canvas 2D**:
  - `src/engine/webgpuRenderer.ts` negocia un adaptador y pipeline **WebGPU** (`WEBGPU_PRESENT_WGSL`, muestreo *nearest-neighbor* pixel-perfect) antes de solicitar contexto 2D; si el navegador o dispositivo no ofrece WebGPU, cae automáticamente a **Canvas 2D** (`{ alpha: false }`, `imageSmoothingEnabled = false`) reflejándolo en `canvas.dataset.renderer`.
- **Paredes 2.5D sobre Terreno, Suelos con Zócalo y Terreno Suavizado**:
  - Las **paredes de troncos** (`walls.rs`) incluyen zócalo, corona superior y sombra proyectada directamente sobre cualquier terreno firme sin necesitar suelo de tablones debajo; los suelos de tablones rematan sus bordes expuestos con zócalo de roble y `"Tierra con musgo"` suaviza sus bordes orgánicamente.
- **Interfaz Adaptable (Móvil Horizontal y PC) + Resumen de Recursos**:
  - **Barra de herramientas en 3 pestañas (`Construir`, `Zonas y Flora`, `Órdenes`)** con **1 sola fila horizontal** y botón explícito **`Inspeccionar`**.
  - **Barra superior clicable**: tocar los recursos abre el popover **Resumen de Recursos** con nombres completos y desglose; en móvil horizontal el menú **`Más`** agrupa Zoom, Atlas PNG y Lua 5.5, y la **cruceta táctil** se oculta automáticamente en pantallas táctiles (con interruptor en Pausa).
- **Arrastre Táctico estilo RimWorld**:
  - **`Pared`** y **`Puerta`** se trazan en línea ortogonal al arrastrar; **`Suelo`**, **`+ Almacén`**, **`Cultivo`**, **`Plantar`**, **`Talar`**, **`Minar`**, **`Cortar`** y **`- Zona`** forman rectángulos con previsualización e insignia de costo en vivo, cancelándose limpiamente ante pellizcos de dos dedos.
- **Carbón Mineral, Cantería (`Masón`), Cincel, Hornos sin Carbón y Objetos Fabricados**:
  - **Menas de Carbón y Roca (`OreVein`)**: al minar vetas oscuras se extrae **Carbón** (`Coal`).
  - **Herramienta `Cincel` y Profesión `Masón` (8 profesiones en total, máx. 5 por colono con XP)**.
  - **Mesa de Cantero (`Cantero (5P)`)**: fabricada con `5` de piedra para tallar **Ladrillos de piedra** (`2 Piedra -> 4 Ladrillos`), **Horno portátil** (`4 Ladrillos -> 1 Horno`, sin carbón) y **Estatua tallada** (`5 Ladrillos -> 1 Estatua`). Todas las mesas inician con fabricación automática **desactivada** (`Auto: No`).
  - **Estructuras construibles**: emplazar **Horno (`Horno (1 Obj)`)** o **Estatua (`Estatua (1 Obj)`)** exige el objeto portátil fabricado en la Mesa de Cantero (no acepta ladrillos sueltos).
- **Durabilidad de Objetos y Manual Interactivo (`ObjectManualInspector`)**:
  - Los objetos del piso, talleres, muros, puertas, suelos, hornos y estatuas registran **durabilidad actual y máxima** (`wear` por uso artesanal). Tocar cualquier elemento en modo **Inspeccionar** abre su **Manual** con nombre, categoría, barra de durabilidad, uso práctico y receta u origen.
- **Brotes de Árbol con Zona Persistente y Crecimiento en 3 Etapas (`Pequeño` → `Mediano` → `Grande`)**:
  - La colonia inicia con **4 brotes de árbol** (`TreeSapling`) y recolecta nuevos brotes al talar o cortar arbustos.
  - La zona pintada con **`Plantar`** permanece guardada de forma **persistente** incluso después de que el brote madure a árbol adulto, replantándose automáticamente tras talar la loseta.
- **Zoom por Pellizco Táctil en Móvil, Árbol de Enfoque, Líder y Lua 5.5.1**:
  - Pellizco multitáctil fluido en `<canvas touch-none>`, **Árbol de Enfoque (`FocusTreeModal.tsx`)**, **Líder** electo con entrega personal (`RelayOrder`) e IA autónoma multi-tarea en **Lua 5.5.1** (`default_colony.lua`).
  - Motor `world/` modularizado y Atlas `.PNG` (`592×848`).
- **Tala Realista, Ríos Dulces, Sed, Rotación, Cantidades, Logística Física y OPFS**:
  - **Tala realista**: los árboles (`PropKind::Tree`) solo entregan su madera (`5`, `6` con Hacha) y `1` brote (`TreeSapling`) al derribarse por completo en el golpe final; las vetas de piedra y carbón conservan extracción progresiva por golpe.
  - **Ríos de agua dulce e hidratación**: cauces `TileKind::River` navegables en orilla y barra de `hydration` en cada colono; al sentir sed (`< 36%`) buscan autónomamente el río más cercano (`DrinkWater`).
  - **Mesas rotables en 4 orientaciones (`Sur`, `Este`, `Norte`, `Oeste`)**: tanto la **Mesa del Carpintero** como la **Mesa de Cantero** se rotan antes de colocarse (`BrushToolbar` / `R`) o después (`CarpenterInspector` / `R`).
  - **Números en ítems y avance en obra**: glifos bitmap `3×5` directamente sobre objetos del suelo mostrando su cantidad y contadores visuales de materiales entregados.
  - **Acarreo físico obligatorio para obra y talleres**: los transportistas (`SupplyBuild` / `SupplyBench`) llevan físicamente madera, tablones, piedra, ladrillos o estructuras portátiles al pie de obra y los insumos a cada taller; cancelar o cambiar receta devuelve al suelo lo entregado.
  - **Guardado local OPFS**: exportación e importación de partidas completas (`SILT_RAIZ_SAVE_V1`) mediante Origin Private File System en `PauseModal.tsx` y `TitleScreen.tsx`.

## ¿Son necesarios los archivos `.h` de Lua?

**Sí, son indispensables para compilar el motor `.wasm`, aunque no se envían al navegador.**
- Los encabezados en `engine-wasm/vendor/lua-5.5.1/*.h` (`lua.h`, `luaconf.h`, `lualib.h`, `lstate.h`, etc.) definen las estructuras, macros y tipos que `clang` necesita en tiempo de compilación para traducir el código fuente C de Lua 5.5.1 a WebAssembly.
- Las cabeceras en `engine-wasm/wasm_libc/include/*.h` y `wasm_lua_cfg.h` sustituyen las librerías estándar de sistema operativo (inexistentes en `wasm32-unknown-unknown`) y conectan `LUAI_TRY`/`LUAI_THROW` al trampolín seguro de JavaScript.
- Una vez compilado, todo queda empaquetado dentro de un único binario `src/wasm-pkg/silt_raiz_engine_bg.wasm`.

## Requisitos previos

- **Node.js** 20+ y `npm`
- **Rust** `1.100.1` con target `wasm32-unknown-unknown`
- **wasm-pack** `0.13.1`
- **clang / lld** (LLVM) para compilar Lua 5.5.1 en `wasm32-unknown-unknown`

## Instalación y ejecución rápida

```bash
# 1. Instalar dependencias web
npm install

# 2. Compilar el motor Rust + Lua 5.5.1 a WebAssembly
. "$HOME/.cargo/env"
wasm-pack build engine-wasm --target web --out-dir ../src/wasm-pkg --release

# 3. Iniciar servidor de desarrollo (puerto 3000)
npm run dev
```

## Comandos de pruebas y compilación

```bash
# 38 tests unitarios en Rust (ruido, lagos/ríos, guía, tala realista, sed, rotación, logística física, OPFS y Lua)
. "$HOME/.cargo/env" && cargo test --manifest-path engine-wasm/Cargo.toml

# 19 tests unitarios de lógica TypeScript (WebGPU fallback, arrastre RimWorld, rotación 4 direcciones, OPFS y pellizco táctil)
npx --yes tsx --test src/engine/gameState.test.ts

# Verificación de tipos y build de producción
npm run lint
npm run build
```

## Controles

- **PC**: Arrastrar con ratón en **Inspeccionar** (o clic derecho / Shift+arrastre) y `WASD` / Flechas para mover cámara · `R` para rotar mesas antes o después de emplazar · Rueda para zoom · Clic en colono, taller, cultivo o cualquier objeto/muro/suelo para abrir su **Manual** o inspector (`X` o clic fuera para cerrar) · Clic en la barra superior de recursos para abrir el **Resumen de Recursos** · Pestañas `Construir` / `Zonas y Flora` / `Órdenes` con arrastre en línea o rectángulo estilo RimWorld · `P` / `Esc` para pausa y guardado OPFS · `M` para silenciar audio.
- **Móvil (horizontal)**: Pellizco con **dos dedos** sobre el mapa para acercar o alejar el zoom · Arrastrar con un dedo en **Inspeccionar** para mover cámara · Arrastrar con una herramienta activa para trazar líneas o recuadros · Menú **`Más`** en la esquina superior derecha para Zoom, Atlas y Lua; interruptor de cruceta opcional dentro de **Pausa**.

## Licencia

Apache-2.0 (el motor embebido Lua 5.5.1 y las dependencias Rust/JS utilizan licencias permisivas MIT / Apache-2.0).
