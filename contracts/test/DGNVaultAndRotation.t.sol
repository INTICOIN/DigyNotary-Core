// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

import {Test} from "forge-std/Test.sol";
import {DGNSuperNodes} from "../src/DGNSuperNodes.sol";
import {DGNVaultStorage} from "../src/DGNVaultStorage.sol";
import {DGNCoreVestingVault, DGNGenesisVaults} from "../src/DGNGenesisVaults.sol";
import {DGNFactoryV2} from "../src/dex/DGNFactoryV2.sol";

contract DGNVaultAndRotationTest is Test {
    uint256 constant DGN_BASE = 1e8;
    uint256 constant MIN_SUPERNODE = 10_000_000 * DGN_BASE;
    uint256 constant MIN_DELEGATION = 100 * DGN_BASE;

    function testVaultSstore2AppendOnlyAndExtcodecopy() public {
        DGNVaultStorage vault = new DGNVaultStorage();
        bytes memory binary = hex"010203";
        address storageAddress = vault.storeBinary(binary);

        assertEq(vault.readBinary(storageAddress), binary);
        assertEq(vault.readRaw(storageAddress)[0], 0x00);

        (bytes32 firstRecord,) = vault.appendMetadata(hex"0102", keccak256("metadata"), bytes32(0));
        assertEq(vault.latestRecordHash(), firstRecord);

        vm.expectRevert(DGNVaultStorage.InvalidPreviousRecordHash.selector);
        vault.appendMetadata(hex"0304", keccak256("metadata"), bytes32(0));
    }

    function testSupernodeStakeAndDelegationMinimums() public {
        DGNSuperNodes supernodes = new DGNSuperNodes();
        address supernode = address(0xA11CE);
        address delegator = address(0xB0B);
        vm.deal(supernode, MIN_SUPERNODE);
        vm.deal(delegator, MIN_DELEGATION);

        vm.prank(supernode);
        supernodes.registerSupernode{value: MIN_SUPERNODE}();
        vm.prank(delegator);
        supernodes.delegate{value: MIN_DELEGATION}(supernode);

        assertEq(supernodes.supernodeWeight(supernode), MIN_SUPERNODE + MIN_DELEGATION);
    }

    function testGenesisVestingCliffAndBurnVaultReference() public {
        address beneficiary = address(0xC0FFEE);
        DGNCoreVestingVault coreVault = new DGNCoreVestingVault(beneficiary, block.timestamp);
        vm.deal(address(coreVault), coreVault.ALLOCATION());

        vm.warp(coreVault.start() + coreVault.CLIFF_DURATION() - 1);
        assertEq(coreVault.releasable(), 0);

        vm.warp(coreVault.start() + coreVault.CLIFF_DURATION());
        assertGt(coreVault.releasable(), 0);

        address[] memory owners = new address[](1);
        owners[0] = address(0x1234);
        DGNGenesisVaults genesis = new DGNGenesisVaults(
            address(0x4C3076166eAe46752A0a473609d06078a7caDDCD),
            address(0x90407D58b35e13A2FC4c1ba78f9016C48355BbD9),
            address(0x256F526333d4D95d8247a91E6Cd902D91711e4A7),
            address(0x5678),
            owners,
            1
        );
        assertEq(genesis.burnRecycleVault(), 0x000000000000000000000000000000000000dEaD);
    }

    function testMainnetGenesisVaultAddressesAreFinal() public {
        address[] memory owners = new address[](1);
        owners[0] = address(0x1234);
        DGNGenesisVaults genesis = new DGNGenesisVaults(
            address(0x318E8290F28E1F23a549F8befC41cA1822D35fd3),
            address(0x370333D1564391AA5A23bF181490951F0b410E98),
            address(0x9FbF3436906bA6254e53b920fb1dEE376E07ED67),
            address(0x5678),
            owners,
            1
        );

        assertEq(
            genesis.initialLiquidityAddress(),
            address(0x318E8290F28E1F23a549F8befC41cA1822D35fd3)
        );
        assertEq(
            genesis.initialCoreAddress(),
            address(0x370333D1564391AA5A23bF181490951F0b410E98)
        );
        assertEq(
            genesis.initialTreasuryAddress(),
            address(0x9FbF3436906bA6254e53b920fb1dEE376E07ED67)
        );
    }

    function testFactoryFeeToSetterControl() public {
        address dgn = address(0xD16);
        address usdtE = address(0xE5D);
        address newSetter = address(0x5E77);
        address feeRecipient = address(0xFEE);

        DGNFactoryV2 factory = new DGNFactoryV2(dgn, usdtE);
        assertEq(factory.feeToSetter(), address(this));

        factory.setFeeTo(feeRecipient);
        assertEq(factory.feeTo(), feeRecipient);

        factory.setFeeToSetter(newSetter);
        vm.prank(newSetter);
        factory.acceptFeeToSetter();
        assertEq(factory.feeToSetter(), newSetter);

        vm.prank(address(this));
        vm.expectRevert(DGNFactoryV2.NotFeeToSetter.selector);
        factory.setFeeTo(address(0));
    }
}
