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
- [x] **Exportador nativo `.PNG`** de Atlas (`592×474`) y mapa de semilla en Rust (`png` crate).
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

## Fase 4 — Construcción Conectada de Troncos, Biomas Espaciales, Arbustos y Optimización (Completada salvo mejoras futuras)

- [x] **Regla estricta de herramientas y rediseño de Hacha/Pala**: Bloqueo en Lua 5.5.1 y `world.rs` para impedir picar piedra/mena con hacha o talar árboles con pico; sprites mejorados `48×48` y en mano para **Hacha barbada curva** y **Pala puntiaguda con empuñadura D**.
- [x] **Paredes conectadas de troncos sin procesar (`16` máscaras NESW)**: Pincel `Pared (3M)` con empalizada cilíndrica de troncos que se unen automáticamente en horizontal, vertical, esquinas, T y cruces consumiendo `3` unidades de cualquier madera de bioma.
- [x] **Biomas regionales espaciales y especies de madera**: Zonas de **Bosque de Roble**, **Taiga de Pinos**, **Pantano de Sauces**, **Costa de Palmas** y **Sierra Rocosa** con madera diferenciada (`Roble`, `Pino`, `Sauce`, `Palma`) e indicador vivo del bioma bajo la cámara.
- [x] **Corte de arbustos (`Cortar` -> `Palos`)**: Nuevo pincel para marcar arbustos, cortarlos de forma autónoma y obtener **Palos** almacenables y contabilizados en el HUD.
- [x] **Corrección anti-bloqueo y cercanía al spawn**: Guardas secuenciales (`assigned`) en Lua, liberación de reservas ante atascos (`stuck_timer`), desvío lateral de colisiones y paseo anclado a `home_x/home_y`.
- [x] **Sueño autónomo al agotar energía**: Los colonos cansados (`energy <= 0.01`) interrumpen sus labores sin perder ítems ni dejar reservas bloqueadas, duermen con sprite acostado (`Sleep`) y recuperan su energía al `100%`.
- [x] **Zonas de Cultivo con selector (Papas y Zanahorias)**: Pincel `Cultivo`, selector de semilla (*Papas* / *Zanahorias*), etapas de crecimiento en `64×64` e inspector de parcela para cambiar la cosecha de toda una zona contigua.
- [x] **Modo Horizontal + Pantalla Completa Automática en Móvil y Optimización**: Aviso interactivo en móvil vertical + renderizado en punto fijo `16.16`, caché perezosa de sprites, BFS con caché de waypoints y ahorro de CPU en pausa.
- [ ] **Cocina, Artesanía con Palos y Enfermería**: Uso de **Palos** en herramientas/antorchas, fogones para cocinar papas/zanahorias y curación avanzada en camas cerca del refugio.
- [ ] **Regeneración orgánica de flora y lluvia serena**: Brotes jóvenes (`48×48`) y lluvias que expanden temporalmente el lodo húmedo.

---

## Fase 5 — Narrador Lua, Amenazas y Empaquetado PWA

- [ ] **Narrador de eventos en Lua 5.5.1**: Eventos periódicos (`on_cycle`, llegada de viajeros, incursiones menores que aprovechen la **Espada** equipada).
- [ ] **Guardado/carga determinista** de nombre, tamaño de mapa, semilla, profesiones, zonas y stock almacenado.
- [ ] **Empaquetado PWA offline** aprovechando el binario `.wasm` cacheado localmente.
