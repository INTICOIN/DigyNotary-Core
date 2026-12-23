// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

import {DGNPairV2} from "./DGNPairV2.sol";

contract DGNFactoryV2 {
    address public immutable dgnToken;
    address public immutable usdtEToken;
    address public feeTo;
    address public feeToSetter;
    address public pendingFeeToSetter;

    mapping(address => mapping(address => address)) public getPair;
    address[] public allPairs;

    error PairExists();
    error InvalidPair();
    error PairNotFound();
    error NotFeeToSetter();
    error NoPendingSetter();

    event PairCreated(
        address indexed token0, address indexed token1, address pair, uint256 pairCount
    );

    constructor(address dgnToken_, address usdtEToken_) {
        if (dgnToken_ == address(0) || usdtEToken_ == address(0) || dgnToken_ == usdtEToken_) {
            revert InvalidPair();
        }
        dgnToken = dgnToken_;
        usdtEToken = usdtEToken_;
        feeToSetter = msg.sender;
    }

    function createPair(address tokenA, address tokenB) external returns (address pair) {
        if (
            (tokenA != dgnToken && tokenA != usdtEToken)
                || (tokenB != dgnToken && tokenB != usdtEToken) || tokenA == tokenB
        ) revert InvalidPair();

        (address token0, address token1) = tokenA < tokenB ? (tokenA, tokenB) : (tokenB, tokenA);
        if (getPair[token0][token1] != address(0)) revert PairExists();

        pair = address(new DGNPairV2(token0, token1));
        getPair[token0][token1] = pair;
        getPair[token1][token0] = pair;
        allPairs.push(pair);
        emit PairCreated(token0, token1, pair, allPairs.length);
    }

    function allPairsLength() external view returns (uint256) {
        return allPairs.length;
    }

    function setFeeTo(address feeTo_) external {
        if (msg.sender != feeToSetter) revert NotFeeToSetter();
        if (feeTo_ == address(0)) revert InvalidPair();
        feeTo = feeTo_;
    }

    function setFeeToSetter(address feeToSetter_) external {
        if (msg.sender != feeToSetter) revert NotFeeToSetter();
        if (feeToSetter_ == address(0)) revert InvalidPair();
        pendingFeeToSetter = feeToSetter_;
    }

    function acceptFeeToSetter() external {
        if (msg.sender != pendingFeeToSetter) revert NotFeeToSetter();
        if (pendingFeeToSetter == address(0)) revert NoPendingSetter();
        feeToSetter = pendingFeeToSetter;
        pendingFeeToSetter = address(0);
    }
}
