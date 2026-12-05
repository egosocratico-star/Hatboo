# Docker

Hatboo can run as a container for headless or ACP-server use.

## Build

```bash
docker build -t hatboo .
```

The image builds the `lean` feature set plus `acp-http` (no local inference,
voice or bundled MCP servers) to keep the build and image small.

## Run

```bash
# Interactive CLI, keeping configuration between runs
docker run --rm -it \
  -v hatboo-config:/home/hatboo/.config/hatboo \
  -v "$PWD:/workspace" -w /workspace \
  hatboo

# ACP over HTTP, exposed on the host
docker run --rm -p 3284:3284 hatboo serve --host 0.0.0.0 --port 3284
```

Pass provider keys as environment variables (`-e ANTHROPIC_API_KEY`, ...) or
mount a configuration directory.

## Notes

- The keyring is disabled inside the image (`HATBOO_DISABLE_KEYRING=1`) because
  containers have no secret service; secrets go to the encrypted file in the
  mounted config volume.
- Mount the repository you want the agent to work on and set it as the working
  directory.
- To run extensions inside an existing container, the CLI also offers
  `--container <id>`.
