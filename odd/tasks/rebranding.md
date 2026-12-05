# Rebranding completo y organización de Hatboo

## Specs
- S1: `HATBOO_*` es el prefijo canónico de variables de entorno; `GOOSE_*` sigue funcionando como alias heredado, sin romper configuraciones existentes.
- S2: Los valores persistidos en `config.yaml` usan claves `HATBOO_*`; los archivos existentes con `GOOSE_*` se migran al leerse y se siguen leyendo durante la transición.
- S3: Las rutas de datos del producto usan `hatboo`; los datos existentes bajo `goose` se migran en el primer arranque sin pérdida.
- S4: El servidor MCP de memoria usa `~/.config/hatboo/memory` y `.hatboo/memory`, migrando desde las rutas de `goose`.
- S5: Skills y agentes usan `.hatboo/skills` y `.hatboo/agents` como rutas canónicas; `.goose/*` se sigue leyendo como legado; la skill integrada se llama `hatboo-doc-guide`.
- S6: Toda la UI (configure, doctor, mensajes de error, prompts) dice "Hatboo" y nunca "goose".
- S7: El release publica binarios para Windows x86_64, Linux x86_64/aarch64 y macOS x86_64/aarch64, y el updater selecciona el asset correcto o informa con claridad cuando no existe.
- S8: La versión pasa a `0.2.0` y se publica el tag `v0.2.0`.
- S9: `cargo fmt --all -- --check`, `cargo clippy -p hatboo-cli -- -D warnings`, `cargo check --workspace --all-targets` y `cargo test -p hatboo-cli --lib` pasan.

## Tasks
- T1 (S1): hecho — `config::env_compat` con `HATBOO_*` canónico, `GOOSE_*` de respaldo y promoción al inicio del proceso. Verificado con 4 tests unitarios.
- T2 (S2): hecho — alias y migración de claves `GOOSE_*` → `HATBOO_*` en `Config::get_param`, `set_param`, `update_param` y `migrations.rs`; keyring `hatboo` con lectura heredada de `goose`.
- T3 (S3): hecho — `migrate_legacy_dirs()` copia config y datos de Goose a Hatboo en el primer arranque, sin sobrescribir; se omite con `HATBOO_PATH_ROOT`.
- T4 (S4): hecho — `APP_STRATEGY` de `hatboo-mcp` a `Hatboo/hatboo`; memoria en `~/.config/hatboo/memory` y `.hatboo/memory`, con migración desde `.goose/memory`.
- T5 (S5): hecho — `.hatboo/skills` y `.hatboo/agents` canónicos; `.goose/*` y `.agents/*` siguen leyéndose; skill integrada `hatboo-doc-guide`.
- T6 (S6): hecho — UI de `configure`, `doctor`, errores, prompts, OAuth, export HTML/Markdown, banner, tutoriales y herramientas dice Hatboo; se conservan identificadores de protocolo (`GooseMode`, `_goose/*`, `goose+roam://`, `goose-acp/1`).
- T7 (S7): hecho — release para Windows x86_64, Linux x86_64/aarch64 y macOS x86_64/aarch64 en `.zip`; updater selecciona el asset exacto e informa si falta.
- T8 (S8): hecho — versión `0.2.0`, `CHANGELOG.md`; commit y tag `v0.2.0` (ver cierre).
- T9 (S9): hecho — `fmt`, `clippy`, `check` y tests de CLI pasan; los fallos restantes de la suite completa son pruebas de Unix o de rutas Windows preexistentes, documentados en el log.
- T10 (S6, S5): hecho — README, AGENTS.md, CHANGELOG, `.gitignore`, snapshots de prompt manager y docs de crates actualizados.
- T11 (S5, S6): hecho — `.hatboohints` es el nombre canónico de instrucciones de proyecto (`.goosehints` sigue leyéndose); directorios de checks en `.config/hatboo/checks`; rutas de inferencia local bajo `hatboo` con respaldo heredado; telemetría OTel se identifica como `hatboo`; cabeceras `X-Title: hatboo`; estado de terminal `app=hatboo`.

## Log
- L1: «si puedes hacer todo por completo y mejor organisado»
- L2: Plan aceptado: renombrar prefijo de entorno, migrar rutas de datos, unificar marca, publicar release multi-plataforma y subir a v0.2.0.
- L3: Los identificadores que terceros consumen (`GooseMode`, peticiones ACP `_goose/*`, prefijo `goose_config:`, esquema `goose+roam://`, ALPN `goose-acp/1`, ids de modelo Databricks `goose-*`) se mantienen para no romper compatibilidad.
- L5: Se mantienen los nombres de tipos del protocolo ACP (`GooseExtension`, `GooseMode`) y los esquemas `goose+roam://` / `goose-acp/1`; solo cambia la marca visible y las rutas propias de Hatboo.
- L4: Los tests de la suite completa que fallan en Windows usan `sh`/`touch`/`true`, comparan CRLF, dependen de permisos Unix o de canonicalización de rutas; no son regresiones de la marca.
