// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

contract DGNSuperNodes {
    uint256 public constant DGN_BASE_UNITS = 1e8;
    uint256 public constant MIN_SUPERNODE_STAKE = 10_000_000 * DGN_BASE_UNITS;
    uint256 public constant MIN_DELEGATION = 100 * DGN_BASE_UNITS;

    struct Supernode {
        uint256 selfStake;
        uint256 delegatedStake;
        bool active;
    }

    struct Checkpoint {
        uint256 blockNumber;
        bytes32 stateRoot;
        uint256 signedWeight;
        bool finalized;
    }

    mapping(address => Supernode) public supernodes;
    mapping(address => address) public delegationTarget;
    mapping(address => uint256) public delegationAmount;
    mapping(uint256 => Checkpoint) public checkpoints;
    mapping(uint256 => mapping(address => bool)) public hasAttested;

    uint256 public activeSupernodeWeight;
    uint256 public activeSupernodeCount;

    error InvalidStake();
    error InvalidDelegation();
    error SupernodeNotActive();
    error AlreadyDelegated();
    error InvalidCheckpoint();
    error CheckpointAlreadyAttested();
    error CheckpointRootMismatch();
    error NotActiveSupernode();

    event SupernodeRegistered(address indexed supernode, uint256 selfStake);
    event Delegated(address indexed delegator, address indexed supernode, uint256 amount);
    event CheckpointAttested(
        uint256 indexed blockNumber, address indexed supernode, bytes32 stateRoot, uint256 weight
    );
    event CheckpointFinalized(uint256 indexed blockNumber, bytes32 stateRoot, uint256 weight);

    function registerSupernode() external payable {
        if (msg.value == 0) revert InvalidStake();
        Supernode storage supernode = supernodes[msg.sender];

        if (!supernode.active) {
            if (msg.value < MIN_SUPERNODE_STAKE) revert InvalidStake();
            supernode.active = true;
            activeSupernodeCount += 1;
        }

        supernode.selfStake += msg.value;
        activeSupernodeWeight += msg.value;
        emit SupernodeRegistered(msg.sender, msg.value);
    }

    function delegate(address supernodeAddress) external payable {
        if (msg.value < MIN_DELEGATION) revert InvalidDelegation();
        if (!supernodes[supernodeAddress].active) revert SupernodeNotActive();

        address currentTarget = delegationTarget[msg.sender];
        if (currentTarget != address(0) && currentTarget != supernodeAddress) {
            revert AlreadyDelegated();
        }

        delegationTarget[msg.sender] = supernodeAddress;
        delegationAmount[msg.sender] += msg.value;
        supernodes[supernodeAddress].delegatedStake += msg.value;
        activeSupernodeWeight += msg.value;

        emit Delegated(msg.sender, supernodeAddress, msg.value);
    }

    function supernodeWeight(address supernodeAddress) public view returns (uint256) {
        Supernode storage supernode = supernodes[supernodeAddress];
        return supernode.selfStake + supernode.delegatedStake;
    }

    function submitCheckpoint(uint256 blockNumber, bytes32 stateRoot) external {
        if (blockNumber == 0 || blockNumber % 100 != 0 || stateRoot == bytes32(0)) {
            revert InvalidCheckpoint();
        }
        if (!supernodes[msg.sender].active) revert NotActiveSupernode();
        if (hasAttested[blockNumber][msg.sender]) revert CheckpointAlreadyAttested();

        Checkpoint storage checkpoint = checkpoints[blockNumber];
        if (checkpoint.blockNumber == 0) {
            checkpoint.blockNumber = blockNumber;
            checkpoint.stateRoot = stateRoot;
        } else if (checkpoint.stateRoot != stateRoot) {
            revert CheckpointRootMismatch();
        }

        hasAttested[blockNumber][msg.sender] = true;
        uint256 weight = supernodeWeight(msg.sender);
        checkpoint.signedWeight += weight;

        emit CheckpointAttested(blockNumber, msg.sender, stateRoot, weight);

        if (!checkpoint.finalized && checkpoint.signedWeight >= requiredCheckpointWeight()) {
            checkpoint.finalized = true;
            emit CheckpointFinalized(blockNumber, stateRoot, checkpoint.signedWeight);
        }
    }

    function requiredCheckpointWeight() public view returns (uint256) {
        uint256 quotient = activeSupernodeWeight / 3;
        uint256 remainder = activeSupernodeWeight % 3;
        return quotient * 2 + (remainder == 0 ? 0 : remainder);
    }

    function isFinalized(uint256 blockNumber) external view returns (bool) {
        return checkpoints[blockNumber].finalized;
    }
}
