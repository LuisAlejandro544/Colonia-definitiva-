# Silt & Raíz — Motor de Colonia Autónoma en Rust WASM + Lua

**Silt & Raíz** es un juego web de colonias autónomas estilo RimWorld en formato horizontal (diseñado para PC y móvil) con estética pixel art en **Vista Centinela** (3/4 cenital). La generación procedural de mapas por semilla aleatoria, el renderizador RGBA pixel-perfect, la exportación nativa `.PNG` y la máquina virtual **Lua 5.5.1** en C corren directamente dentro de **Rust 1.100.1 (WebAssembly)**.

## Características principales

- **Generación Procedural Orgánica, Costas de Arena y Bosques Densos**:
  - Al pulsar **Iniciar Colonia**, el jugador elige el **nombre de la colonia** y el **tamaño del mapa**:
    - **Pequeño** (`32×32` losetas · 5 colonos)
    - **Mediano** (`44×44` losetas · 6 colonos)
    - **Grande** (`64×64` losetas · 8 colonos)
    - **Coloso** (`88×88` losetas · 10 colonos)
  - Cada semilla aleatoria (`crypto.getRandomValues` + reloj) genera un arquetipo de terreno único (**Continente Templado**, **Cordillera Mineral**, **Archipiélago Costero**, **Península Salvaje**, **Cuenca Húmeda** o **Meseta Árida**) y distribuye **biomas regionales espaciales** con *domain warping* (`Bosque de Roble`, `Taiga de Pinos`, `Pantano de Sauces`, `Costa de Palmas` y `Sierra Rocosa`), **arena costera** (`earth[4]`), transiciones difuminadas (*dithering*) entre terrenos y **bosques densos agrupados por ruido FBM** (`grove_mask`) con claros naturales y entorno orgánico alrededor del refugio (`3×3` central libre sin recorte cuadrado artificial).
- **Renderizado WebGPU con Respaldo Automático Canvas 2D**:
  - `src/engine/webgpuRenderer.ts` negocia un adaptador y pipeline **WebGPU** (`WEBGPU_PRESENT_WGSL`, muestreo *nearest-neighbor* pixel-perfect) antes de solicitar contexto 2D; si el navegador o dispositivo no ofrece WebGPU, cae automáticamente a **Canvas 2D** (`{ alpha: false }`, `imageSmoothingEnabled = false`) reflejándolo en `canvas.dataset.renderer`.
- **Árbol de Enfoque Automático, Elección de Líder y Entrega Personal de Órdenes**:
  - **Árbol de Enfoque (`FocusTreeModal.tsx` / `world/focus.rs`)**: 6 nodos progresivos (*Voto del Líder*, *Voz de Mando*, *Semillero Comunal*, *Marcha Coordinada*, *Ensamble Maestro* y *Cosecha Fértil*) que avanzan de forma automática mientras la colonia trabaja, o pueden priorizarse manualmente.
  - **Líder de Colonia**: la colonia elige automáticamente a su Líder (luce una corona dorada sobre la cabeza) según el criterio activo: **Más Fuerte**, **Más Carismático** o **Más Resistente**.
  - **Cadena de Mando Personal**: en lugar de obedecer órdenes instantáneas a distancia, el **Líder camina personalmente** (`RelayOrder`) hasta cada colono para transmitirle las nuevas designaciones, órdenes de obra, cultivo o recolección antes de que éste salga a ejecutarlas (con respaldo de seguridad a los `6.5 s` si el camino queda bloqueado).
- **IA Dinámica Multi-Tarea en Lua 5.5.1, Cercanía al Spawn, Sueño y Herramientas**:
  - Los colonos no reciben clics manuales de desplazamiento: **Lua 5.5.1** y el pathfinding terrestre en Rust (`engine-wasm/src/world/pathfinding.rs`, BFS con caché de waypoints y deslizamiento en esquinas) gobiernan sus acciones.
  - **Reparto dinámico inteligente**: `default_colony.lua` evalúa la demanda viva de todas las tareas activas (`talar`, `minar`, `cortar arbustos`, `mesa del carpintero`, `artesanía`, `puertas`, `suelos`, `paredes`, `cultivo`, `acarreo`, `entregar órdenes`) junto con contadores `workers_*`, afinidad de profesión, estadísticas y penalización anti-aglomeración en `colony.find_nearest`.
  - Por defecto, los colonos **deambulan tranquilos cerca de su punto inicial de aparición** (`home_x/home_y`) y no talan ni minan ni cortan arbustos hasta que el jugador los designa y el líder entrega la orden.
  - **Regla estricta de herramientas**: ningún colono puede **picar piedra/mena con un Hacha** ni **talar un árbol con un Pico** (validado en Lua 5.5.1 y `world/sim.rs`).
  - **Sueño y recuperación de energías**: si un colono agota su energía (`<= 1%`), interrumpe su labor actual de forma segura, duerme (`ColonistAnim::Sleep`) y recupera su energía hasta el `100%`.
- **Semillas Físicas (`48×48`), Objetos en Piso/Mano y Ciclo Agrícola Realista**:
  - Para sembrar **Papas** o **Zanahorias** en una zona de cultivo (`Cultivo`), la colonia debe poseer **Semillas de Papa** o **Semillas de Zanahoria** reales (`PotatoSeed` / `CarrotSeed`, sprites `48×48` visibles tanto en el piso como en las manos del colono).
  - La colonia inicia con **`6` semillas de papa y `6` de zanahoria** cerca del refugio; cada siembra consume `1` semilla, cada cosecha devuelve **`2` semillas** (`+1` con *Semillero Comunal*), y cortar arbustos tiene `~50%` de probabilidad de soltar semillas silvestres.
  - Sprites dedicados `48×48` para **Papas** y **Zanahorias** también visibles en la mano del colono al transportarlas.
- **Estadísticas Reales por Colono (`3..=10`)**:
  - Cada colono posee 5 atributos visibles en su inspector cerrable y activos dentro de la simulación (`world/types.rs` y `world/sim.rs`):
    - **Fuerza**: acelera trabajo físico (tala, minado, construcción) y eleva la capacidad de carga (`3`, `4` o `5` unidades por viaje).
    - **Velocidad**: aumenta la rapidez de desplazamiento y acarreo y la cadencia de animación.
    - **Destreza**: acelera la carpintería, siembra y cosecha agrícola.
    - **Resistencia**: reduce el desgaste energético y acelera la recuperación al dormir.
    - **Carisma**: emite un aura de moral positiva dentro de `140 px` (anillo dorado y chispas) que acelera el trabajo de los compañeros cercanos.
- **Mesa del Carpintero (`Mesa (6M)`), Suelos de Tablones y Puertas Transitables**:
  - **Mesa del Carpintero (`6` de madera)**: abre el **Inspector de Carpintería** para fabricar **Tablones de madera** (`2 Madera -> 4 Tablones`), **Vasos** (`1 Tablón -> 2 Vasos`), **Cubos de riego** (`2 Tablones -> 1 Cubo`, acelera cultivos hasta `+40%`), **Puertas** (`3 Tablones -> 1 Puerta`) y **Barriles** (`3 Tablones -> 1 Barril`, refuerza descanso junto a vasos hasta `+30%`).
  - **Suelo de tablones de madera (`Suelo (2T)`)**: consume `2 Tablones` por loseta, brinda **`+25%` de velocidad de paso** y anula el frenado del lodo húmedo.
  - **Puerta de madera (`Puerta (3T)`)**: consume `1 Puerta` fabricada o `3 Tablones`, se une visualmente a paredes adyacentes, es **transitable** en BFS y se **abre visualmente** cuando un colono se acerca (`<= 44 px`).
- **Almacenamiento, Paredes Conectadas, Corte de Arbustos (`Palos`) y Profesiones (Máx. 5 / XP)**:
  - **Zonas de Almacenamiento** (`+ Almacén` / `- Zona` / `Zona aleatoria`), **Paredes Conectadas** (`Pared (3M)`), **Corte de Arbustos** (`Cortar` -> `Palos` y semillas silvestres) y **7 Profesiones** (*Leñador*, *Minero*, *Granjero*, *Médico*, *Transportador*, *Constructor*, *Cocinero*) con niveles por XP.
- **Modo Horizontal Automático en Móvil y Arquitectura Modular**:
  - Motor `world/` dividido en módulos (`mod.rs`, `types.rs`, `worldgen.rs`, `zones.rs`, `pathfinding.rs`, `sim.rs`, `focus.rs`, `render.rs`), caché perezosa de sprites por colono, punto fijo `16.16` y pausa sin gasto de CPU.
  - Exportador nativo `.PNG` para el Atlas (`592×704` con Fila 8 de carpintería y Fila 9 de arena costera, cultivos y semillas) y el mapa cenital.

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
# 28 tests unitarios en Rust (ruido toroidal, generación natural, semillas, líder, enfoque, carpintería, PNG y Lua)
. "$HOME/.cargo/env" && cargo test --manifest-path engine-wasm/Cargo.toml

# 15 tests unitarios de lógica TypeScript (WebGPU fallback, semillas, carpintería, stats, cultivos, pantalla completa)
npx --yes tsx --test src/engine/gameState.test.ts

# Verificación de tipos y build de producción
npm run lint
npm run build
```

## Controles

- **PC**: Arrastrar con ratón (en modo *Inspección*) o `WASD` / Flechas para mover cámara · Rueda para zoom · Clic en colono, Mesa del Carpintero o parcela de cultivo para abrir su inspector (`X` o clic fuera para cerrar) · Pinceles `+ Almacén`, `Pared (3M)`, `Puerta (3T)`, `Suelo (2T)`, `Mesa (6M)`, `Cultivo`, `Talar`, `Minar`, `Cortar`, `- Zona` y `Zona aleatoria` · `P` / `Esc` para pausa · `M` para silenciar audio.
- **Móvil (horizontal)**: Si estás en vertical, toca el aviso superior para pasar automáticamente a **pantalla completa y formato horizontal**.

## Licencia

Apache-2.0 (el motor embebido Lua 5.5.1 y las dependencias Rust/JS utilizan licencias permisivas MIT / Apache-2.0).
