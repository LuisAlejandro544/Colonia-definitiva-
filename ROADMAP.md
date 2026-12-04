# ROADMAP — Silt & Raíz

Plan de evolución por hitos del motor de colonia autónoma en **Rust WASM + Lua 5.5.1 + React**.

---

## Fase 1 — Núcleo Gráfico Procedural y Simulación Base (Completada)

- [x] **Pipeline Rust 1.100.1 + Lua 5.5.1 en WebAssembly** sin dependencias externas de sistema (`wasm_libc` aislado).
- [x] **Motor Pixel Art 64×64 y 48×48**:
  - [x] 4 variantes de tierra sin costuras (`Césped completo`, `Tierra con musgo`, `Lodo húmedo`, `Tierra seca/arcilla`) mediante ruido toroidal (`tiled_fbm_2d`).
  - [x] Piedra estratificada (`64×64`) y mar sereno sin desplazamiento brusco de cuadros (`64×64` profundo y costero).
  - [x] 4 especies de árboles (`64×64`), refugio con hoguera (`64×64`), 3 arbustos (`48×48`) y recursos del piso (`48×48`).
  - [x] Colonos humanos procedurales (`48×48`) con rostros, estilos de cabello, túnicas, botas y manos articuladas en 5 animaciones y 4 direcciones.
- [x] **Vista Centinela 2.5D** con ordenación por profundidad (`Y-sort`), biseles de acantilado costero, ciclo día/atardecer y partículas.
- [x] **Exportador nativo `.PNG`** de Atlas y mapa de semilla en Rust (`png` crate).
- [x] **Interfaz horizontal PC/Móvil** con pantalla de carga, título, HUD adaptable, editor Lua en vivo y pausa.

---

## Fase 2 — Logística Autónoma, Zonas de Almacén y Herramientas 48×48 (Completada)

- [x] **Fundación de colonia configurable**: Modal inicial que solicita nombre de colonia y tamaño de mapa (**Pequeño `32×32`**, **Mediano `44×44`**, **Grande `64×64`**, **Coloso `88×88`**) generando una semilla criptográfica aleatoria no fija.
- [x] **Autonomía total sin control manual de movimiento**: Eliminación de órdenes directas de desplazamiento; pathfinding terrestre BFS para evitar el agua y prioridades ejecutadas íntegramente por **Lua 5.5.1**.
- [x] **Zonas de almacenamiento estilo RimWorld**: Pintado interactivo (`+ Almacén` / `- Zona`), botón de colocación aleatoria (`Zona aleatoria`) y borde ámbar discontinuo sin zona precreada al inicio.
- [x] **Acarreo de objetos del piso**: Los colonos recogen madera, piedra, bayas y herramientas sueltas del piso, las llevan visiblemente en las manos y las depositan en zonas de almacenamiento.
- [x] **5 Herramientas en Pixel Art `48×48` equipables en mano**: **Pala**, **Pico**, **Espada**, **Hacha** y **Azada**, con bonificación de cosecha según herramienta.

---

## Fase 3 — Designaciones, Menas de Roca, Profesiones (XP) y Biomas Variados (Completada)

- [x] **Generación procedural variada estilo RimWorld**: 6 arquetipos de mapa (*Continente Templado*, *Cordillera Rocosa*, *Archipiélago*, *Península Costera*, *Humedal Fértil*, *Meseta Árida*) con *domain warping* y ubicación orgánica del refugio.
- [x] **Colonos pacíficos por defecto y menú cerrable**: Los colonos pasean tranquilos al fundar la colonia sin talar ni minar por cuenta propia; el panel del colono inicia cerrado y se cierra con **`X`** o haciendo clic fuera.
- [x] **Pinceles de Designación (`Talar` / `Minar`) y Menas de Roca (`48×48`)**: Generación de **menas de roca** (`OreVein`) y marcas visuales sobre árboles y vetas minerales para que los colonos ejecuten las órdenes en Lua.
- [x] **Sistema de 7 Profesiones (Máx. 5 por Colono) con Niveles y XP**: **Leñador**, **Minero**, **Granjero**, **Médico**, **Transportador**, **Constructor** y **Cocinero** con barra de progreso, subida de nivel y mejora de eficiencia.

---

## Fase 4 — Construcción Conectada, Biomas Espaciales, Arbustos y Cultivos (Completada)

- [x] **Regla estricta de herramientas y rediseño de Hacha/Pala**: Bloqueo en Lua 5.5.1 y Rust para impedir picar piedra/mena con hacha o talar árboles con pico.
- [x] **Paredes conectadas de troncos sin procesar (`16` máscaras NESW)**: Pincel `Pared (3M)` consumiendo `3` unidades de cualquier madera de bioma.
- [x] **Biomas regionales espaciales y especies de madera**: Zonas de **Bosque de Roble**, **Taiga de Pinos**, **Pantano de Sauces**, **Costa de Palmas** y **Sierra Rocosa**.
- [x] **Corte de arbustos (`Cortar` -> `Palos`)** y **Zonas de Cultivo** (*Papas* / *Zanahorias*) con inspector de parcela contigua.
- [x] **Sueño autónomo al agotar energía** y **Modo Horizontal + Pantalla Completa Automática en Móvil**.

---

## Fase 5 — Modularización, IA Dinámica, Carpintería, Suelos, Puertas y Estadísticas (Completada)

- [x] **Refactorización modular y eliminación de código duplicado**:
  - `engine-wasm/src/world.rs` (~3.900 líneas) dividido en submódulos cohesivos bajo `engine-wasm/src/world/` (`mod.rs`, `types.rs`, `worldgen.rs`, `zones.rs`, `pathfinding.rs`, `sim.rs`, `render.rs`), unificando limpieza de reservas, BFS agrícola, consumo en almacén, eyección de muros y bordes de zona.
  - `src/engine/luaPresets.ts` reutiliza `default_colony.lua` sin duplicar código Lua.
- [x] **IA dinámica multi-tarea en Lua 5.5.1**:
  - Planificador por puntuación en tiempo real que cruza demanda activa, trabajadores asignados (`workers_*`), profesiones, herramientas, atributos del colono y penalización anti-aglomeración (`find_nearest`), repartiendo colonos entre varias tareas simultáneas en lugar de concentrarlos todos en una sola.
- [x] **Mesa del Carpintero (`Mesa (6M)`), 5 recetas, Puertas y Suelos de Tablones**:
  - Fabricación de **Tablones** (`2 Madera -> 4 Tablones`), **Vasos** (`1 Tablón -> 2 Vasos`), **Cubos** (`2 Tablones -> 1 Cubo`, acelera crecimiento de cultivos hasta `+40%`), **Puertas** (`3 Tablones -> 1 Puerta`) y **Barriles** (`3 Tablones -> 1 Barril`, refuerza descanso junto a los vasos hasta `+30%`).
  - **Suelo de tablones (`Suelo (2T)`)**: `+25%` velocidad de movimiento e inmunidad al lodo húmedo.
  - **Puerta de madera (`Puerta (3T)`)**: transitable en BFS, se conecta visualmente a las paredes y se abre al acercarse colonos.
  - Fila 8 añadida al Atlas `.PNG` (`592×624`).
- [x] **Estadísticas de colonos con impacto real (`ColonistStats` `3..=10`)**:
  - **Fuerza** (velocidad física + carga `3..5`), **Velocidad** (velocidad de paso/acarreo), **Destreza** (carpintería y cultivo), **Resistencia** (menor gasto energético y mejor sueño) y **Carisma** (aura de moral a `<= 140 px` que acelera el trabajo de compañeros cercanos).

---

## Fase 6 — WebGPU, Bosques Densos, Semillas, Líder y Árbol de Enfoque (Completada)

- [x] **Generación procedural orgánica y bosques realistas**:
  - Eliminación del recorte cuadrado artificial (`9×9`) alrededor del refugio, sustituyéndolo por un núcleo seguro mínimo (`3×3`) con transición orgánica.
  - Biomas espaciales con *domain warping* suave (`0.036`), franja de **arena costera** (`earth[4]`), *dithering* entre terrenos adyacentes y **bosques densos agrupados por ruido FBM** (`grove_mask`) con claros naturales.
- [x] **Presentación por GPU con WebGPU y respaldo Canvas 2D**:
  - `src/engine/webgpuRenderer.ts` renderiza el framebuffer RGBA de WASM mediante **WebGPU** (`WEBGPU_PRESENT_WGSL`, muestreo *nearest-neighbor*) y selecciona automáticamente Canvas 2D si el navegador no soporta WebGPU (`canvas.dataset.renderer`).
- [x] **Semillas físicas (`48×48`), objetos en piso/mano y cultivos**:
  - Nuevos sprites `48×48` de **Semilla de Papa** (`carry_kind 19`) y **Semilla de Zanahoria** (`20`) en piso y mano, junto con **Papas** (`8`) y **Zanahorias** (`9`) nítidas en mano.
  - La colonia inicia con `6 + 6` semillas cerca del refugio; plantar consume `1` semilla, cosechar otorga `2` (`+1` con *Semillero Comunal*), y cortar arbustos tiene `~50%` de probabilidad de soltar semillas silvestres.
- [x] **Árbol de Enfoque (`6` nodos), Líder de Colonia y Entrega Personal de Órdenes**:
  - **Árbol de Enfoque** (`world/focus.rs` + `FocusTreeModal.tsx`): 6 nodos (*Voto del Líder*, *Voz de Mando*, *Semillero Comunal*, *Marcha Coordinada*, *Ensamble Maestro*, *Cosecha Fértil*) con avance automático o selección manual.
  - **Líder electo** por criterio (**Más Fuerte**, **Más Carismático** o **Más Resistente**) distinguido con corona dorada y encargado de caminar personalmente hasta cada colono (`RelayOrder`) para entregarle sus nuevas órdenes de trabajo.
  - Fila 9 añadida al Atlas `.PNG` (`592×704`).

---

## Fase 7 — Mundos Únicos con Lagos, Carbón, Cantería (`Masón`), Pellizco Táctil y Brotes (Completada)

- [x] **Generación procedural diferenciada, lagos interiores, mares y guía opcional**:
  - Nueva curva `contrast_fbm_2d` que evita la homogeneidad entre semillas, generando continentes, cordilleras, penínsulas y archipiélagos distintos entre sí.
  - Mares costeros garantizados y `1..=5` lagos de agua dulce interiores navegables por rodeo en pathfinding.
  - Selector opcional **Guía del Terreno** (`Aleatorio`, `Llanuras`, `Cordillera`, `Archipiélago`, `Península`, `Humedal`, `Meseta Árida`) y **vista previa `.PNG` en vivo** (`preview_world_png` / `export_preview_png`) en `ColonySetupModal.tsx` antes de fundar la colonia.
- [x] **Carbón mineral y menas diferenciadas**:
  - Nueva variedad de mena mineral de **Carbón** (`Coal`) en el mapa, minable con pico y visible en piso, manos y HUD.
- [x] **Cantería, profesión `Masón`, herramienta `Cincel`, Hornos y Estatuas**:
  - Octava profesión **Masón** (`ProfessionKind::Mason`) y sexta herramienta **`Cincel`** (`ToolKind::Chisel`, `48×48`).
  - **Mesa de Cantero (`Cantero (5P)`)** con 3 recetas en el inspector adaptable: **Ladrillos de piedra** (`2 Piedra -> 4 Ladrillos`), **Horno de piedra** (`4 Ladrillos + 2 Carbón -> 1 Horno`) y **Estatua tallada** (`5 Ladrillos -> 1 Estatua`).
  - **Horno** (`+18%` recuperación al dormir) y **Estatua** (`+12%` aura de moral/velocidad cercana) colocables sobre el terreno.
- [x] **Zoom táctil por pellizco en móvil (`useCanvasControls.ts`)**:
  - Seguimiento multipuntero + `computePinchZoom` con `<canvas touch-none>` para acercar o alejar la cámara con dos dedos.
- [x] **Brotes de árbol y crecimiento en 3 etapas (`Pequeño` → `Mediano` → `Grande`)**:
  - Recurso `TreeSapling` (4 iniciales, caen al talar árboles o cortar arbustos), pincel `Plantar` (`plant_tree`) y sprites `64×64` dedicados para árboles pequeños, medianos y adultos por especie.
  - Filas `10` y `11` añadidas al Atlas `.PNG` (`592×848`).

---

## Fase 8 — Paredes 2.5D, UI Móvil/PC por Categorías, Manual con Durabilidad y Arrastre RimWorld (Completada)

- [x] **Paredes 2.5D sobre terreno, zócalos de suelo y terreno suavizado**:
  - Renovación de `walls.rs` y `render.rs` para que las paredes de troncos luzcan zócalo inferior, corona superior y sombra propia directamente sobre la tierra sin exigir suelo debajo; transición suavizada para `"Tierra con musgo"` y zócalo oscuro en bordes expuestos de `WoodPlank`.
- [x] **Interfaz horizontal Android y escritorio por categorías (`BrushToolbar`, `HudTopBar`, `PauseModal`)**:
  - Barra inferior agrupada en 3 pestañas (`Construir`, `Zonas y Flora`, `Órdenes`) en **1 sola fila horizontal** + botón **`Inspeccionar`**.
  - Barra de recursos superior clicable con popover **Resumen de Recursos**, menú compacto **`Más`** en pantallas apaisadas estrechas y cruceta táctil auto-ocultable con control manual en Pausa.
- [x] **Siembra persistente de brotes, fabricación bajo pedido y requisito de objeto fabricado**:
  - La zona de `Plantar` permanece activa tras madurar los árboles y vuelve a replantarse automáticamente después de talarlos.
  - Talleres con `auto_craft: false` al construirse; **Horno** cuesta `4 Ladrillos` (`0 Carbón`); emplazar **Horno (`Horno (1 Obj)`)** o **Estatua (`Estatua (1 Obj)`)** exige el objeto fabricado correspondiente.
- [x] **Durabilidad y Manual Interactivo (`ObjectManualInspector.tsx`)**:
  - Seguimiento de durabilidad en objetos, talleres, muros, puertas, suelos, hornos y estatuas con ficha desplegable de nombre, categoría, durabilidad, uso y receta/origen.
- [x] **Arrastre Táctico estilo RimWorld**:
  - Previsualización en vivo y confirmación al soltar para líneas ortogonales (`Pared`, `Puerta`) y cajas rectangulares (`Suelo`, zonas, cultivos, brotes y órdenes), cancelada al detectar pellizco de dos dedos.

---

## Fase 9 — Ríos, Sed, Tala Realista, Mesas Orientables, Logística Física y OPFS (Completada)

- [x] **Tala realista de árboles (`tasks_gather.rs`)**: Los árboles maduros solo sueltan la madera (`5` / `6` con Hacha) y `1` brote replantable al caer en el golpe final, manteniendo la extracción progresiva por golpe únicamente en vetas de roca y carbón.
- [x] **Ríos de agua dulce (`TileKind::River`) e hidratación de colonos**: Generación de cauces de río sobre tierra firme, atributo `hydration` con desgaste continuo y búsqueda autónoma del río más cercano (`ColonistIntent::DrinkWater`) en Lua 5.5.1 + HUD e inspector.
- [x] **Mesas de Carpintero y Cantero orientables en 4 direcciones (`Sur`, `Este`, `Norte`, `Oeste`)**: Rotación previa al emplazar (`BrushToolbar` / `R`) y sobre mesas ya colocadas (`CarpenterInspector` / `rotate_bench` / `R`) con sprites direccionales.
- [x] **Contadores numéricos sobre ítems y avance en obra**: Renderizado de dígitos bitmap `3×5` en `FloorItem` y barras/contadores de material entregado sobre planos y talleres.
- [x] **Acarreo físico obligatorio en construcción y talleres**: Los transportistas (`SupplyBuild` / `SupplyBench`) llevan físicamente madera, tablones, piedra, ladrillos, estructuras portátiles e insumos a pie de obra/mesa antes del trabajo; cancelar obra o cambiar receta reembolsa lo entregado al suelo.
- [x] **Persistencia local en OPFS**: Serialización integral `SILT_RAIZ_SAVE_V1` (`save_load.rs`) y almacenamiento en Origin Private File System (`opfsStorage.ts`) desde Pausa y Menú Principal.

---

## Fase 10 — Próximos Hitos

- [ ] **Cocina con fogón, antorchas con Palos y enfermería**: Comidas elaboradas de papas/zanahorias usando carbón/madera, iluminación nocturna y curación en camas médicas.
- [ ] **Clima dinámico y estaciones**: Lluvia serena que riega cultivos y recarga hidratación, más brisa que anima árboles y agua.
- [ ] **Narrador Lua 5.5.1 y empaquetado PWA offline**: Eventos periódicos en `on_cycle` y caché offline de los recursos `.wasm`.
