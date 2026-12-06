# Hatboo

**Hatboo** is a private, local-first AI coding assistant and autonomous agent CLI built in Rust.
It is designed to run on your own machine, against your own repositories, without third-party
telemetry, forced updates, or hidden network calls.

## Why Hatboo

- **Private by default.** Zero telemetry (`TELEMETRY_ENDPOINT = None`) and no background update
  checks. Updates only run when you type `hatboo update`. Verify anytime with
  `hatboo doctor --privacy`.
- **Adaptive modes.** Use `/ask` for read-only Q&A, `/plan` for step-by-step planning, or normal
  agent mode for full execution and verification.
- **Local and cloud.** Works with local models (`ollama`, `local-inference` GGUF/Candle) as well as
  Anthropic, OpenAI, Gemini, OpenRouter, and AWS Bedrock.
- **Loop protection.** Identical consecutive tool calls are capped, and `max_turns` adapts to modest
  local models and small context windows.
- **Organic-Driven Development (ODD).** A built-in protocol that scales process to the real risk of a
  change and keeps large features resumable from one document.

## Install

Prebuilt binaries are published for Windows, Linux and macOS on the
[Releases](https://github.com/egosocratico-star/Hatboo/releases) page.

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/egosocratico-star/Hatboo/main/scripts/install.ps1 | iex
```

Linux and macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/egosocratico-star/Hatboo/main/install.sh | sh
```

Both installers verify the SHA-256 checksum, put the binary in a per-user
directory and (on Windows) add it to your PATH. Then run `hatboo configure`.
A much smaller `-lean` build is attached to every release for download.

## Requirements

- Rust `1.99.0` (see `rust-toolchain.toml`)
- LLVM / `libclang` (for bindgen)
- NASM on Windows for `aws-lc-sys`, unless `AWS_LC_SYS_PREBUILT_NASM=1` is set

## Build

```powershell
cargo build --release -p hatboo-cli --bin hatboo
```

The binary is written to `target\release\hatboo.exe` on Windows, or `target/release/hatboo`
elsewhere. For a much smaller binary, drop the heavy optional features with
`--no-default-features --features lean` (see `crates/hatboo-cli/Cargo.toml`), optionally combined
with `--profile lean` for size-optimized code at the cost of a longer build.

## Quick start

```powershell
# 1. Configure a provider and model
hatboo configure

# 2. Audit privacy and network endpoints
hatboo doctor --privacy

# 3. Start an interactive session in a project
cd C:\path\to\your\project
hatboo session
```

Inside a session:

| Command | Effect |
| --- | --- |
| `/ask <question>` or `/ask` | Read-only Q&A mode (`[ask] >` prompt); mutations require approval |
| `/plan <task>` or `/plan` | Step-by-step planning mode (`[plan] >` prompt) |
| `/r` | Toggle full vs. compact tool output |
| `/status` | Show the active provider, model, and CLI mode |
| `/compact` | Summarize conversation history to save context |

## Configuration

Configuration lives in the platform config directory:

| Platform | Location |
| --- | --- |
| Linux / BSD | `~/.config/hatboo/config.yaml` |
| macOS | `~/Library/Application Support/Hatboo.hatboo.hatboo/config.yaml` |
| Windows | `%APPDATA%\Hatboo\hatboo\config\config.yaml` |

Project-scoped data uses `.hatboo/` inside the repository (memories, skills, agents). Project
instructions load from `.hatboohints` or `AGENTS.md`; the legacy `.goosehints` name is still read.
The legacy `.goose/` location is still read, so existing projects keep working.

### Environment variables

The canonical prefix is `HATBOO_`. Every legacy `GOOSE_` variable is still accepted as a fallback,
so existing scripts do not break.

```powershell
$env:HATBOO_PROVIDER = "anthropic"      # legacy: GOOSE_PROVIDER
$env:HATBOO_MODEL    = "claude-sonnet"  # legacy: GOOSE_MODEL
$env:HATBOO_MODE     = "auto"           # legacy: GOOSE_MODE
$env:HATBOO_DISABLE_KEYRING = "1"       # legacy: GOOSE_DISABLE_KEYRING
```

### Migrating from Goose

On first launch Hatboo copies the legacy Goose config and data directories into the Hatboo locations.
Existing files are never overwritten, and `.goose/` project directories remain readable.

## Updates

`hatboo update` checks the latest release, downloads the asset for your platform, and replaces the
running binary in place.

```powershell
hatboo update --check   # report the available version, install nothing
hatboo update           # download and install
```

Releases are public, so no token is needed. Setting `GITHUB_TOKEN` (or `GH_TOKEN`) is optional
and only raises the GitHub API rate limit.

On Windows the running executable cannot be overwritten, so it is renamed to `hatboo.exe.old` and
replaced; the leftover is deleted on the next launch. If the swap fails, the previous binary is
restored automatically.

Releases are published by `.github/workflows/release.yml` for Windows x86_64, Linux
x86_64/aarch64, and macOS x86_64/aarch64 whenever a `v*` tag is pushed.

## Organic-Driven Development

Hatboo ships an ODD protocol for large or risky changes:

```powershell
hatboo odd classify "cambia el redondeo de la factura"
hatboo odd new exportar-csv --request "..." --spec "..."
hatboo odd list
hatboo odd show exportar-csv
hatboo odd spec exportar-csv "El botón dice \"Exportar CSV\""
hatboo odd task exportar-csv --specs S1,S2 "endpoint GET /tasks/export"
hatboo odd done exportar-csv T1 --commit a1b2c3d
```

Documents live in `odd/tasks/<feature>.md`. Set `HATBOO_ODD=0` to disable the system-prompt
injection, or `HATBOO_ODD_DIR` to change the document directory.

## Development

The documentation site lives in [`docs/`](docs/README.md) (mdBook: architecture, configuration
and ACP compatibility). The workspace layout and how one turn flows through the crates are
described in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

```powershell
cargo fmt --all -- --check
cargo clippy -p hatboo-cli -- -D warnings
cargo check --workspace --all-targets
cargo test -p hatboo-cli --lib
```

## Provenance

Hatboo is an independent project built on the Apache-2.0 licensed Goose codebase
(<https://github.com/aaif-goose/goose>). It is not affiliated with or endorsed by
Block, Inc. or the Agentic AI Foundation. Upstream protocol identifiers are kept
for compatibility; see `NOTICE` for attribution.

## License

Apache-2.0. See `LICENSE` and `NOTICE`.
