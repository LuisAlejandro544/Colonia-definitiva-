# Silt & Raíz — Motor de Colonia Autónoma en Rust WASM + Lua

**Silt & Raíz** es un juego web de colonias autónomas estilo RimWorld en formato horizontal (diseñado para PC y móvil) con estética pixel art en **Vista Centinela** (3/4 cenital). La generación procedural de mapas por semilla aleatoria, el renderizador RGBA pixel-perfect, la exportación nativa `.PNG` y la máquina virtual **Lua 5.5.1** en C corren directamente dentro de **Rust 1.100.1 (WebAssembly)**.

## Características principales

- **Fundación de Colonia con Biomas Variados estilo RimWorld**:
  - Al pulsar **Iniciar Colonia**, el jugador elige el **nombre de la colonia** y el **tamaño del mapa**:
    - **Pequeño** (`32×32` losetas · 5 colonos)
    - **Mediano** (`44×44` losetas · 6 colonos)
    - **Grande** (`64×64` losetas · 8 colonos)
    - **Coloso** (`88×88` losetas · 10 colonos)
  - Cada semilla aleatoria (`crypto.getRandomValues` + reloj) genera un arquetipo de terreno único (**Continente Templado**, **Cordillera Mineral**, **Archipiélago Costero**, **Península Salvaje**, **Cuenca Húmeda** o **Meseta Árida**) y distribuye **biomas regionales espaciales** dentro del mismo mapa (**Bosque de Roble**, **Taiga de Pinos**, **Pantano de Sauces**, **Costa de Palmas** y **Sierra Rocosa**), cada uno con su terreno, árboles y tipo de madera propio (**Madera de Roble**, **Madera de Pino**, **Madera de Sauce**, **Madera de Palma**).
- **Autonomía Total, Cercanía al Spawn, Sueño y Compatibilidad de Herramientas**:
  - Los colonos no reciben clics manuales de desplazamiento: **Lua 5.5.1** y el pathfinding terrestre en Rust (BFS costero con caché de waypoints y deslizamiento en esquinas) gobiernan sus acciones.
  - Por defecto, los colonos **deambulan tranquilos cerca de su punto inicial de aparición** (`home_x/home_y`, con correa al hogar y sin alejarse innecesariamente del refugio) y **no talan ni minan ni cortan arbustos automáticamente** hasta que el jugador los designa.
  - **IA Lua anti-bloqueo**: la asignación secuencial (`assigned`) y los contadores de tareas libres (`free_wall_blueprints`, `free_farm_tasks`, `free_loose_items`) más la detección de atascos (`stuck_timer`) evitan que los colonos se queden quietos sin motivo.
  - **Regla estricta de herramientas**: ningún colono puede **picar piedra/mena con un Hacha** ni **talar un árbol con un Pico** (validado tanto en Lua 5.5.1 como en `world.rs`). Los colonos buscan la herramienta adecuada (`axe`, `pickaxe`, `hoe`) antes de trabajar.
  - **Sueño y recuperación de energías**: si un colono agota su energía (`<= 1%`), interrumpe su labor actual de forma segura (suelta su carga y libera reservas), se acuesta a **dormir** (`ColonistIntent::Sleep` / `ColonistAnim::Sleep` con partículas `Zzz`) y recupera su energía hasta el `100%`.
  - El menú del colono se abre al hacer clic sobre un colono y se cierra con **`X`** o haciendo clic en otra área del lienzo.
- **Almacenamiento, Paredes Conectadas de Troncos, Cultivos y Corte de Arbustos (`Palos`)**:
  - **Zonas de Almacenamiento** (`+ Almacén` / `- Zona` / `Zona aleatoria`): sin almacén precreado al inicio (`0` celdas).
  - **Paredes Conectadas de Troncos Sin Procesar** (`Pared (3M)`): colocan planos de empalizada que consumen `3` unidades de cualquier especie de madera (`Roble`, `Pino`, `Sauce` o `Palma`). Las paredes construidas (`WallState::WoodWall`) usan auto-tiling de 4 vecinos (`16` máscaras NESW) para unirse sin costuras en horizontal, vertical, esquinas, cruces y uniones en T con aspecto de troncos cilíndricos con corteza, nudos y anillos de corte.
  - **Zonas de Cultivo** (`Cultivo`): permiten pintar parcelas de **Papas** o **Zanahorias**, elegir la semilla antes de pintar o tocar una parcela existente para abrir su inspector (`Zona de Cultivo`) y cambiar toda la zona conectada entre **Papas** y **Zanahorias**.
  - **Designaciones (`Talar` / `Minar` / `Cortar`)**: `Talar` marca árboles (que sueltan la madera correspondiente al bioma), `Minar` marca menas de roca (`OreVein`) y **`Cortar`** marca arbustos para talarlos y obtener **Palos** (`FloorItemKind::Sticks`), acarreables al almacén y visibles en el HUD.
- **Sistema de 7 Profesiones (Máximo 5 por Colono) y Niveles por XP**:
  - Cada colono puede tener asignadas hasta **5 profesiones** de un total de 7: **Leñador**, **Minero**, **Granjero**, **Médico**, **Transportador**, **Constructor** y **Cocinero**, ganando **XP** al talar, minar, cortar arbustos, construir paredes, cultivar o acarrear objetos.
- **Modo Horizontal Automático en Móvil y Rendimiento Optimizado**:
  - Si se abre en teléfono vertical (`portrait`), aparece un aviso clicable en la parte superior que activa automáticamente **pantalla completa** (ocultando la barra del navegador) y solicita el **bloqueo de orientación horizontal** (`landscape`).
  - **Optimizaciones para PC y móvil**: caché perezosa de sprites por colono (96 ranuras bajo demanda), BFS con búferes reutilizables y refresco cacheado de waypoints, búsqueda de almacén en `O(N)`, `blit_sprite` en punto fijo `16.16` entero y contexto Canvas2D `{ alpha: false }` que detiene el render cuando el juego está en pausa.
- **Gráficos Pixel Art y Exportador `.PNG` en Rust WASM**:
  - **64×64 px**: Tierra en 4 biomas sin costuras, piedra, mar sereno, 4 árboles de bioma, refugio, tierra labrada, etapas de **Papas** y **Zanahorias**, y **16 variantes conectadas de paredes/planos de troncos**.
  - **48×48 px**: Colonos humanos (incluyendo sprite acostado durmiendo), arbustos, 3 menas de roca, ítems del piso (**4 maderas de bioma**, **Palos**, piedra, bayas, Papas, Zanahorias) y **5 herramientas** con diseño mejorado (**Pala de punta biselada con empuñadura D**, **Pico**, **Espada**, **Hacha barbada curva** y **Azada**).
  - Exportador nativo `.PNG` para el Atlas (`592×548`) y el mapa cenital con biomas regionales, almacenamiento, cultivos y paredes.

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
# Tests unitarios en Rust (ruido toroidal, 64x64/48x48, herramientas, sueño, paredes, cultivos, PNG y Lua)
. "$HOME/.cargo/env" && cargo test --manifest-path engine-wasm/Cargo.toml

# Tests unitarios de lógica TypeScript (semillas aleatorias, cultivos, pantalla completa, profesiones)
npx --yes tsx --test src/engine/gameState.test.ts

# Verificación de tipos y build de producción
npm run lint
npm run build
```

## Controles

- **PC**: Arrastrar con ratón (en modo *Inspección*) o `WASD` / Flechas para mover cámara · Rueda para zoom · Clic en colono o parcela de cultivo para abrir su inspector (clic fuera o en `X` para cerrarlo) · Botones `+ Almacén`, `Pared (3M)`, `Cultivo` (*Papas* / *Zanahorias*), `Talar`, `Minar`, `Cortar` (arbustos -> *Palos*), `- Zona` y `Zona aleatoria` · `P` / `Esc` para pausa · `M` para silenciar audio.
- **Móvil (horizontal)**: Si estás en vertical, toca el aviso superior para pasar automáticamente a **pantalla completa y formato horizontal**. Arrastra el mapa, usa la cruceta táctil inferior derecha, los inspectores de colono/cultivo y los pinceles inferiores.

## Licencia

Apache-2.0 (el motor embebido Lua 5.5.1 y las dependencias Rust/JS utilizan licencias permisivas MIT / Apache-2.0).
