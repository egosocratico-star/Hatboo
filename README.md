# Hatboo

**Hatboo** is a private, local-first AI coding assistant and autonomous agent CLI built in Rust — designed so you can trust it with your private repositories, running on your own machine without third-party telemetry or forced updates.

## Why Hatboo
- **Private by default:** Zero telemetry (`TELEMETRY_ENDPOINT = None`) and zero upstream update checks (`UPDATE_ENDPOINT = None`). Verify anytime with `hatboo doctor --privacy`.
- **Adaptive modes:** Use `/ask` for read-only Q&A, `/plan` for step-by-step planning, or normal agent mode for full execution and verification.
- **Local & Cloud:** Works with local models (`ollama`, `local-inference` GGUF/Candle) as well as Anthropic, OpenAI, Gemini, OpenRouter, and AWS Bedrock.
- **Smart loop protection:** Automatically caps identical consecutive tool repetitions and adapts `max_turns` for modest local models.

## Build (Windows)

Requires Rust (`rust-toolchain.toml`), LLVM (`libclang.dll`), and NASM (`aws-lc-sys`):

```powershell
cargo build --release -p hatboo-cli --bin hatboo
```

The binary is output to `target\release\hatboo.exe` (or use `--profile lean` for `target\lean\hatboo.exe`).

## Quick Start

```powershell
# 1. Configure provider & model
hatboo configure

# 2. Audit privacy & endpoints
hatboo doctor --privacy

# 3. Start an interactive session in your project
cd C:\path\to\your\project
hatboo session
```

Inside a session:
- `/ask <question>` or `/ask` — Read-only Q&A mode (`[ask] >` prompt, requires approval for any mutation)
- `/plan <task>` or `/plan` — Step-by-step planning mode (`[plan] >` prompt)
- `/r` — Toggle full vs compact tool output
- `/status` — Show active provider, model, and CLI mode
- `/compact` — Summarize conversation history to save context
