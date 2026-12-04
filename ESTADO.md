# Estado de Hatboo — 2026-12-03 20:49

**Veredicto:** de los 14 hallazgos de la auditoría, **11 cerrados**, 1 parcial y 2 pendientes de cosmética. Los arreglos son reales y verificados, no solo declarados en el mensaje del commit. Aparecieron 4 grietas nuevas en el código de los arreglos, todas menores y acotadas.

Tres commits nuevos desde `b8b76f8`: `efb8e43` (auditoría P1/P2/P3), `86b515f` (warnings + CI), `2de5b97` (loop guard), más cambios sin commitear.

---

## 1. Gates: de 2 en rojo a 0

| Gate | Antes | Ahora |
|---|---|---|
| `cargo fmt --check` | ❌ 27 hunks · 12 archivos | ✅ **0** |
| `cargo clippy -D warnings` | ❌ 3 errores | ✅ **0** |
| `cargo check --workspace` | ✅ 0 errores · 12 warnings | ✅ (CI lo cubre) |
| CI | ❌ no existía | ✅ `.github/workflows/ci.yml` |
| `cargo test` | ❌ no compila | ⚠️ **sigue sin ejecutarse** |

---

## 2. Hallazgos de la auditoría

### Cerrados (11)

| Hallazgo | Evidencia del arreglo |
|---|---|
| Prompt tiny de `oi-kit-local-inference` decía "You are goose… AAIF" | Ya dice Hatboo |
| Alias `@goose` / `@g` en `term.rs` | Renombrados a `@hatboo` |
| Fallback de binario `"goose"` (`term.rs:248`) | Corregido |
| Wizard `configure` (~28 strings) | Limpio, incluido `"You are goose, an AI assistant."` |
| Manpages con cross-refs `goose-xxx` | Corregido |
| User-agent `goose/` en `image.rs` | Corregido |
| `"Check that your Goose setup is working"` | Corregido |
| `compaction_summary.md` con `~/.config/goose` | Corregido |
| Exclusión mutua de one-shot `/ask` y `/plan` | Ambos guardan y restauran el modo contrario |
| `/status` no mostraba el modo | Ahora imprime `CLI Mode: ask/plan/agent` |
| Versión `1.61.0` (heredada de goose) | `0.1.0` (sin commitear) |

### Parcial (1)

**Enforcement de `/ask`.** Ya no es solo texto: ahora cambia a `GooseMode::Approve` durante la petición y lo restaura después. Es el mecanismo correcto. Quedan tres grietas (sección 3).

### Pendientes (2, cosméticos)

- `crates/hatboo/src/skills/builtins/goose_doc_guide.md:2` → `name: goose-doc-guide`
- `crates/hatboo/src/config/base.rs:86,92,424` → comentarios con `~/.config/goose/config.yaml`

---

## 3. Grietas nuevas en el código de los arreglos

**3.1 Un mensaje que empiece con `/` desactiva el modo ask.**
`session/mod.rs:876`: `is_slash_cmd = content.trim_start().starts_with('/')`, y el guard es `self.ask_mode && !is_slash_cmd`. Escribir `/usr/bin/env falla al arrancar` en modo ask pasa **sin prefijo y sin `Approve`**, mientras `/status` sigue diciendo `ask (read-only)`. Arreglo: comparar contra la lista real de comandos, no contra el primer carácter.

**3.2 El enforcement falla en silencio.**
`let _ = self.services.update_goose_mode(...)` descarta el error al activar y al restaurar. Si falla, la sesión corre con auto-aprobación mientras la interfaz afirma "read-only". Una función de seguridad debería avisar.

**3.3 `Approve` pide aprobación por cada tool call.**
En modo lectura, leer 5 archivos = 5 prompts. Seguro pero incómodo. `SmartApprove` o una allowlist de tools de lectura encajan mejor con la intención de "Q&A cómodo".

**3.4 Restauración desde el modo global, no el de la sesión.**
`mod.rs:918` lee `Config::global().get_goose_mode()`. Si abriste la sesión con `--mode smart_approve` y el config global dice `auto`, salir de ask te deja en `auto` — cambia el modo sin avisar.

---

## 4. Pendientes del plan (`MEJORAS.md`)

| Punto | Estado |
|---|---|
| 1. `default` mínimo + `ring` | ⚠️ Parcial: NASM se resolvió con env var en CI y documentándolo en el README. `aws-lc-rs` sigue, así que en máquina limpia `cargo build` aún falla. Decisión legítima, pero no elimina la causa. |
| 2. CI con los tres gates | ⚠️ Dos de tres: **no hay `cargo test`**. Los 4.361 tests siguen sin correr. |
| 3. Camino de modelo local | ⚠️ Avanzó: prompt arreglado, loop guard y `max_turns` adaptativo para modelos chicos. Falta medir calidad real. |
| 6. `doctor --privacy` | ✅ Existe, pero es **declarativo**: reporta endpoints configurados, no observa conexiones. El README dice "Verify anytime"; la diferencia entre declarar y demostrar es justo el valor. |
| 7. Cortar roaming/gateway/live-voice | ⏸ Sin tocar (siguen tras feature flags) |
| 8. README | ✅ Reescrito: "Why Hatboo", requisitos, quick start, comandos |

**Deuda nueva:** la lista de providers locales está duplicada en `doctor.rs:55` y `builder.rs:907`. Van a divergir al primer provider nuevo.

---

## 5. Métricas

| Señal | Antes | Ahora |
|---|---|---|
| Hunks de fmt | 27 | 0 |
| Errores de clippy | 3 | 0 |
| Literales goose en cli+core | 484 | 457 |
| Archivos `.rs` con "goose" | 260 | 260 (resto: protocolo ACP, env vars, identificadores) |
| Crates documentados en `AGENTS.md` | 4 de 15 | 15 de 15 |
| Tests ejecutados | 0 de 4.361 | **0 de 4.361** |
| Versión | 1.61.0 | 0.1.0 |

---

## 6. Próximos cuatro pasos (menos de una hora en total)

1. **Añadir `cargo test` al CI** con `AWS_LC_SYS_PREBUILT_NASM=1`. Una línea; desbloquea el activo más grande del repo.
2. **Cerrar el bypass de `/`** y **avisar** si el cambio de modo falla. Dos cambios en el mismo bloque de `session/mod.rs`.
3. **Terminar el rebrand**: `goose-doc-guide` y los 3 comentarios de `base.rs`.
4. **Extraer `is_local_provider()`** a un solo lugar.

---

*Verificado con `cargo fmt --check` (0), `cargo clippy -D warnings` (0), re-chequeo de los 14 hallazgos y lectura de los diffs de `efb8e43`, `86b515f`, `2de5b97` y del working tree.*

*Nota: `REVISION.md` fue eliminado del repo en `86b515f`. Si se quiere conservar la auditoría como referencia, hay que recuperarla con `git show efb8e43:REVISION.md`.*
