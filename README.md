# Silt & Raíz — Motor de Colonia Autónoma en Rust WASM + Lua

**Silt & Raíz** es un juego web de colonias autónomas estilo RimWorld en formato horizontal (diseñado para PC y móvil) con estética pixel art en **Vista Centinela** (3/4 cenital). La generación procedural de mapas por semilla aleatoria, el renderizador RGBA pixel-perfect, la exportación nativa `.PNG` y la máquina virtual **Lua 5.5.1** en C corren directamente dentro de **Rust 1.100.1 (WebAssembly)**.

## Características principales

- **Fundación de Colonia con Biomas Variados estilo RimWorld**:
  - Al pulsar **Iniciar Colonia**, el jugador elige el **nombre de la colonia** y el **tamaño del mapa**:
    - **Pequeño** (`32×32` losetas · 5 colonos)
    - **Mediano** (`44×44` losetas · 6 colonos)
    - **Grande** (`64×64` losetas · 8 colonos)
    - **Coloso** (`88×88` losetas · 10 colonos)
  - Cada semilla aleatoria (`crypto.getRandomValues` + reloj) genera un arquetipo de terreno único (**Continente Templado**, **Cordillera Rocosa**, **Archipiélago**, **Península Costera**, **Humedal Fértil** o **Meseta Árida**) con deformación de dominio (*domain warping*) y refugio situado en terreno firme orgánico.
- **Autonomía Total de Colonos y Comportamiento Tranquilo Inicial**:
  - Los colonos no se mueven ni reciben órdenes directas de desplazamiento con el ratón: la IA en **Lua 5.5.1** y el pathfinding terrestre en Rust (BFS costero que evita el agua) gobiernan sus acciones.
  - Por defecto, los colonos **deambulan tranquilos** cerca del refugio y **no talan ni minan automáticamente** hasta que el jugador designe objetivos o pinte un almacén.
  - El menú del colono no permanece abierto al iniciar la colonia: se abre al hacer clic sobre un colono o usar el botón de inspección y se cierra haciendo clic en la **`X`** o en cualquier zona externa del lienzo.
- **Órdenes de Tala, Minería (Menas de Roca) y Zonas de Almacén**:
  - No existe una zona de almacenamiento precreada al iniciar (`0` celdas): el jugador pinta o borra **Zonas de Almacenamiento** (`+ Almacén` / `- Zona`) o coloca una **Zona aleatoria**.
  - Las herramientas de designación **Talar** (árboles) y **Minar** (menas de roca y afloramientos) permiten marcar objetivos con esquinas visibles estilo RimWorld para que los colonos vayan a trabajar de forma autónoma.
  - Los colonos recogen objetos sueltos del piso (*Madera*, *Piedra*, *Bayas* o herramientas sobrantes), los cargan visiblemente en sus manos y los depositan en las celdas de almacenamiento cuando exista un almacén.
- **Sistema de 7 Profesiones (Máximo 5 por Colono) y Niveles por XP**:
  - Cada colono puede tener asignadas hasta **5 profesiones** de un total de 7: **Leñador**, **Minero**, **Granjero**, **Médico**, **Transportador**, **Constructor** y **Cocinero**.
  - Desde el panel del colono se pueden activar o desactivar profesiones; realizar bien cada labor otorga **puntos de experiencia (XP)** que incrementan gradualmente su nivel y velocidad de trabajo.
- **Gráficos Pixel Art generados en Rust WASM**:
  - **64×64 px**: Tierra en 4 biomas sin costuras (*Césped completo*, *Tierra con musgo*, *Lodo húmedo* y *Tierra seca/arcilla*), piedra estratificada, mar sereno (profundo y bajío costero estáticos), 4 especies de árboles y Refugio central animado.
  - **48×48 px**: Colonos humanos procedurales con manos articuladas y 5 animaciones (`Idle`, `Walk`, `Work`, `Carry`, `Swim`), 3 arbustos, **3 variantes de menas de roca** (`OreVein`), recursos del piso y **5 herramientas equipables visibles en mano**: **Pala**, **Pico**, **Espada**, **Hacha** y **Azada**.
- **Exportador nativo `.PNG` en Rust**:
  - Genera y descarga la hoja completa del Atlas (`592×474` con biomas, árboles, arbustos, 5 herramientas `48×48` y colonos humanos) y el mapa cenital completo de la colonia actual.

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
# Tests unitarios en Rust (ruido toroidal, 64x64/48x48, menas, profesiones, zonas, PNG y Lua)
. "$HOME/.cargo/env" && cargo test --manifest-path engine-wasm/Cargo.toml

# Tests unitarios de lógica TypeScript (semillas aleatorias, tamaños, profesiones, pinceles)
npx --yes tsx --test src/engine/gameState.test.ts

# Verificación de tipos y build de producción
npm run lint
npm run build
```

## Controles

- **PC**: Arrastrar con ratón (en modo *Inspección*) o `WASD` / Flechas para mover cámara · Rueda para zoom · Clic en colono para abrir su inspector (clic fuera o en `X` para cerrarlo) · Botones `+ Almacén`, `- Zona`, `Zona aleatoria`, `Talar` y `Minar` · `P` / `Esc` para pausa · `M` para silenciar audio.
- **Móvil (horizontal)**: Arrastrar mapa, cruceta táctil inferior derecha, inspector desplegable de colono (profesiones `máx. 5` con nivel/XP, herramienta equipada y carga en mano) y barra superior de herramientas de zona/designación.

## Licencia

Apache-2.0 (el motor embebido Lua 5.5.1 y las dependencias Rust/JS utilizan licencias permisivas MIT / Apache-2.0).
