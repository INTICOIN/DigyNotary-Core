// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

import {Script} from "forge-std/Script.sol";
import {DGNSuperNodes} from "../src/DGNSuperNodes.sol";
import {DGNVaultStorage} from "../src/DGNVaultStorage.sol";
import {DGNGenesisVaults} from "../src/DGNGenesisVaults.sol";
import {DGNFactoryV2} from "../src/dex/DGNFactoryV2.sol";
import {DGNL3BridgeReceiver} from "../src/bridge/DGNL3BridgeReceiver.sol";

contract DeployDigyNotaryScript is Script {
    error UnsupportedChainId(uint256 chainId);

    function run() external {
        uint256 chainId = vm.envOr("CHAIN_ID", uint256(77441));
        if (chainId != 77440 && chainId != 77441) revert UnsupportedChainId(chainId);

        address dgnToken = vm.envOr("DGN_TOKEN", address(0xD16));
        address usdtEToken = vm.envOr("USDT_E_TOKEN", address(0xE5D));
        address governance = vm.envOr("GOVERNANCE", address(0x1000));
        address liquidityOwner = vm.envOr("LIQUIDITY_OWNER", address(0x2000));
        address admin = vm.envOr("ADMIN", address(0x3000));
        address sequencer = vm.envOr("SEQUENCER", address(0x4000));

        address liquidityAddress;
        address coreAddress;
        address treasuryAddress;

        if (chainId == 77440) {
            liquidityAddress = address(0x318E8290F28E1F23a549F8befC41cA1822D35fd3);
            coreAddress = address(0x370333D1564391AA5A23bF181490951F0b410E98);
            treasuryAddress = address(0x9FbF3436906bA6254e53b920fb1dEE376E07ED67);
        } else {
            liquidityAddress = address(0x4C3076166eAe46752A0a473609d06078a7caDDCD);
            coreAddress = address(0x90407D58b35e13A2FC4c1ba78f9016C48355BbD9);
            treasuryAddress = address(0x256F526333d4D95d8247a91E6Cd902D91711e4A7);
        }

        vm.startBroadcast();
        DGNSuperNodes supernodes = new DGNSuperNodes();
        DGNVaultStorage vaultStorage = new DGNVaultStorage();

        address[] memory liquidityOwners = new address[](1);
        liquidityOwners[0] = liquidityOwner;
        DGNGenesisVaults genesisVaults = new DGNGenesisVaults(
            liquidityAddress,
            coreAddress,
            treasuryAddress,
            governance,
            liquidityOwners,
            1
        );

        DGNFactoryV2 factory = new DGNFactoryV2(dgnToken, usdtEToken);
        DGNL3BridgeReceiver bridge =
            new DGNL3BridgeReceiver(admin, sequencer, usdtEToken);
        vm.stopBroadcast();

        vm.createDir("../deployments", true);
        string memory objectKey = "deployment";
        vm.serializeUint(objectKey, "chainId", chainId);
        vm.serializeString(objectKey, "network", chainId == 77440 ? "mainnet" : "testnet");
        vm.serializeAddress(objectKey, "DGNSuperNodes", address(supernodes));
        vm.serializeAddress(objectKey, "DGNVaultStorage", address(vaultStorage));
        vm.serializeAddress(objectKey, "DGNGenesisVaults", address(genesisVaults));
        vm.serializeAddress(objectKey, "DGNFactoryV2", address(factory));
        vm.serializeAddress(objectKey, "DGNL3BridgeReceiver", address(bridge));
        vm.serializeAddress(objectKey, "dgnToken", dgnToken);
        vm.serializeAddress(objectKey, "usdtEToken", usdtEToken);
        vm.serializeAddress(objectKey, "liquidityAddress", liquidityAddress);
        vm.serializeAddress(objectKey, "coreAddress", coreAddress);
        string memory object =
            vm.serializeAddress(objectKey, "treasuryAddress", treasuryAddress);

        vm.writeJson(object, string.concat("../deployments/", vm.toString(chainId), ".json"));
    }
}
