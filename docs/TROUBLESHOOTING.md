# Troubleshooting

## Windows

**Hooks fail with "sh was not found on PATH"**
Hook commands run through a POSIX shell by design. Install Git for Windows
(it ships `sh`) or run Hatboo inside WSL.

**Paths with spaces or backslashes**
`PLUGIN_ROOT` is passed with forward slashes to hooks. In PowerShell, quote
paths: `"C:\Program Files\..."`.

**Long builds**
Debug builds are large. Incremental compilation is disabled by default in the
workspace profile (set `CARGO_INCREMENTAL=1` to opt in), and
`CARGO_TARGET_DIR` can point the build elsewhere.

## Keyring

If secrets cannot be stored (headless machines, locked keyrings), set
`HATBOO_DISABLE_KEYRING=1` to use the encrypted file instead. On macOS, keychain
prompts can block automation; the same variable avoids them.

## Configuration

- Old Goose settings keep working: `GOOSE_*` variables, `.goose/` project
  directories, `.goosehints` and the Goose config directory are read as
  fallbacks.
- If a value seems ignored, check the precedence: environment first, then
  `config.yaml`. `hatboo info` prints the resolved configuration.
- `hatboo doctor` checks providers, paths and the installation;
  `hatboo doctor --privacy` lists network endpoints.

## Sessions

- Sessions can be listed, renamed, exported, imported and deleted with
  `hatboo session`.
- A huge conversation is compacted automatically; `/compact` does it on demand.

## Tests

```powershell
cargo test -p hatboo-cli --lib
cargo test -p hatboo-mcp --lib
```

The full `hatboo` library suite contains Unix-only fixtures; on Windows some
tests fail for environmental reasons (POSIX scripts, CRLF, permissions). Run it
on Linux for full coverage.

## Logs

Hatboo writes logs under its state directory. Set `RUST_LOG` (for example
`RUST_LOG=hatboo=debug`) for more detail on stderr.
