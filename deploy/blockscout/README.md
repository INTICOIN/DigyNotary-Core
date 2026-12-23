# Blockscout configuration for DigyNotary

Blockscout must connect to a `digynotary-node` RPC endpoint. Copy `.env.example`
to `.env`, then select the desired network.

## Networks

- Mainnet: ChainID `77440`, RPC `http://127.0.0.1:8545`
- Testnet: ChainID `77441`, RPC `http://127.0.0.1:8545`

The example variables use the Testnet ChainID by default. Change
`CHAIN_ID` and `ETHEREUM_JSONRPC_VARIANT` only when the RPC endpoint targets
Mainnet.

The `digynotary-node` RPC must expose `eth`, `net`, `web3`, and `txpool`.

## Start

```bash
cp .env.example .env
docker compose up
```

The exact Blockscout compose/image setup is intentionally not included in this
Sprint 4 scaffold; this directory defines the network variables and RPC contract
for the integration.
