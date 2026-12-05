# ACP compatibility notes

Hatboo speaks the Agent Client Protocol (ACP) over stdio and HTTP, and exposes a
set of custom requests and notifications under the `_goose/*` namespace. Those
names - and the `_meta.goose` object they carry - are part of the wire protocol
that existing ACP clients already implement, so they are intentionally kept
even though the product is Hatboo.

## What is kept for compatibility

| Identifier | Where |
| --- | --- |
| `_goose/*` request and notification methods | ACP custom requests |
| `_meta.goose` / `goose_config:` candidate prefix | Session metadata and onboarding import |
| `GooseMode` / `GoosePlatform` | Rust type names in the public API |
| `goose-acp/1` ALPN | Roaming transport |
| `goose-*` model ids | Databricks provider catalog |

Renaming these would break clients, saved sessions and provider allowlists, so
they are treated as protocol, not branding.

## What is Hatboo

- The `initialize` response identifies the agent as `hatboo`.
- Authentication methods are `hatboo-provider`.
- Roaming connection cards use `hatboo+roam://`; legacy `goose+roam://` cards
  still decode.
- User-facing text, paths, environment variables and configuration are Hatboo.

## Adding a new custom request

1. Define the type in `crates/hatboo-acp-types` next to the related `_goose/*`
   requests so clients keep one import surface.
2. Implement the handler in `crates/hatboo/src/acp/server`.
3. Regenerate the schema with `cargo run -p hatboo --bin generate_acp_schema`.
4. Add a fixture in `crates/hatboo/tests` that exercises the request end to end.
