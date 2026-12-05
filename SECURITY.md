# Security Policy

## Supported versions

Only the latest release receives security fixes. Check the Releases page for the
current version.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Report it privately:

1. Open a private security advisory on the GitHub repository
   (Security -> Advisories -> New draft security advisory), or
2. Contact the maintainers directly through GitHub.

Include the affected version, the platform, reproduction steps and the impact you
observed. We aim to acknowledge reports within a few days.

## Scope

Hatboo is a local-first agent that runs tools on your machine:

- The agent binary and the bundled MCP servers.
- The credential storage (system keyring, or the encrypted secrets file when the
  keyring is disabled).
- The roaming transport in `hatboo-roaming`.
- The ACP server and its HTTP/stdio transports.

## Privacy

Hatboo ships with no telemetry endpoint configured (`TELEMETRY_ENDPOINT = None`),
does not check for updates in the background, and only contacts a provider when a
session actually uses it. `hatboo doctor --privacy` lists the endpoints a
configuration can reach.
