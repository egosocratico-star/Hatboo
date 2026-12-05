# ACP and the agent protocol

Hatboo implements the [Agent Client Protocol](https://agentclientprotocol.com)
(ACP), so editors and other hosts can drive the agent over stdio or HTTP.

## Running it

```powershell
hatboo acp                # ACP over stdio
hatboo serve              # ACP over HTTP (with --port/--host options)
```

Point any ACP client at the command. Zed, for example, can launch
`hatboo acp` as an external agent.

## What the protocol exposes

- Sessions: create, load, list, fork, delete.
- Prompts and streaming updates (text, thinking, tool calls, usage).
- Permissions: tool confirmations and elicitation requests.
- Custom `_goose/*` requests for Hatboo-specific features (extensions, apps,
  prompts, scheduling, diagnostics...).

The `_goose/*` names and the `_meta.goose` field are kept for compatibility
with existing clients; see [ACP compatibility](PROTOCOL.md). The initialize
response identifies the agent as `hatboo`.

## Authentication

ACP hosts can authenticate through the provider's own method
(`hatboo-provider`), which runs `hatboo configure`, or through OAuth for
remote MCP servers used by the session.
