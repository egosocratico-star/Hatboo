# Providers and models

Hatboo has two kinds of providers:

- **Built-in provider implementations** in `oi-kit-providers`: Anthropic, OpenAI,
  OpenAI-compatible hosts, Gemini, OpenRouter, Ollama, AWS Bedrock, Databricks,
  Hugging Face, Tetrate, Snowflake, Z.AI and more. `hatboo configure` lists
  everything the model catalog knows about.
- **ACP providers**: external agent CLIs driven over the Agent Client Protocol
  (for example Claude Code, Codex, Copilot). They appear in the same setup
  catalog with their own install and auth checks.

## Local inference

- `ollama` talks to a running Ollama server.
- `local-inference` loads GGUF models through llama.cpp/Candle, with optional
  CUDA, Vulkan or MLX backends. Use `hatboo local-models` to search, download and
  delete models.

## Choosing a model

```powershell
hatboo configure                 # interactive
hatboo session --model <name>     # per run
/model --provider <p> <model>     # inside a session
```

Configuration resolves in this order: environment (`HATBOO_PROVIDER`,
`HATBOO_MODEL`), the session's own settings, then `config.yaml`.

## API keys

Keys are read from the provider's usual environment variable
(`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`,
`OPENROUTER_API_KEY`, ...) or stored as secrets by `hatboo configure`.

Secrets live in the OS keyring (service `hatboo`) or, with
`HATBOO_DISABLE_KEYRING=1`, in the encrypted `secrets.yaml` beside the config.

## Tuning

Common knobs (all `HATBOO_*`, with legacy `GOOSE_*` fallbacks):
`HATBOO_MAX_TOKENS`, `HATBOO_TEMPERATURE`, `HATBOO_CONTEXT_LIMIT`,
`HATBOO_THINKING_EFFORT`, `HATBOO_TOOLSHIM`. See [Configuration](CONFIGURATION.md).
