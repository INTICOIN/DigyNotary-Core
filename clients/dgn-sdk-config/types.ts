import networksJson from "./networks.json";

export type DigyNotaryNetworkName = "mainnet" | "testnet";

export interface NativeCurrency {
  name: string;
  symbol: "DGN";
  decimals: 8;
}

export interface Eip7212Config {
  enabled: true;
  activationBlock: 0;
}

export interface GenesisAddresses {
  dexLiquidity: `0x${string}`;
  coreDevelopment: `0x${string}`;
  ecosystemTreasury: `0x${string}`;
}

export interface DigyNotaryNetwork {
  name: string;
  chainId: 77440 | 77441;
  nativeCurrency: NativeCurrency;
  hybridTxType: "0x04";
  eip7212: Eip7212Config;
  genesisAddresses: GenesisAddresses;
  burnRecycleVault: `0x${string}`;
}

export interface DigyNotaryNetworks {
  networks: Record<DigyNotaryNetworkName, DigyNotaryNetwork>;
}

export const DIGY_NOTARY_NETWORKS =
  networksJson as DigyNotaryNetworks;
