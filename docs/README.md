# Hatboo documentation

Hatboo is a private, local-first AI coding agent and autonomous agent CLI
written in Rust. It is an independent project built on the Apache-2.0 Goose
codebase, with its own brand, paths, configuration and release pipeline.

- [Architecture](ARCHITECTURE.md) - the workspace crates and how one turn flows.
- [Configuration](CONFIGURATION.md) - environment variables, files, project data.
- [ACP compatibility](PROTOCOL.md) - what stays `_goose/*` and what is Hatboo.

Build this documentation locally with [mdBook](https://rust-lang.github.io/mdBook/):

```sh
mdbook serve docs
```
