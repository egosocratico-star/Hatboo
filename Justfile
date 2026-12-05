# Common development tasks. Install just: https://github.com/casey/just

# List the available tasks
default:
    @just --list

# Fast local gate: formatting, lints and compilation
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo check --workspace --all-targets

# Unit tests of the product crates
test:
    cargo test -p hatboo-cli --lib
    cargo test -p hatboo-mcp --lib

# Dependency policy (advisories, licenses, bans, sources)
deny:
    cargo deny check

# Unused direct dependencies
machete:
    cargo machete

# CLI coverage report
coverage:
    cargo llvm-cov -p hatboo-cli --lib

# Startup and completion latency
bench:
    pwsh scripts/benchmark.ps1

# Build the fuzz targets (needs nightly)
fuzz:
    cd fuzz && cargo fuzz build

# Documentation site
docs:
    mdbook serve docs

# Release build of the CLI
release:
    cargo build --release -p hatboo-cli --bin hatboo
