# Architecture

Hatboo is a Rust workspace: a product layer (`hatboo`, `hatboo-cli`, `hatboo-mcp`,
`hatboo-roaming`, `hatboo-acp-*`) on top of a reusable agent kit (`oi-kit-*`).

## Layers

```
hatboo-cli            CLI entry point: commands, interactive session, updater
  └─ hatboo           agent engine: ACP server, sessions, providers, tools, config
       ├─ hatboo-acp-types   _goose/* ACP request and notification types
       ├─ hatboo-mcp         bundled MCP servers (memory, tutorial, computer controller, autovisualiser)
       └─ oi-kit-*           provider, inference and agent-loop primitives
hatboo-roaming        peer-to-peer transport (iroh) that carries the ACP surface
```

## Crates

| Crate | Role |
| --- | --- |
| `hatboo-cli` | `hatboo` binary: subcommands, TUI session, `update`, ODD commands. |
| `hatboo` | Engine: ACP server/provider, state machine, sessions, config, providers, skills, security. |
| `hatboo-acp-types` | ACP wire types shared by server and clients. |
| `hatboo-acp-macros` | Procedural macros for those types. |
| `hatboo-mcp` | In-process MCP servers shipped with the product. |
| `hatboo-roaming` | iroh-based transport so remote ACP clients can drive the agent without open ports. |
| `oi-kit-agent` | Agent loop, MCP client, subprocess and steering primitives. |
| `oi-kit-providers` | Provider implementations (Anthropic, OpenAI, Gemini, OpenRouter, Ollama, local inference...). |
| `oi-kit-provider-types` | Canonical provider/model types, wire formats and the model registry. |
| `oi-kit-context-management` | Context window accounting and conversation compaction. |
| `oi-kit-local-inference` | GGUF/Candle inference and tiny-model prompt handling. |
| `oi-kit-download-manager` | Resumable model/asset downloads. |
| `oi-kit-bindings` | Python and Kotlin bindings for the kit. |
| `hatboo-test` / `hatboo-test-support` | MCP record/replay and shared test fixtures. |

## Data flow of one turn

1. `hatboo-cli` builds a session (provider, model, extensions, mode) and sends the
   user message to `hatboo`'s state machine.
2. The state machine asks `oi-kit-agent`/`oi-kit-providers` for an inference
   response, executing tool calls through the extension manager.
3. Tool results and assistant text stream back to the CLI (or ACP client) as
   events; the session is persisted by `SessionManager`.
4. Context management compacts the history when it approaches the model limit.

## Configuration and paths

- `HATBOO_*` environment variables are canonical; `GOOSE_*` remain legacy aliases.
- Config and data live under the Hatboo app strategy (`%APPDATA%\Hatboo\hatboo`,
  `~/.config/hatboo`, `~/Library/Application Support/Hatboo.hatboo.hatboo`).
- Per-project data lives in `.hatboo/`; `.goose/` is read as a legacy fallback.
- Protocol identifiers (`GooseMode`, `_goose/*` ACP methods, `goose_config:`) are
  intentionally unchanged for interoperability.

## Testing

Unit tests live beside the code (`#[cfg(test)]`); integration tests in each
crate's `tests/`. The `hatboo` suite has Unix-only fixtures that fail on Windows
for environmental reasons; run it on Linux for full coverage.
