# Contributing to Hatboo

Hatboo is a private, local-first AI coding agent written in Rust. The engine is
derived from the Apache-2.0 Goose codebase; upstream protocol identifiers are
kept for compatibility, while user-facing text and Hatboo-owned paths use the
Hatboo brand.

## Setup

- Rust `1.99.0` (`rust-toolchain.toml`)
- LLVM / `libclang` for bindgen
- On Windows, `AWS_LC_SYS_PREBUILT_NASM=1` unless NASM is on `PATH`

```powershell
cargo build -p hatboo-cli --bin hatboo
```

## Before sending a change

```powershell
cargo fmt --all -- --check
cargo clippy -p hatboo-cli -- -D warnings
cargo check --workspace --all-targets
cargo test -p hatboo-cli --lib
cargo test -p hatboo-mcp --lib
```

The full `hatboo` library suite has tests that need a POSIX shell, case-sensitive
paths or Unix permissions; on Windows those fail for environmental reasons. Run
the suite on Linux if you touched that area.

## Workflow (ODD)

Hatboo follows Organic-Driven Development: scale the process to the real risk of
the change.

- Small, well-understood changes can go straight to code.
- Large or risky changes (money, permissions, user data, migrations, multi-session
  work) get one document in `odd/tasks/<feature>.md` with specs (`S#`), tasks
  (`T#`) and a log (`L#`) that quotes the request verbatim.

Keep the user's exact words in specs (UI labels, error messages, acceptance
criteria). Pass the document path - not a summary - when delegating.

## Style

- Match the surrounding code; no drive-by rewrites.
- User-facing text says Hatboo, never goose.
- Internal protocol names (`GooseMode`, `_goose/*`, `goose_config:`,
  `goose+roam://`, `goose-acp/1`) stay as they are.
- New configuration should read `HATBOO_*` first through `config::env_compat`;
  `GOOSE_*` remains a legacy fallback.

## License

Contributions are accepted under the Apache-2.0 license. See `LICENSE` and
`NOTICE`.
