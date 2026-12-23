// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

import {Test} from "forge-std/Test.sol";
import {DGNSuperNodes} from "../src/DGNSuperNodes.sol";
import {DGNVaultStorage} from "../src/DGNVaultStorage.sol";
import {DGNCoreVestingVault, DGNGenesisVaults} from "../src/DGNGenesisVaults.sol";

contract DigyNotaryContractsTest is Test {
    uint256 constant DGN_BASE = 1e8;
    uint256 constant MIN_SUPERNODE = 10_000_000 * DGN_BASE;
    uint256 constant MIN_DELEGATION = 100 * DGN_BASE;

    DGNSuperNodes supernodes;
    DGNVaultStorage vault;

    function setUp() public {
        supernodes = new DGNSuperNodes();
        vault = new DGNVaultStorage();
    }

    function testStakeAndDelegation() public {
        address supernode = address(0xA11CE);
        address delegator = address(0xB0B);
        vm.deal(supernode, MIN_SUPERNODE);
        vm.deal(delegator, MIN_DELEGATION);

        vm.prank(supernode);
        supernodes.registerSupernode{value: MIN_SUPERNODE}();

        vm.prank(delegator);
        supernodes.delegate{value: MIN_DELEGATION}(supernode);

        (,, bool active) = supernodes.supernodes(supernode);
        assertTrue(active);
        assertEq(supernodes.supernodeWeight(supernode), MIN_SUPERNODE + MIN_DELEGATION);
        assertEq(supernodes.activeSupernodeWeight(), MIN_SUPERNODE + MIN_DELEGATION);
    }

    function testCheckpointQuorum() public {
        address first = address(0xA1);
        address second = address(0xA2);
        address third = address(0xA3);

        for (uint256 i = 0; i < 3; ++i) {
            address actor = i == 0 ? first : i == 1 ? second : third;
            vm.deal(actor, MIN_SUPERNODE);
            vm.prank(actor);
            supernodes.registerSupernode{value: MIN_SUPERNODE}();
        }

        bytes32 stateRoot = keccak256("dgn-state");
        vm.prank(first);
        supernodes.submitCheckpoint(100, stateRoot);
        assertFalse(supernodes.isFinalized(100));

        vm.prank(second);
        supernodes.submitCheckpoint(100, stateRoot);
        assertTrue(supernodes.isFinalized(100));
    }

    function testVaultStoresAndReadsSstore2Data() public {
        bytes memory data = hex"010203";
        address storageAddress = vault.storeBinary(data);

        assertEq(vault.readBinary(storageAddress), data);
        assertEq(vault.readDataURI(storageAddress, "image/avif"), "data:image/avif;base64,AQID");
    }

    function testVaultRejectsDestructiveOverwrite() public {
        bytes32 metadataHash = keccak256("metadata");
        (bytes32 firstRecord,) = vault.appendMetadata(hex"0102", metadataHash, bytes32(0));

        assertEq(vault.latestRecordHash(), firstRecord);
        vm.expectRevert(DGNVaultStorage.InvalidPreviousRecordHash.selector);
        vault.appendMetadata(hex"0304", metadataHash, bytes32(0));
    }

    function testCoreVestingCliffAndLinearRelease() public {
        address beneficiary = address(0xC0FFEE);
        DGNCoreVestingVault coreVault = new DGNCoreVestingVault(beneficiary, block.timestamp);
        vm.deal(address(coreVault), coreVault.ALLOCATION());

        uint256 start = coreVault.start();
        vm.warp(start + coreVault.CLIFF_DURATION() - 1);
        assertEq(coreVault.releasable(), 0);

        vm.warp(start + coreVault.CLIFF_DURATION());
        uint256 expected =
            coreVault.ALLOCATION() * coreVault.CLIFF_DURATION() / coreVault.VESTING_DURATION();
        assertEq(coreVault.releasable(), expected);

        vm.prank(beneficiary);
        coreVault.release();
        assertEq(beneficiary.balance, expected);
        assertEq(coreVault.released(), expected);
    }

    function testGenesisVaultAddressesAndBurnReference() public {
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
        assertEq(
            genesis.initialLiquidityAddress(), address(0x4C3076166eAe46752A0a473609d06078a7caDDCD)
        );
    }
}
