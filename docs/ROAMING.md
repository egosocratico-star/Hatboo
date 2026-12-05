# Roaming between machines

`hatboo roam` exposes this agent to another machine over [iroh](https://iroh.computer),
with no open ports or VPN. Each node has a persistent ed25519 identity and a
shareable connection card.

## Pairing

```powershell
hatboo roam id                    # print this machine's card (alias: card)
hatboo roam pair                  # guided pairing with another machine
hatboo roam peers add <card> [name]
hatboo roam peers accept <peer|card> [name]
hatboo roam peers list
hatboo roam peers rename <from> <to>
hatboo roam peers remove <name>
hatboo roam peers revoke <peer|card|id>
```

Cards are non-secret: they carry the public key and relay URLs. Access exists
only after the host accepts the peer's key, and revocation takes effect without
restarting a running share.

## Driving a remote agent

```powershell
hatboo roam share [--cwd <dir>]      # host: serve to accepted peers
hatboo roam connect <peer>          # quick interactive REPL
hatboo roam delegate <peer> "task"  # one-shot
hatboo roam bridge <peer>           # expose the remote as a local ACP endpoint
hatboo roam connections             # who connected
```

Cards are emitted as `hatboo+roam://...`; cards saved with the old
`goose+roam://` scheme still decode. The ACP ALPN stays `goose-acp/1` for
compatibility.

The roaming feature is optional: `cargo build -p hatboo-cli --features roaming`.
