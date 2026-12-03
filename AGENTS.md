# AGENTS — Guía de Trabajo para Agentes y Colaboradores

Instrucciones operativas para intervenir en el código de **Silt & Raíz** manteniendo estabilidad modular y fidelidad al diseño.

## Principios Obligatorios

1. **Autonomía total de colonos**: No reintroducir clics ni botones de movimiento manual sobre colonos (clic para mover/caminar). Las herramientas de **designación sobre el mapa** (`Talar`, `Minar`, `Cortar`, `+ Almacén`, `Pared`, `Puerta`, `Suelo`, `Mesa`) solo marcan objetivos/zonas; toda decisión y ejecución estratégica de los colonos debe pasar por Lua 5.5.1, sus profesiones, estadísticas y `engine-wasm/src/world/`.
2. **Respetar el diseño y la lógica existente**: No cambiar iconos, paleta orgánica, pantallas ni mecánicas operativas sin solicitud explícita del usuario.
3. **Documentación en código**: Cada archivo nuevo o modificado debe incluir comentarios claros en español al inicio y en funciones clave explicando el propósito de su lógica.
4. **Licencias permisivas únicamente**: No agregar dependencias con licencias copyleft (GPL/AGPL) que obliguen a abrir el proyecto o exigir atribución restrictiva.
5. **No eliminar los encabezados `.h` de Lua**: Las cabeceras en `engine-wasm/vendor/lua-5.5.1/` y `engine-wasm/wasm_libc/` son necesarias para compilar Lua 5.5.1 hacia WebAssembly.
6. **Arquitectura modular**:
   - Renderizado pixel art, generación orgánica por biomas y bosques densos (`32/44/64/88`), semillas físicas (`PotatoSeed`/`CarrotSeed`), **Árbol de Enfoque y Líder** (`world/focus.rs`), estadísticas reales, carpintería, puertas, suelos, menas (`OreVein`), zonas, profesiones con XP (`máx. 5`), objetos del piso (`FloorItem`) y herramientas `48×48` residen en **Rust WASM** (`engine-wasm/src/world/`, `pixel_art/`, `png_export.rs`).
   - Prioridades autónomas dinámicas, entrega personal de órdenes del Líder y comportamiento tranquilo por defecto residen en **Lua 5.5.1** (`engine-wasm/src/lua_vm/default_colony.lua`, importado sin duplicar en `src/engine/luaPresets.ts`).
   - React (`src/components/` y `src/engine/webgpuRenderer.ts`) gestiona la presentación **WebGPU** (con respaldo automático Canvas 2D), menús, modal inicial (`ColonySetupModal.tsx`), **`FocusTreeModal.tsx`**, visor Atlas y HUD desacoplado (~6 Hz) con inspectores cerrables (`ColonistInspector`, `CarpenterInspector`, `FarmInspector`).
7. **Reconstrucción obligatoria de WASM**: Si modificas archivos `.rs`, `.c` o `.h` dentro de `engine-wasm/`, debes ejecutar `cargo test` y `wasm-pack build` antes de compilar o probar el cliente web.

## Flujo de Verificación Estándar

Antes de dar por finalizada cualquier tarea, ejecuta en orden:

```bash
# 1. Tests de Rust (28 tests: ruido toroidal, bosques, semillas, enfoque, líder, carpintería, PNG y Lua)
. "$HOME/.cargo/env" && cargo test --manifest-path engine-wasm/Cargo.toml

# 2. Compilación WASM en modo release hacia src/wasm-pkg
. "$HOME/.cargo/env" && wasm-pack build engine-wasm --target web --out-dir ../src/wasm-pkg --release

# 3. Tests unitarios de estado/utilidades TypeScript (15 tests)
npx --yes tsx --test src/engine/gameState.test.ts

# 4. Validación de TypeScript y bundle Vite
npm run lint
npm run build
```

## Convenciones de Idioma

- Toda la interfaz de usuario, comentarios principales y documentación del proyecto deben redactarse en **español claro y técnico**.
- Evitar nombres de marcas comerciales protegidas en archivos, sprites o presets.
