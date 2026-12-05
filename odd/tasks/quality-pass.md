# Quality pass: correctness, CI and repository organization

## Specs
- S1: No reference to the old repository layout remains in repository metadata: `.gitattributes` points at `crates/hatboo/src/agents/snapshots/*.snap`, and `deny.toml` comments talk about Hatboo, not Goose.
- S2: CI validates the workspace on Linux and macOS too, not only Windows, because the release publishes binaries for five platforms.
- S3: CI enforces the dependency policy in `deny.toml` (`cargo deny check`) and runs the `hatboo-mcp` unit tests.
- S4: The release workflow refuses to publish when the pushed tag does not match the workspace version, builds with `--locked`, and publishes a SHA-256 checksum next to each asset.
- S5: The repository documents security reporting (`SECURITY.md`), contribution workflow (`CONTRIBUTING.md`) and upstream attribution (`NOTICE` + README provenance section) as an independent product built on the Apache-2.0 Goose codebase.
- S6: On Windows without a POSIX shell, running a hook reports an actionable error naming `sh` and how to provide it, instead of a bare "file not found".
- S7: `summarize::tests::test_collect_files_rejects_absolute_paths` uses an absolute path for the running platform, so it actually exercises the rejection branch on Windows.

## Tasks
- T1 (S1): hecho.
- T2 (S2, S3): hecho — job Windows (fmt, clippy, check, tests CLI y MCP), matriz Linux/macOS para `cargo check --workspace --all-targets` y job de `cargo deny check advisories`.
- T3 (S4): hecho — `verify-version` compara el tag con la versión de `hatboo-cli`; builds con `--locked`; cada asset publica su `.sha256`.
- T4 (S5): hecho — `SECURITY.md`, `CONTRIBUTING.md`, `NOTICE`, sección de procedencia en README, plantillas de issue/PR, Dependabot, guía `lean` corregida y sección Unreleased en CHANGELOG.
- T5 (S6): hecho — `ensure_hook_shell()` en `hooks::mod`.
- T6 (S7): hecho — test pasa en Windows.
- T7: hecho — `cargo fmt --all` (0), `cargo check -p hatboo --all-targets` (0), test de summarize (1 passed).

## Log
- L1: «dime que se puede mejorar y que errores bug y otras cosas se peden mejorar y reparar y puedes hacer una mejor organisacion y correciones y mejoras todo»
- L2: La base Goose se conserva: no se reescribe el motor ni el comportamiento; la mejora se limita a organización, CI, documentación y correcciones de bajo riesgo.
