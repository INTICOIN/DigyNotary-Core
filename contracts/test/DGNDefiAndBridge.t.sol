// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

import {Test} from "forge-std/Test.sol";
import {DGNFactoryV2} from "../src/dex/DGNFactoryV2.sol";
import {DGNPairV2} from "../src/dex/DGNPairV2.sol";
import {DGNL3BridgeReceiver} from "../src/bridge/DGNL3BridgeReceiver.sol";

contract MockERC20 {
    mapping(address => uint256) public balanceOf;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

contract DGNDefiAndBridgeTest is Test {
    uint256 constant DGN_BASE = 1e8;
    uint256 constant USDT_BASE = 1e6;

    MockERC20 dgn;
    MockERC20 usdtE;
    DGNFactoryV2 factory;
    DGNPairV2 pair;

    function setUp() public {
        dgn = new MockERC20();
        usdtE = new MockERC20();
        factory = new DGNFactoryV2(address(dgn), address(usdtE));
    }

    function testFactoryCreatesDgnUsdtPairAndPairUsesEightDecimals() public {
        address pairAddress = factory.createPair(address(dgn), address(usdtE));
        pair = DGNPairV2(pairAddress);

        assertEq(factory.getPair(address(dgn), address(usdtE)), pairAddress);
        assertEq(factory.allPairsLength(), 1);
        assertEq(pair.DGN_DECIMALS(), 8);
        assertEq(pair.DGN_BASE_UNITS(), DGN_BASE);
    }

    function testPairReservesAndThirtyBasisPointFee() public {
        address pairAddress = factory.createPair(address(dgn), address(usdtE));
        pair = DGNPairV2(pairAddress);

        uint256 dgnLiquidity = 100 * DGN_BASE;
        uint256 usdtLiquidity = 1_000 * USDT_BASE;
        dgn.mint(address(this), dgnLiquidity);
        usdtE.mint(address(this), usdtLiquidity);
        dgn.transfer(address(pair), dgnLiquidity);
        usdtE.transfer(address(pair), usdtLiquidity);
        pair.mint(address(this));

        (uint112 reserve0, uint112 reserve1,) = pair.getReserves();
        if (pair.token0() == address(dgn)) {
            assertEq(reserve0, dgnLiquidity);
            assertEq(reserve1, usdtLiquidity);
        } else {
            assertEq(reserve0, usdtLiquidity);
            assertEq(reserve1, dgnLiquidity);
        }

        uint256 dgnInput = DGN_BASE;
        uint256 usdtOutput = 9 * USDT_BASE;
        dgn.mint(address(this), dgnInput);
        dgn.transfer(address(pair), dgnInput);

        if (pair.token0() == address(dgn)) {
            pair.swap(0, usdtOutput, address(this));
        } else {
            pair.swap(usdtOutput, 0, address(this));
        }

        assertEq(usdtE.balanceOf(address(this)), usdtOutput);
        assertEq(pair.DGN_BASE_UNITS(), DGN_BASE);
    }

    function testPairRejectsInsufficientLiquidity() public {
        address pairAddress = factory.createPair(address(dgn), address(usdtE));
        pair = DGNPairV2(pairAddress);

        dgn.mint(address(this), DGN_BASE);
        usdtE.mint(address(this), USDT_BASE);
        dgn.transfer(address(pair), DGN_BASE);
        usdtE.transfer(address(pair), USDT_BASE);
        pair.mint(address(this));

        (uint112 reserve0, uint112 reserve1,) = pair.getReserves();
        address token0 = pair.token0();
        vm.expectRevert(DGNPairV2.InsufficientLiquidity.selector);
        if (token0 == address(dgn)) {
            pair.swap(reserve0 + 1, 0, address(this));
        } else {
            pair.swap(0, reserve1 + 1, address(this));
        }
    }

    function testBridgeRoleAndOneToOneMinting() public {
        address admin = address(0xA11CE);
        address sequencer = address(0x5E01);
        address recipient = address(0xB0B);
        DGNL3BridgeReceiver receiver = new DGNL3BridgeReceiver(admin, sequencer, address(usdtE));

        bytes32 sourceTx = keccak256("source-l1-deposit");
        uint256 amount = 123 * USDT_BASE;

        vm.prank(address(0xBAD));
        vm.expectRevert(DGNL3BridgeReceiver.NotSequencer.selector);
        receiver.receiveCanonicalDeposit(1, sourceTx, recipient, amount);

        vm.prank(sequencer);
        receiver.receiveCanonicalDeposit(1, sourceTx, recipient, amount);
        assertEq(usdtE.balanceOf(recipient), amount);

        vm.prank(sequencer);
        vm.expectRevert(DGNL3BridgeReceiver.DepositAlreadyProcessed.selector);
        receiver.receiveCanonicalDeposit(1, sourceTx, recipient, amount);

        address newSequencer = address(0x5E02);
        vm.prank(admin);
        receiver.setSequencer(newSequencer);
        vm.prank(newSequencer);
        receiver.acceptSequencer();
        assertEq(receiver.sequencer(), newSequencer);

        vm.prank(address(0xBAD));
        vm.expectRevert(DGNL3BridgeReceiver.NotAdmin.selector);
        receiver.setSequencer(address(0x5E03));
    }
}
