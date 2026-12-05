# Configuration

Hatboo reads layered configuration: environment variables override the
per-user `config.yaml`, which overrides the system file. Project-local files
and `.env` are also picked up when present.

## Environment

The canonical prefix is `HATBOO_`. Every legacy `GOOSE_` variable keeps working
as a fallback (they are mirrored at startup).

| Variable | Purpose |
| --- | --- |
| `HATBOO_PROVIDER` / `HATBOO_MODEL` | Active provider and model. |
| `HATBOO_MODE` | Tool-approval mode: `auto`, `approve`, `smart_approve`, `chat`. |
| `HATBOO_DISABLE_KEYRING` | Store secrets in the encrypted file instead of the OS keyring. |
| `HATBOO_PATH_ROOT` | Redirect config/data/state to one absolute directory. |
| `HATBOO_TELEMETRY_OFF` | Force telemetry off (it is already off by default). |
| `HATBOO_RECIPE_PATH` | Extra recipe directories, separated by `;` (Windows) or `:`. |
| `HATBOO_ODD` / `HATBOO_ODD_DIR` | Disable ODD injection / change its document directory. |

Provider API keys are read from their usual names (`OPENAI_API_KEY`,
`ANTHROPIC_API_KEY`, `OPENROUTER_API_KEY`, ...).

## Files

| Platform | Location |
| --- | --- |
| Linux / BSD | `~/.config/hatboo/config.yaml` |
| macOS | `~/Library/Application Support/Hatboo.hatboo.hatboo/config.yaml` |
| Windows | `%APPDATA%\Hatboo\hatboo\config\config.yaml` |

- Secrets live in the OS keyring (service `hatboo`) or, when disabled, in the
  encrypted `secrets.yaml` next to the config.
- System-wide config: `/etc/hatboo/config.yaml` or `%PROGRAMDATA%\hatboo\config.yaml`.
- Persisted keys migrate from `GOOSE_*` to `HATBOO_*` on read and write.

## Project files

- `.hatboo/` holds project data (memories, skills, agents); `.goose/` is read as
  a legacy fallback.
- `.hatboohints` (or `AGENTS.md`) contains project instructions; `.goosehints`
  is still read.
- `.config/hatboo/settings.json` configures plugins per project;
  `.config/goose/settings.json` is merged as legacy.

## Migration

On first launch Hatboo copies the legacy Goose config and data directories into
the Hatboo locations without overwriting anything. Set `HATBOO_PATH_ROOT` to skip
that and control the location yourself.

## Privacy

`hatboo doctor --privacy` lists the endpoints a configuration can reach. There
is no telemetry endpoint compiled in and no background update check.
