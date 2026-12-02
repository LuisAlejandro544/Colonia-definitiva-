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

## Fase 4 — Construcción Modular, Necesidades y Cultivos (Próxima)

- [ ] **Planos y construcción en `64×64` (Constructor)**: Muros de piedra/madera, puertas, mesas de trabajo y chozas humanas construidas automáticamente con los recursos almacenados.
- [ ] **Cultivos agrícolas y cocina (Granjero / Cocinero)**: Parcelas de siembra con Azada y fogones de comida elaborada para aprovechar la profesión de Cocinero.
- [ ] **Enfermería y curación (Médico)**: Tratamiento de heridas/fatiga y descanso en camas cerca del refugio.
- [ ] **Regeneración orgánica de flora y lluvia serena**: Brotes jóvenes (`48×48`) y lluvias que expanden temporalmente el lodo húmedo.

---

## Fase 5 — Narrador Lua, Amenazas y Empaquetado PWA

- [ ] **Narrador de eventos en Lua 5.5.1**: Eventos periódicos (`on_cycle`, llegada de viajeros, incursiones menores que aprovechen la **Espada** equipada).
- [ ] **Guardado/carga determinista** de nombre, tamaño de mapa, semilla, profesiones, zonas y stock almacenado.
- [ ] **Empaquetado PWA offline** aprovechando el binario `.wasm` cacheado localmente.
