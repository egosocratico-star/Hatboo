# Hatboo Instructions

Hatboo is a private, local-first AI coding agent CLI built in Rust.

## Commands

### Check & Build
```powershell
cargo check -p hatboo-cli
cargo build --release -p hatboo-cli --bin hatboo
```

### Test & Lint
```powershell
cargo test -p hatboo
cargo fmt
cargo clippy -p hatboo-cli -- -D warnings
```

## Structure
- `crates/hatboo/` — Core agent engine (`agents/`, `providers/`, `session/`, `config/`, `telemetry.rs`)
- `crates/hatboo-cli/` — CLI entry point (`src/main.rs`, `src/cli.rs`, `src/commands/update.rs`)
- `crates/hatboo-mcp/` — Built-in MCP servers
- `crates/oi-kit-*` — Provider, context management, and local inference crates
