# Quickstart

## 1. Install or build

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/egosocratico-star/Hatboo/main/scripts/install.ps1 | iex
```

Linux and macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/egosocratico-star/Hatboo/main/install.sh | sh
```

Or build from source:

```powershell
cargo build --release -p hatboo-cli --bin hatboo
```

The binary is `target\release\hatboo.exe` on Windows and
`target/release/hatboo` elsewhere.

## 2. Configure a provider

```powershell
hatboo configure
```

The wizard picks a provider, stores its API key (in the OS keyring by default)
and chooses a model. Every setting can also come from the environment:

```powershell
$env:HATBOO_PROVIDER = "anthropic"
$env:HATBOO_MODEL = "claude-sonnet"
$env:ANTHROPIC_API_KEY = "..."
```

## 3. Check privacy

```powershell
hatboo doctor --privacy
```

This lists the network endpoints a configuration can reach. There is no
telemetry endpoint compiled in and no background update check.

## 4. Start a session

```powershell
cd C:\path\to\project
hatboo session
```

Useful in-session commands:

| Command | Effect |
| --- | --- |
| `/ask <question>` | Read-only Q&A mode |
| `/plan <task>` | Planning mode |
| `/model` | Switch model for this session |
| `/mode` | Change the tool-approval mode |
| `/compact` | Summarize the history to save context |
| `/status` | Show provider, model and mode |
| `/help` | All commands |

## 5. One-shot use

```powershell
hatboo run "summarize the README"
```

## 6. Update

```powershell
hatboo update --check
hatboo update
```

Updates download the asset for your platform from GitHub Releases and verify
its SHA-256 checksum before replacing the binary.
