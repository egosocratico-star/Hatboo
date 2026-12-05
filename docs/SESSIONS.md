# Sessions

A session is one conversation with the agent, persisted so it can be resumed,
exported and inspected.

## Lifecycle

```powershell
hatboo session                     # new interactive session
hatboo session --resume            # resume the last session (or --name/--session-id)
hatboo session --resume --fork     # fork: copy the history into a new session
hatboo session --resume --history  # show previous messages
hatboo session --name my-task      # named session
hatboo session list                # all sessions
hatboo session rename <id> <name>
hatboo session remove <id>
hatboo session export <id> --format markdown|json|yaml|html
hatboo session import <file>       # JSON, or Claude Code / Codex / Pi .jsonl
hatboo session diagnostics <id>
```

## Storage

Sessions live under the Hatboo data directory (see [Configuration](CONFIGURATION.md)).
Each session stores its messages, working directory, model configuration and
mode. Legacy Goose sessions are copied on first launch.

## Context management

Long conversations are compacted automatically near the model's context limit,
or manually with `/compact`. The summary replaces the older history while the
session file keeps everything. `HATBOO_AUTO_COMPACT_THRESHOLD` tunes when
compaction triggers.

## Modes

`/ask` is read-only Q&A, `/plan` plans without executing, and the default mode
executes tools. The approval mode (`auto`, `approve`, `smart_approve`, `chat`)
controls whether tool calls need confirmation.
