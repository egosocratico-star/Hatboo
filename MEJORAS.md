# Plan para hacer Hatboo el mejor

**Tesis:** el mejor Hatboo no es "goose rebrandeado", es *el agente en el que puedes confiar tu repositorio privado, corriendo en tu máquina*. Toda decisión se mide contra esa frase.

---

## Punto de partida (datos medidos)

| Dato | Valor | Por qué importa |
|---|---|---|
| Paquetes resueltos en `Cargo.lock` | 1.102 | Superficie de mantenimiento y de ataque |
| Features en `default` de `hatboo-cli` | 16 | Incluye AWS SDK, candle, boa, 10 gramáticas tree-sitter |
| Tests existentes | 4.361 | Activo parado: no se ejecutan |
| Configuración de CI | ninguna | Causa raíz de que fmt/clippy/build roto pasaran inadvertidos |
| Versión del workspace | `1.61.0` | Es el número de goose, no el de Hatboo |
| Dependencias directas de `hatboo` | 119 | — |

---

## 1. Decidir si es fork o producto

**Problema.** Se conservó el código de goose, su número de versión y su estructura, pero se borró el tooling que permite mantenerlo: CHANGELOGs, `scripts/`, CI. Se heredó la deuda y se tiraron los instrumentos para pagarla.

**Movimiento.** Elegir explícitamente una de dos:

- **Fork sincronizado** — `upstream` como remote, rebase periódico, diff con goose pequeño y auditable. Barato, pero la identidad es "goose con extras".
- **Producto propio** — asumir todo el surface. Entonces el rebrand es el 20% del trabajo que falta, no el 100%.

**Resultado.** Deja de haber un punto medio insostenible: heredar la versión de otro producto y borrar su historial. Un usuario que vea `1.61.0` asumirá que es goose 1.61.0.

---

## 2. El build *es* el producto

**Problema.** `default` habilita 16 features. Un agente de código privado no necesita el AWS SDK ni OpenTelemetry para arrancar. Y `aws-lc-sys` exige NASM/cmake, lo que hoy impide construir en Windows.

**Movimiento A — `default` mínimo.**
Dejar `rustls-tls`, `system-keyring`, `bundled-mcp`, `scheduler`. Todo lo demás opt-in.

**Movimiento B — cambiar el proveedor TLS a `ring`.**
`ring` ya es dependencia **no opcional** (`hatboo/Cargo.toml:244`), y el propio comentario en `hatboo/Cargo.toml:78` documenta que `rcgen` usa ring porque aws-lc-rs está reservado para `rustls-tls`. Ya existe el backend necesario: `rustls` 0.23 soporta ambos proveedores. Sustituir `aws-lc-rs` por `ring` en la feature `rustls-tls` **elimina `aws-lc-sys`**, sus build scripts en C y la exigencia de NASM/cmake.

**Ojo con `portable-default`:** no es portable. Sigue trayendo `aws-providers`, `otel`, `live-voice` y `tree-sitter` con sus 10 gramáticas. El nombre promete más de lo que entrega.

**Resultado.** Build reproducible en cualquier máquina sin instalar toolchain nativo, y tiempo de compilación a una fracción.

---

## 3. CI: los 30 minutos con mejor retorno del repo

**Problema.** 4.361 tests que no corren en ninguna parte. Sin red de seguridad, cada cambio futuro es una moneda al aire.

**Movimiento.** Workflow con `fmt --check`, `clippy -D warnings` y `test`, en matrix Windows/Linux/macOS.

**Resultado.** Todos los hallazgos del informe se vuelven imposibles de repetir.

---

## 4. Un solo eje de comportamiento

**Problema.** Conviven cuatro modelos mentales de "cómo debe actuar el agente": `GooseMode` (permisos), `plan_mode`, `ask_mode`, `/goal` y `/grind`. Y el modo activo es **invisible**: `/status` no lo muestra ni el prompt lo indica.

**Movimiento.** Consolidar en dos ejes claros (capacidad × autonomía) y mostrar el estado siempre en el prompt o barra de estado.

**Resultado.** Para una herramienta que escribe en el repo del usuario, no saber si está en modo lectura es un bug de seguridad, no un detalle de UX.

---

## 5. Enforce, no sugerir

**Problema.** `/ask` y `/plan` son instrucciones en el prompt. Si el modelo las ignora, escribe archivos igual.

**Movimiento.** Usar la maquinaria que ya existe: `GooseMode` con `Approve`/`SmartApprove` y el sistema de permisos, en lugar de texto persuasivo.

**Resultado.** Un agente al que se le pide amablemente que no escriba no es seguro; es uno que casi siempre obedece. Esta es exactamente la diferencia entre juguete y herramienta.

---

## 6. El wedge real: local-first verificable

**Problema.** "Private, local-first" es hoy una afirmación de marketing, no una propiedad del sistema. Lo único que la haría verdad es el camino de inferencia local funcionando bien — y es la ruta menos probada (el prompt tiny sigue diciendo goose, señal de que nadie la ejecutó).

**Movimiento.** `hatboo doctor --privacy`: demostrar que no hay egress salvo al endpoint configurado, con la lista de conexiones observadas. Arreglar antes el prompt de `oi-kit-local-inference` y medir calidad real del modelo local.

**Resultado.** Un diferenciador que nadie más ofrece: una afirmación de privacidad auditable en vez de prometida.

---

## 7. Cortar lo que no se necesita

**Problema.** `hatboo-roaming` (iroh p2p), gateway de Telegram y `live-voice` son las ambiciones multi-superficie de goose. Para un agente local de código son coste de mantenimiento puro.

**Movimiento.** Mantenerlas tras feature flags apagadas y evaluar su eliminación.

**Resultado.** Cada crate que no hay que rebasear es un crate que no rompe.

---

## 8. El README es la puerta

**Problema.** 20 líneas: sin instalación, sin sesión de ejemplo, sin "por qué Hatboo". `AGENTS.md` documenta 4 de 15 crates.

**Movimiento.** Instalación, ejemplo real de sesión, y la tesis del producto en las primeras cinco líneas.

**Resultado.** Para una herramienta cuyo valor es la confianza, la documentación es parte del producto.

---

## Los tres del próximo mes

1. **`default` mínimo + `ring`** — desbloquea el build en cualquier máquina sin NASM. Es la base de todo lo demás.
2. **CI con los tres gates** — convierte la calidad en algo automático en vez de manual.
3. **Camino de modelo local funcionando de punta a punta** — prompt arreglado, medición honesta de calidad.

Con eso Hatboo deja de ser "goose rebrandeado" y empieza a ser algo que alguien elegiría a propósito.

---

## Lo que NO hacer

**Perseguir paridad de features con goose.** Ahí se pierde por definición: ellos tienen un equipo y años de delantera. La ventaja tiene que venir de ser más pequeño, más privado y más confiable, no de tener más comandos.

---

## Cómo saber si mejoró

| Señal | Hoy | Objetivo |
|---|---|---|
| `cargo build` en Windows limpio | ❌ falla (NASM) | ✅ sin toolchain nativo |
| Gates en CI | ❌ no existen | ✅ 3 gates en 3 SO |
| Tests ejecutándose | 0 de 4.361 | 4.361 |
| Features en `default` | 16 | ~4 |
| Modo activo visible | ❌ | ✅ siempre |
| Afirmación de privacidad | retórica | auditable con `doctor` |

---

*Basado en la revisión de `REVISION.md` (commit `b8b76f8`), con datos verificados de `Cargo.lock`, `Cargo.toml` y los gates ejecutados el 2026-12-03.*
