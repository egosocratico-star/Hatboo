# Hatboo Instructions

Hatboo is a private, local-first AI coding agent CLI built in Rust.

## Commands

### Check & Build
```powershell
cargo check --workspace --all-targets
cargo build --release -p hatboo-cli --bin hatboo
```

### Test, Format & Lint
```powershell
cargo test -p hatboo-cli --lib
cargo fmt --all -- --check
cargo clippy -p hatboo-cli -- -D warnings
```

> On Windows, `aws-lc-sys` needs `AWS_LC_SYS_PREBUILT_NASM=1` unless NASM is on
> the PATH. A full release build from a clean `target/` takes roughly 70 minutes.

## Branding and environment

Hatboo is an independent product. Code, UI text, and documentation say **Hatboo**, never "goose".

- The canonical environment prefix is `HATBOO_`. Legacy `GOOSE_` variables are mirrored at
  startup by `hatboo::config::env_compat::promote_hatboo_prefix` and remain supported.
- Persisted config keys migrate from `GOOSE_*` to `HATBOO_*` in `config::migrations`.
- Data, memory, skills, and agent paths use `.hatboo` and the Hatboo app strategy. Legacy
  `goose` directories are migrated or read as fallbacks.
- Protocol identifiers that third parties depend on (`GooseMode`, ACP request names, the
  `goose_config:` ACP candidate prefix) stay as-is.
- Roaming cards are emitted as `hatboo+roam://`; legacy `goose+roam://` cards are still accepted.

## Development protocol: ODD

Hatboo follows **Organic-Driven Development**. Scale the amount of process to
the real size, uncertainty and risk of the change. A three-line fix does not
need a planning pipeline; a three-day feature does not lose its context between
sessions.

### 1. Authorization

**A question is not authorization to edit.** If you are asked a question, asked
to review something, or asked for a proposal, inspect and answer — then wait.
Do not modify files.

Only an imperative authorizes a change: "add", "fix", "refactor", "hazlo".

> `¿Por qué falla este test?` → investigate and explain. Read-only.
> `Arregla el test que falla` → edit. Authorized.

### 2. Explore in proportion

Read the code related to the change. Do not read half the repository to change
a literal.

### 3. Classify by understanding, risk and resumability

**Never by file count.** Ask the diff test:

> If someone opens the original request and the `git diff` tomorrow, will they
> know enough to continue?

- **Small** — understood, contained risk, resumable from request + diff.
  Do it inline. No document, no subagents.
- **Large** — multiple sessions, external waits, requirements too long to
  survive compaction, or it touches **money, permissions, user data or
  migrations**. Write one feature document **before** changing code, and say how
  many tasks it holds.

A mechanical rename across 80 files is still small. A one-line change to
invoice rounding is large, because the reasoning behind it is not recoverable
from the diff.

### 4. One feature document, not an artifact pipeline

Large work gets exactly one file: `odd/tasks/<feature>.md`.

```markdown
# Exportar tareas a CSV

## Specs
- S1: «El botón dice "Exportar CSV" y descarga tareas.csv»
- S2: «Si no hay tareas, el botón aparece deshabilitado»
- S3: Las fechas van en ISO 8601

## Tasks
- T1 (S1, S3): endpoint GET /tasks/export — commit a1b2c3d
- T2 (S1, S2): botón en la vista de lista — pendiente

## Log
- L1: «Añade exportar a CSV en la lista de tareas. Que el botón diga "Exportar CSV" y si no hay tareas, deshabilitado.»
- L2: Cambio pedido: separador ; en vez de , para Excel en español
```

No proposal folder, no separate design doc, no task list in another file.

### 5. Preserve the user's exact words

Quote UI labels, error messages, examples and acceptance criteria literally in
`S#`. Do not rewrite them into abstract requirements — that is how semantic
drift enters. `L1` is always the original request, never rewritten; later
changes are appended as `L2`, `L3`, …

### 6. Pass documents by reference

When delegating to a subagent, give it **the path to the document** and the `S#`
references it must satisfy. Never a summary. Every paraphrase is a game of
telephone: a 73-line spec with 26 hidden checks lost 13 of them when passed
through paraphrases, and passed intact when passed by reference.

### 7. Test first when it is meaningful

RED → GREEN → REFACTOR, when an executable test exists and the expected result
is clear.

- One RED test per requested rule.
- One behaviour-preservation test per touched command or option.
- Nothing padded in.

If no meaningful runnable test exists, say so and run functional checks instead.
Do not invent a weak test to satisfy the workflow.

### 8. Close with a verified report

Do not just say "done". Report:

- What was implemented
- What was verified
- Which checks passed
- Which checks failed
- What remains pending
- The next step

### Using the CLI

```powershell
hatboo odd classify "cambia el redondeo de la factura"   # intent + size + reasons
hatboo odd new exportar-csv --request "..." --spec "..."  # create a document
hatboo odd list                                            # list documents
hatboo odd show exportar-csv                               # print one
hatboo odd spec exportar-csv "El botón dice \"Exportar CSV\""
hatboo odd task exportar-csv --specs S1,S2 "endpoint GET /tasks/export"
hatboo odd log exportar-csv "cambio: separador ; en vez de ,"
hatboo odd done exportar-csv T1 --commit a1b2c3d
```

`HATBOO_ODD=0` disables ODD system prompt injection. `HATBOO_ODD_DIR` overrides
the document directory (default `odd/tasks` under the working directory).

## Workspace Crates (15)
- `crates/hatboo` — Core agent engine (`agents/`, `providers/`, `session/`, `config/`, `telemetry.rs`, `tool_monitor.rs`)
- `crates/hatboo-cli` — CLI entry point (`src/main.rs`, `src/cli.rs`, `src/commands/update.rs`, `src/commands/odd.rs`, `src/session/`)
- `crates/hatboo-mcp` — Built-in MCP servers
- `crates/hatboo-roaming` — Peer-to-peer roaming transport (iroh-based)
- `crates/hatboo-acp-macros` — ACP procedural macros
- `crates/hatboo-acp-types` — ACP request/notification types
- `crates/hatboo-test` — Integration test crate
- `crates/hatboo-test-support` — Shared test fixtures and helpers
- `crates/oi-kit-agent` — Agent runtime primitives & steering queue
- `crates/oi-kit-bindings` — Language bindings packaging
- `crates/oi-kit-context-management` — Context window & compaction management
- `crates/oi-kit-download-manager` — Model/asset download manager
- `crates/oi-kit-local-inference` — Local GGUF/Candle inference & tiny-model prompts
- `crates/oi-kit-provider-types` — Canonical provider/model types & registry
- `crates/oi-kit-providers` — Cloud & local LLM provider implementations
