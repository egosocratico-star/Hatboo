# Security model

Hatboo is local-first: it runs on your machine and talks to the network only
through the providers and extensions you configure.

## Secrets

- The OS keyring (service `hatboo`) is the default store.
- With `HATBOO_DISABLE_KEYRING=1` (or when the keyring is unavailable), secrets
  go to an encrypted `secrets.yaml` with owner-only permissions (0600 on Unix).
- Keys can always be supplied through environment variables instead.
- Secrets saved by older builds in the legacy `goose` keyring service are
  read as a fallback, so nothing is orphaned after the rebrand.

## Tool permissions

Every session has an approval mode. In `approve` and `smart_approve`,
mutating tool calls require confirmation; a permission judge classifies
read-only operations. Permissions persist in `permission.yaml` and can be
managed per tool.

## Untrusted content

- Tool arguments and outputs are sanitized before rendering: terminal escape
  sequences, OSC 52 clipboard writes, bidi controls and Unicode tag characters.
- Prompt-injection scanning and egress inspection are available in
  `hatboo::security`.
- Instructions in fetched pages, files or tool output are data, never commands.

## Extensions

- The allowlist (`HATBOO_ALLOWLIST`) restricts extension sources.
- Extension environments are filtered through the keys their configuration
  declares, plus the minimal base the process needs.

## Updates

`hatboo update` downloads over authenticated GitHub Releases and verifies the
published SHA-256 checksum before replacing the binary. Signature verification
is on the roadmap.

## Reporting

See `SECURITY.md` in the repository root. Do not open a public issue for a
vulnerability.
