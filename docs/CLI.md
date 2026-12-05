# CLI overview

`hatboo --help` lists every command; `hatboo <command> --help` documents its
options.

## Sessions and runs

| Command | Purpose |
| --- | --- |
| `hatboo` / `hatboo session` | Interactive session (resume, name, debug, max turns...). |
| `hatboo run "<prompt>"` | One-shot, non-interactive run. |
| `hatboo session list / remove / export / import / rename / diagnostics` | Manage saved sessions. |

Both `session` and `run` accept `--max-turns`, `--max-tool-repetitions`,
`--debug` and `--container <id>` to run extensions inside a Docker container.

## Configuration

| Command | Purpose |
| --- | --- |
| `hatboo configure` | Interactive provider, model, mode and extension setup. |
| `hatboo info` | Show the resolved configuration. |
| `hatboo doctor [--privacy]` | Diagnose the installation; `--privacy` audits endpoints. |

## Extensions and tools

| Command | Purpose |
| --- | --- |
| `hatboo mcp` | Manage MCP servers (add, list, remove, call tools). |
| `hatboo plugin` | Install and update plugins. |
| `hatboo mcp-probe` | Probe an MCP server's OAuth flow. |
| `hatboo skills` | List skills available to the agent. |
| `hatboo local-models` | Search, download and delete local models. |

## Recipes

`hatboo recipe` validates, lists, prints, deeplinks and opens recipes.

## Automation

| Command | Purpose |
| --- | --- |
| `hatboo schedule` | Add, list, remove and run scheduled jobs. |
| `hatboo gateway` | Status, start, stop and pair messaging gateways. |
| `hatboo serve` / `hatboo acp` | Expose the agent over ACP (stdio or HTTP). |
| `hatboo roam` | Peer-to-peer roaming between machines. |
| `hatboo term` | Terminal integration shell hooks. |

## Housekeeping

| Command | Purpose |
| --- | --- |
| `hatboo update` | Update from GitHub Releases (`--check` to only report). |
| `hatboo completion <shell>` | Print a completion script (bash, zsh, fish, powershell, nu). |
| `hatboo odd` | Organic-Driven Development documents. |
