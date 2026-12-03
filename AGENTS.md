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

## Workspace Crates (15)
- `crates/hatboo` — Core agent engine (`agents/`, `providers/`, `session/`, `config/`, `telemetry.rs`, `tool_monitor.rs`)
- `crates/hatboo-cli` — CLI entry point (`src/main.rs`, `src/cli.rs`, `src/commands/update.rs`, `src/session/`)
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
