# Crypto Relic — a guardrailed AI agent with identity accountability on Concordium

**Encode Club · Concordium Trusted Agents Hackathon** · Built and live on **Concordium testnet**

AI agents already act for people — fetching, paying, transacting — but when an agent does
something, there is usually no durable, attributable record of *what* it did or *which verified
human* stands behind it. Crypto Relic closes that gap with Concordium's identity layer.

## What is live on testnet

| Piece | Where |
|---|---|
| Agent registration (CIS-8004 Agent Registry `<12802, 0>`) | token **2126**, status **Active** |
| Agent page (CCDExplorer) | https://ccdexplorer.io/testnet/token/12802/0/4a08000000000000 |
| Registry contract | https://ccdexplorer.io/testnet/contract/12802/0 |
| Accountable owner account | https://ccdexplorer.io/testnet/account/3yHXQRfzYZ3X3h9CwbHmsUMK2v7LzoEktuzJLE3XXeyiFDuvno |
| Registration transaction | https://ccdexplorer.io/testnet/transaction/4a7c21481d5922c60cce91d5aab97cb4502781c234e00cc8fbd790f767a4dab3 |
| Agent Card | [`agent-card.json`](agent-card.json), served at the on-chain URI; SHA-256 pinned on-chain |
| Verified by Concordium badge | token address `JyP9VMojko9V8WRnfKAh8` — **badge_valid: true, all 15 checks pass** (verified with Concordium's own registry tooling) |

## How identity accountability works

1. **Registered agent identity.** The agent is registered in the Concordium **Agent Registry
   (CIS-8004)**. Its Agent Card names its accountable owner — a Concordium account, which by
   protocol design is bound to a verified identity holder. The agent's actions therefore have a
   lawful route back to a real, accountable person, without putting any personal data on-chain.
2. **Guarded execution.** The gateway ([`client/gateway.mjs`](client/gateway.mjs)) wraps the
   agent's tools. Before *any* tool runs, it checks the agent's on-chain registration: the agent
   must be `Active` and owned by the accountable account. If the registration were revoked, the
   gateway refuses to run anything.
3. **On-chain audit trail.** After each tool call, the gateway anchors a hash-chained record of
   the action — sequence number, tool name, SHA-256 of the action + result, the *previous*
   action's hash, timestamp — as metadata on the agent's own registry token
   (CIS-8004 `setMetadata`, keys `audit:1`, `audit:2`, …). The full records live in
   [`client/audit-log.jsonl`](client/audit-log.jsonl); recomputing `sha256(record)` reproduces
   the on-chain value exactly, so the trail is tamper-evident and attributable. This is the
   record-keeping layer the EU AI Act (Article 12) expects for high-risk AI systems.

### Demo run (real, 9 Dec 2026)

| # | Tool call | Anchor transaction |
|---|---|---|
| 1 | `web.fetch https://example.com` → HTTP 200 | [1fc050bf…](https://ccdexplorer.io/testnet/transaction/1fc050bf618b37678284fa490d7bda873a85ea68683cf58ce9ba33d27901cd2b) |
| 2 | `concordium.network_status` (testnet) | [5f1eff7a…](https://ccdexplorer.io/testnet/transaction/5f1eff7a50ceafc26222207b8117e8b7d0f53595c6c2037aa4868d4a2ef4a75f) |
| 3 | `wallet.balance` → 19,695.90 test CCD | [d50a1062…](https://ccdexplorer.io/testnet/transaction/d50a1062fb33aa78a5d3a3fd58b23a3c4f4901e6d9f30dbb8a97bd10a9534a09) |

Read-back verification in the same run: all three on-chain hashes matched the local records.

> **Implementation note (found on-chain, kept honest):** the CIS-8004 registry rejects metadata
> values that are not valid UTF-8 text (`InvalidMetadata`, -7208) — raw binary hashes are
> refused. The gateway therefore anchors each action hash as hex *text*. The dedicated Rust
> audit-log contract in [`contract/`](contract/) implements the same logbook as a standalone
> contract (the production-path design); on testnet the trail is anchored through the registry's
> own metadata store, as described above.

## Run the demo

Prerequisites: Node 20+, `concordium-client` (v10) with the owner account imported, a route to a
testnet node (the demo setup used a local gRPC forwarder to `grpc.testnet.concordium.com:20000`),
and the Concordium Agent Registry MCP helper (`client/mcp.mjs`, talks to
`agent-registry-mcp.concordium.com`).

```bash
cd client
npm install
node gateway.mjs
```

The gateway prints the guard check, each tool call, its anchor transaction with a CCDExplorer
link, and the read-back verification.

## Path to production

1. **Mainnet deployment:** register the production agent in the mainnet Agent Registry and deploy
   the dedicated `agent-action-log` contract on mainnet; the gateway is chain-agnostic apart from
   endpoints and the registry address.
2. **Verified by Concordium badge at scale:** the badge already validates on testnet; on mainnet
   it lets counterparties and services on 200+ chains check — over MCP/A2A — that a verified
   human stands behind the agent before dealing with it.
3. **Gateway hardening:** ship the gateway as a hosted MCP server any agent framework can plug
   into; add policy rules (allowlists, spend caps) enforced *before* a call executes, and
   x402/sponsored transactions so agent payments ride the same accountability trail.
4. **Compliance packaging:** exportable, timestamped audit reports per agent for EU AI Act
   Article 12 record-keeping, aimed at teams deploying agents in regulated workflows.
5. **Users & runway:** agent builders and agent marketplaces that need accountable agents;
   monetisation via the hosted gateway and compliance exports, with the 75M CCD Grants Program
   as the runway.

## Layout

- `agent-card.json` — the registered Agent Card (byte-exact copy of the hosted file).
- `client/gateway.mjs` — the guarded tool-call gateway (the demo).
- `client/mcp.mjs` — minimal client for the Concordium Agent Registry MCP server.
- `client/audit-log.jsonl` — full action records from the demo run (hashes match on-chain).
- `contract/` — `agent-action-log`, the standalone Rust audit-log contract (production path).

MIT licensed.
