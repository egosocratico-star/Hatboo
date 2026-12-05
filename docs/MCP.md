# MCP extensions and tools

Hatboo speaks the Model Context Protocol (MCP). Extensions can be local
stdio processes, streamable HTTP servers, SSE servers or built-ins.

## Managing extensions

```powershell
hatboo configure                  # interactive extension setup
hatboo mcp list                   # configured servers
hatboo mcp add ...                # add a server
hatboo mcp remove <name>
hatboo mcp call-tool <server> <tool> --arguments '{"key":"value"}'
```

Inside a session: `/extension list`, `/extension enable <name>`,
`/extension disable <name>`, `/builtin <name>`.

## Bundled servers

`hatboo-mcp` ships in-process servers: memory (`hatboo-memory`), tutorials
(`hatboo-tutorial`), computer controller and autovisualiser.

## Project configuration

Extensions can also be declared in `extensions.yaml` or in `config.yaml`.
Plugin-discovered MCP servers read `mcp.json` from the plugin root.

## Security

- `HATBOO_ALLOWLIST` (legacy `GOOSE_ALLOWLIST`): restrict which extension
  sources may be installed.
- Tool calls respect the session approval mode; read-only tools are classified
  by the permission inspector.
- Tool arguments and outputs are sanitized before rendering (terminal escape
  sequences, bidi controls, Unicode tag characters).
