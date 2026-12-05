# Hatboo documentation

Hatboo is a private, local-first AI coding agent and autonomous agent CLI
written in Rust. It is an independent project built on the Apache-2.0 Goose
codebase, with its own brand, paths, configuration and release pipeline.

Start with [Quickstart](QUICKSTART.md), then:

- [CLI overview](CLI.md) - commands for sessions, configuration, MCP, recipes, automation.
- [Sessions](SESSIONS.md) - resume, fork, export, import, compact.
- [Providers and models](PROVIDERS.md) - built-in, ACP and local inference.
- [MCP extensions and tools](MCP.md) - extensions, bundled servers, allowlist.
- [Recipes](RECIPES.md) - reusable YAML workflows.
- [ACP](ACP.md) and [Roaming](ROAMING.md) - drive Hatboo from other apps or machines.
- [ODD](ODD.md) - Hatboo's own development protocol.
- [Observability](OBSERVABILITY.md), [Configuration](CONFIGURATION.md), [Security](SECURITY.md), [Docker](DOCKER.md), [Troubleshooting](TROUBLESHOOTING.md).
- [Architecture](ARCHITECTURE.md), [Development](DEVELOPMENT.md), [ACP compatibility](PROTOCOL.md).

Build this documentation locally with [mdBook](https://rust-lang.github.io/mdBook/):

```sh
mdbook serve docs
```
