// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

interface IUSDTEMintable {
    function mint(address to, uint256 amount) external;
}

contract DGNL3BridgeReceiver {
    address public immutable admin;
    address public immutable usdtEToken;

    address public sequencer;
    address public pendingSequencer;
    mapping(bytes32 => bool) public processedDeposits;
    bool private unlocked;

    error NotAdmin();
    error NotSequencer();
    error InvalidAddress();
    error InvalidAmount();
    error DepositAlreadyProcessed();
    error MintFailed();
    error Locked();
    error NoPendingSequencer();

    event SequencerUpdated(address indexed oldSequencer, address indexed newSequencer);
    event SequencerRotationProposed(
        address indexed oldSequencer, address indexed proposedSequencer
    );
    event CanonicalDepositReceived(
        bytes32 indexed sourceTransactionHash,
        address indexed recipient,
        uint256 amount,
        uint256 sourceChainId
    );

    constructor(address admin_, address sequencer_, address usdtEToken_) {
        if (admin_ == address(0) || sequencer_ == address(0) || usdtEToken_ == address(0)) {
            revert InvalidAddress();
        }
        admin = admin_;
        sequencer = sequencer_;
        usdtEToken = usdtEToken_;
    }

    modifier lock() {
        if (unlocked) revert Locked();
        unlocked = true;
        _;
        unlocked = false;
    }

    function setSequencer(address sequencer_) external {
        if (msg.sender != admin) revert NotAdmin();
        if (sequencer_ == address(0)) revert InvalidAddress();
        pendingSequencer = sequencer_;
        emit SequencerRotationProposed(sequencer, sequencer_);
    }

    function acceptSequencer() external {
        if (msg.sender != pendingSequencer) revert NotSequencer();
        if (pendingSequencer == address(0)) revert NoPendingSequencer();
        address oldSequencer = sequencer;
        sequencer = pendingSequencer;
        pendingSequencer = address(0);
        emit SequencerUpdated(oldSequencer, sequencer);
    }

    function receiveCanonicalDeposit(
        uint256 sourceChainId,
        bytes32 sourceTransactionHash,
        address recipient,
        uint256 amount
    ) external lock {
        if (msg.sender != sequencer) revert NotSequencer();
        if (recipient == address(0)) revert InvalidAddress();
        if (amount == 0) revert InvalidAmount();

        bytes32 depositKey =
            keccak256(abi.encode(sourceChainId, sourceTransactionHash, recipient, amount));
        if (processedDeposits[depositKey]) revert DepositAlreadyProcessed();
        (bool success,) =
            usdtEToken.call(abi.encodeWithSelector(IUSDTEMintable.mint.selector, recipient, amount));
        if (!success) revert MintFailed();
        processedDeposits[depositKey] = true;

        emit CanonicalDepositReceived(sourceTransactionHash, recipient, amount, sourceChainId);
    }
}
