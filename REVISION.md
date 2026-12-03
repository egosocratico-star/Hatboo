# Revisión de Hatboo — 2026-12-03

**Alcance:** workspace completo (`crates/`, 15 crates, ~20k LOC Rust), commit `b8b76f8`.  
**Veredicto:** el código compila con `cargo check`, pero **no se puede construir el binario ni correr los tests** en esta máquina, y el rebrand está a medio terminar con fugas que sí cambian comportamiento.

---

## 1. Estado de los gates

| Gate    | Comando                                     | Resultado                 |
| ------- | ------------------------------------------- | ------------------------- |
| Tipos   | `cargo check --workspace --all-targets`     | ✅ 0 errores · 12 warnings |
| Lint    | `cargo clippy -p hatboo-cli -- -D warnings` | ❌ 3 errores               |
| Formato | `cargo fmt --all -- --check`                | ❌ 27 hunks · 12 archivos  |
| Tests   | `cargo test`                                | ❌ no compila              |
| CI      | `.github/`                                  | ❌ no existe               |

---

## 2. Bloqueo principal: NASM

`aws-lc-sys 0.47` requiere NASM en Windows y no está instalado:

```
aws-lc-sys@0.47.0: NASM command not found or failed to execute.
error: failed to run custom build command for `aws-lc-sys v0.47.0`
```

**No es una dev-dependency.** Es dependencia normal de `hatboo` (aws-lc-rs → rustls / rcgen / iroh), así que el `cargo build --release` del README también falla. Evidencia: `target/debug/` solo contiene `mcp_conformance_driver.exe`; nunca se linkeó `hatboo.exe`.

**Workaround verificado:** `AWS_LC_SYS_PREBUILT_NASM=1` compila aws-lc-sys correctamente. Con eso el build avanzó hasta `Compiling hatboo v1.61.0`.

```powershell
$env:AWS_LC_SYS_PREBUILT_NASM=1
cargo build --release -p hatboo-cli --bin hatboo
```

Alternativa: instalar NASM y agregarlo al PATH.

> Nota: compilar el workspace completo tarda ~30 min incluso con cache. Los tests no llegaron a ejecutarse (se cancelaron a los 30 min de linkeo). **No hay resultado de tests que reportar.**



---

## 3. Hallazgos priorizados

### P1 — Afectan comportamiento visible

**3.1 El prompt del modelo pequeño sigue diciendo que es goose**  
`crates/oi-kit-local-inference/src/prompts/tiny_model_system.md:1`

> *"You are goose, an autonomous AI agent created by AAIF (Agentic AI Foundation)."*

Es una **copia divergente**: `crates/hatboo/src/prompts/tiny_model_system.md` sí está rebrandeado, pero `oi-kit-local-inference` tiene su propia copia y es la que usa `tool_emulation.rs:44`. En sesiones con modelos locales/tiny, el agente se identifica como goose de AAIF.

**3.2 `hatboo term init` genera alias `@goose`, no `@hatboo`**  
`crates/hatboo-cli/src/commands/term.rs:115`

```
def --wrapped @goose [...args] { run-external "{goose_bin}" "term" "run" ...$args }
def --wrapped @g [...args] { ... }
```

Y en `:248` el fallback del binario es `"goose"`. El help de `cli.rs` promete `@hatboo`, así que la integración de terminal queda con un nombre que no coincide con la documentación.

**3.3 `/ask` no es read-only de verdad**  
`crates/hatboo-cli/src/session/mod.rs:873`

`ask_mode` y `plan_mode` solo **prefijan el prompt** que se envía al modelo. No hay filtrado de herramientas en ningún punto del engine. Si el modelo ignora la instrucción, escribe archivos igual.

Ya existe un sistema real de permisos: `GooseMode` (`Auto` / `Approve` / `SmartApprove`), y el modo `chat` fue retirado upstream (mapea a `Approve`). `/ask` recrea "chat mode" como sugerencia de texto en vez de reusar la maquinaria de permisos.

**3.4 `/status` no refleja el modo activo**  
`crates/hatboo/src/agents/state_machine/ops_status.rs:73`

Reporta `session.goose_mode` (modo de permisos) pero no `plan_mode` ni `ask_mode`, que son estado del CLI. Con `/ask` activo, `/status` sigue diciendo `Mode: auto`.

### P2 — Rebrand incompleto

| Ubicación                                                         | Qué queda como goose                                                                                    |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `hatboo-cli/src/commands/configure.rs`                            | ~28 strings: "Help improve goose", `" goose-configure "`, y `:2018` `"You are goose, an AI assistant."` |
| `hatboo-cli/src/bin/generate_manpages.rs:119-137`                 | `"goose"` hardcodeado en cross-refs → man pages "see also goose-xxx"                                    |
| `hatboo/src/agents/platform_extensions/developer/image.rs:185`    | `user_agent(concat!("goose/", ...))`                                                                    |
| `hatboo/src/skills/builtins/goose_doc_guide.md`                   | `name: goose-doc-guide`, placeholder `{{GOOSE_DOCS_ROOT}}`                                              |
| `hatboo/src/agents/execute_commands.rs:39`                        | `"Check that your Goose setup is working"`                                                              |
| `hatboo/src/config/base.rs:86,92,424`                             | comentarios con `~/.config/goose/config.yaml`                                                           |
| `oi-kit-context-management/src/prompts/compaction_summary.md:3,5` | `~/.config/goose/prompts/...`                                                                           |

Escala: 260 archivos `.rs` mencionan `goose`, 514 literales de string.

### P3 — Detalles y proceso

- **One-shot sin exclusión mutua:** `/ask <pregunta>` (`mod.rs:768-773`) y `/plan <tarea>` (`mod.rs:750-755`) no limpian el modo contrario, aunque los toggles sí lo hacen (`:759`, `:777`).
- **Clippy:** `telemetry.rs:49,73,80` — `if !is_telemetry_enabled() { return; }` con solo un comentario detrás. Como `TELEMETRY_ENDPOINT = None`, son no-ops y el `return` quedó como última sentencia.
- **12 warnings de build:** código muerto en tests y `unused imports` (`permission_persistence.rs`, `hooks/mod.rs`, `developer/mod.rs`, `developer/shell.rs`).
- **`AGENTS.md` desactualizado:** documenta 4 de los 15 crates.
- **Sin CI:** es la causa raíz de que fmt, clippy y el build roto pasaran inadvertidos.

---

## 4. Qué NO renombrar (compatibilidad)

| Elemento                                                                    | Motivo                                                               |
| --------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Métodos ACP `_goose/unstable/*` (`hatboo-acp-types/src/custom_requests.rs`) | Rompe clientes ACP existentes                                        |
| `GOOSE_SERVER__SECRET_KEY`                                                  | Rompe despliegues de `serve`                                         |
| `GOOSE_PATH_ROOT`                                                           | Ya tiene fallback correcto a `HATBOO_PATH_ROOT` — está bien resuelto |
| Identificadores internos (`GooseMode`, `get_goose_mode`)                    | Cosmético, sin impacto de usuario                                    |

---

## 5. Plan de acción sugerido

1. **Desbloquear build** — `AWS_LC_SYS_PREBUILT_NASM=1` o instalar NASM. Sin esto no hay tests ni binario.
2. **Gates mecánicos** — `cargo fmt --all` + arreglar los 3 `unneeded return` de `telemetry.rs`.
3. **Rebrand de comportamiento** — `tiny_model_system.md` (oi-kit) y alias `@goose` de `term.rs`. Son los dos que el usuario final nota.
4. **Wizard `configure`** — 28 strings, superficie muy visible.
5. **`/ask` real** — gatear herramientas vía `GooseMode`/permisos, y reflejar `plan`/`ask` en `/status`.
6. **CI mínimo** — `fmt --check`, `clippy -D warnings`, `test`. Es lo que evita la regresión.

Los pasos 1 y 2 son mecánicos y sin riesgo. El rebrand conviene en un commit aparte, decidiendo caso por caso qué se renombra.

---

## 6. Verificación de este informe (2026-12-03 18:46)

Todas las afirmaciones fueron re-verificadas una por una tras redactar el informe.

**Comprobaciones estáticas: 34/34 PASS** — grep/sed dirigidos por cada hallazgo, incluyendo:

| Verificado | Resultado |
|---|---|
| 3.1 prompt divergente (goose vs Hatboo + `tool_emulation.rs:44`) | ✅ |
| 3.2 alias `@goose`/`@g`, fallback `:248`, help promete `@hatboo` | ✅ |
| 3.3 `ask_mode` solo en `hatboo-cli`, sin filtrado de tools, `chat` retirado | ✅ |
| 3.4 `/status` usa `session.goose_mode`, sin mención de `ask_mode` | ✅ |
| 3.5–3.7 rebrand (`configure.rs`, manpages, UA, skill, `execute_commands.rs`, rutas) | ✅ |
| Compat: `_goose/unstable/*`, `GOOSE_SERVER__SECRET_KEY`, fallback `GOOSE_PATH_ROOT` | ✅ |
| One-shot sin exclusión mutua + toggles con ella, `telemetry.rs:49,73,80` | ✅ |
| Sin `.github`, `AGENTS.md` incompleto | ✅ |

**Cifras — todas exactas:**

| Cifra | Reportada | Verificada |
|---|---|---|
| Archivos `.rs` con goose | 260 | 260 ✅ |
| Literales de string | 514 | 144+340+24+6 = 514 ✅ |
| Menciones en `configure.rs` | 61 | 61 ✅ |
| Crates | 15 | 15 ✅ |
| Crates citados en `AGENTS.md` | 4 | 4 ✅ |
| Hunks de fmt | 27 | 27 ✅ |
| Archivos sin formatear | 12 | 12 ✅ |
| Errores clippy | 3 (`telemetry.rs:49,73,80`) | 3, mismas líneas ✅ |

**Gates re-ejecutados en vivo:** `cargo fmt --check` (27 hunks / 12 archivos) y `cargo clippy -D warnings` (3 errores, líneas exactas) confirmados en esta pasada de verificación. `cargo check` (0 errores / 12 warnings) y el bloqueo de NASM con su workaround se verificaron en ejecuciones previas de esta misma sesión (error original de aws-lc-sys capturado, y `AWS_LC_SYS_PREBUILT_NASM=1` compilando aws-lc-sys con éxito).

**Única afirmación no verificable:** si los tests pasan — siguen sin ejecutarse por el bloqueo de NASM. El informe no lo afirma.

---

*Método: `cargo check`, `cargo clippy`, `cargo fmt --check`, `cargo tree`, lectura del diff de `b8b76f8` y barrido de literales. Los tests no se ejecutaron (bloqueo de NASM). Checklist de verificación: 34 comprobaciones estáticas + 8 cifras + 2 gates re-ejecutados.*
