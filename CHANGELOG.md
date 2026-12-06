# Changelog

## Unreleased

### Changed

- Easier installation: the Windows installer adds its directory to the user PATH and
  both installers detect a conflicting `hatboo` command. `install.sh` now supports
  Git Bash/MSYS/Cygwin and more extraction fallbacks.
- The installers are attached to every release, so they can be run straight from
  `releases/latest/download`.

### Added

- Six built-in skills adapted from Hatboo Shell: work-unit-commits, chained-pr,
  skill-creator, comment-writer, cognitive-doc-design and tui-design.
- A shared sensitive-path policy (`hatboo::security::sensitive_paths`): the
  permission judge never auto-approves reads of SSH keys, credentials, secrets
  directories, env files or key material.

### Security

- Secret scanning with push protection and Dependabot security updates are enabled on the
  repository, with branch and release-tag protection rules.
- CodeQL analyzes the Rust workspace, and releases publish SLSA build provenance attestations.
- CI fails if `hatboo-cli` line coverage drops below 40%.

### Fixed

- Provider probing in `hatboo doctor` gives up after 30 seconds instead of hanging.

## 0.2.3

### Infrastructure

- Every platform also publishes a `-lean` zip (smaller feature set) with its checksum and
  Sigstore signature.
- CLI coverage baseline: 44.92% of lines, 48.21% of functions after the new session/output
  tests.

## 0.2.2

### Infrastructure

- Added cargo-fuzz targets for recipe parsing, session imports and roaming card decoding, run as
  a short smoke test in CI.
- CI measures `hatboo-cli` coverage with cargo-llvm-cov and uploads the lcov report.
- Seven new session tests (35 total in `session::tests`).
- `scripts/benchmark.ps1` measures startup, help and completion latency without extra dependencies.
- The model catalog is loaded only for commands that use it. Parsing the 6.7 MB cached
  catalog cost ~280 ms of every startup; `--version`/`--help`/tooling no longer pay it
  (debug binary measured: 1607 ms -> 68 ms).
- The documentation site covers the CLI, sessions, providers, MCP, recipes, ACP, roaming, ODD,
  observability, security, Docker, troubleshooting and development.
- Attempted to remove `/FORCE:MULTIPLE`: excluding the legacy msvcrt library works in debug, but
  the Windows release link needs `__CxxFrameHandler3`, which only the dynamic msvcrt provides in
  release. The flag stays until the offending native dependency is built against the UCRT.
- Added a `Dockerfile` (lean feature set) and an OpenSSF Scorecard workflow.
- More session/output tests.
- The full `hatboo` library suite now passes on Windows (2171 tests): portable test
  commands, no mixed path separators, no CRLF-sensitive assertions and no optional-feature
  assumptions.
- The fuzz CI job runs under the nightly toolchain explicitly.
- `hatboo update` and the install scripts no longer require a GitHub token now that the
  releases are public (a token is still honored to raise the API rate limit).
- Third-party notices document the LGPL component reached through `bat`.
- Release assets are signed with Sigstore (cosign, keyless) and `hatboo update` verifies the
  signature against the release workflow identity before installing. Releases without a bundle
  still install after the checksum check.
## 0.2.1

### Fixed

- Linux and macOS builds compile again: missing imports in Unix-only code paths
  (`OnceLock` in `hatboo-mcp`, `home_dir` in the CLI, permission-test types).
- Hooks on Windows work under Git Bash: `PLUGIN_ROOT` is passed with forward slashes because the
  hook command runs through `sh`. Without a POSIX shell the error is now actionable.
- Hook tests no longer depend on `touch` and use shell-safe marker paths.
- The summarize unit test now exercises the absolute-path rejection on Windows too.
- Roaming connection cards are emitted as `hatboo+roam://`; cards saved with the old
  `goose+roam://` scheme still decode.

### Security

- `hatboo update` verifies the published SHA-256 checksum of the downloaded asset before
  installing it (and warns when a release has no sidecar).

### Infrastructure

- Every workspace crate is aligned on 0.2.1; the product crates are marked `publish = false`.
- `deny.toml` now covers licenses, bans and sources, and CI runs the full `cargo deny check`.
- Added `install.sh`, an mdBook documentation site under `docs/` (architecture, configuration,
  ACP compatibility), and shell completions plus man pages as release assets.
- CI validates Linux and macOS, enforces `deny.toml` with cargo-deny and runs the MCP tests.
- Release verifies the tag matches the workspace version, builds with `--locked` and publishes
  SHA-256 checksums.
- Added `SECURITY.md`, `CONTRIBUTING.md`, `NOTICE`, issue templates and Dependabot config.

## 0.2.0

### Branding

- `HATBOO_*` is now the canonical environment prefix. Every `GOOSE_*` variable keeps working as a
  deprecated fallback.
- Persisted config keys migrate from `GOOSE_*` to `HATBOO_*` on read and write.
- Data, memory, skills, and agent directories use Hatboo paths and migrate legacy Goose data on
  first launch.
- The built-in skill is now `hatboo-doc-guide`; the MCP memory server identifies as
  `hatboo-memory`.
- Project instructions load from `.hatboohints` (canonical) or `.goosehints` (legacy).
- UI text in `configure`, `doctor`, and error messages no longer says "goose".
- The `GooseApp` app type is now `HatbooApp` (`urn:hatboo.ai:schema`).

### Distribution

- Release workflow builds Windows x86_64, Linux x86_64/aarch64, macOS x86_64, and macOS
  aarch64.
- Updater expects `.zip` assets on every platform.

### Internal

- Added `config::env_compat` with `HATBOO_*`-first lookup and `GOOSE_*` promotion.
- Added legacy directory migration for config, data, and memory.
- Renamed the keyring service to `hatboo` with a read fallback to `goose`.

## 0.1.1

- Real in-place self-update and automated release workflow.
- Organic-Driven Development protocol.

## 0.1.0

- First public Hatboo release: Goose CLI rebrand, desktop UI removed, telemetry and forced updates
  disabled.
