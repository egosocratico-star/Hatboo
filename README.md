# Hatboo

Hatboo is a private, local-first AI coding agent CLI built in Rust.

## Building

```powershell
cargo build --release -p hatboo-cli --bin hatboo
```

The compiled binary will be at `target/release/hatboo.exe` (or use `--profile lean` for a smaller binary: `target/lean/hatboo.exe`).

## Customizing

- **Telemetry:** Disabled by default (`TELEMETRY_ENDPOINT = None` in `crates/hatboo/src/telemetry.rs`). Set your own endpoint when ready.
- **Updates:** Disabled by default (`UPDATE_ENDPOINT = None` in `crates/hatboo-cli/src/commands/update.rs`). Configure your own release server when ready.
- **Config/Data Paths:** Stored under the `Hatboo/hatboo` application directory (`crates/hatboo/src/config/paths.rs`), or overridden via `HATBOO_PATH_ROOT`.
