# Development

## Toolchain

Rust 1.99.0 (`rust-toolchain.toml`); the workspace declares Rust 1.95 as its
MSRV, validated in CI with the `lean` feature set. LLVM/libclang is needed by
bindgen, and Windows needs NASM for `aws-lc-sys` unless
`AWS_LC_SYS_PREBUILT_NASM=1`.

## Checks

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo check --workspace --all-targets
cargo test -p hatboo-cli --lib
```

Other useful gates:

```powershell
cargo deny check          # advisories, licenses, bans, sources (deny.toml)
cargo machete             # unused dependencies
cargo llvm-cov -p hatboo-cli --lib   # coverage
cargo fuzz build          # fuzz targets (fuzz/)
mdbook serve docs         # documentation site
```

## Layout

See [Architecture](ARCHITECTURE.md) for the crate map. Product crates are
`hatboo`, `hatboo-cli`, `hatboo-mcp`, `hatboo-roaming` and the `hatboo-acp-*`
pair; `oi-kit-*` is the reusable agent kit.

## Releasing

1. Bump `[workspace.package] version` in `Cargo.toml` and update
   `CHANGELOG.md`.
2. Commit and push.
3. Tag: `git tag -a vX.Y.Z -m "..." && git push origin vX.Y.Z`.
4. The Release workflow verifies the tag matches the version, builds five
   platforms with `--locked` and publishes zips plus SHA-256 checksums,
   completions and man pages.
