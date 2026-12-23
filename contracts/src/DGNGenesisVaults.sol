// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

contract DGNGenesisVaults {
    uint256 public constant DGN_BASE_UNITS = 1e8;
    uint256 public constant LIQUIDITY_ALLOCATION = 15_000_000_000 * DGN_BASE_UNITS;
    uint256 public constant CORE_ALLOCATION = 15_000_000_000 * DGN_BASE_UNITS;
    uint256 public constant TREASURY_ALLOCATION = 10_000_000_000 * DGN_BASE_UNITS;
    address public constant BURN_RECYCLE_VAULT = 0x000000000000000000000000000000000000dEaD;

    address public immutable initialLiquidityAddress;
    address public immutable initialCoreAddress;
    address public immutable initialTreasuryAddress;

    DGNLiquidityVault public immutable liquidityVault;
    DGNCoreVestingVault public immutable coreVestingVault;
    DGNTreasuryVault public immutable treasuryVault;

    bool public funded;

    error InvalidAddress();
    error InvalidFunding();
    error AlreadyFunded();
    error FundingFailed();

    event GenesisVaultsFunded(
        address liquidityVault, address coreVestingVault, address treasuryVault
    );

    constructor(
        address liquidityInitial,
        address coreInitial,
        address treasuryInitial,
        address governance,
        address[] memory liquidityOwners,
        uint256 requiredConfirmations
    ) {
        if (
            liquidityInitial == address(0) || coreInitial == address(0)
                || treasuryInitial == address(0) || governance == address(0)
        ) revert InvalidAddress();

        initialLiquidityAddress = liquidityInitial;
        initialCoreAddress = coreInitial;
        initialTreasuryAddress = treasuryInitial;

        liquidityVault =
            new DGNLiquidityVault(liquidityOwners, requiredConfirmations, liquidityInitial);
        coreVestingVault = new DGNCoreVestingVault(coreInitial, block.timestamp);
        treasuryVault = new DGNTreasuryVault(treasuryInitial, governance);
    }

    receive() external payable {}

    function fundGenesisVaults() external {
        if (funded) revert AlreadyFunded();
        uint256 total = LIQUIDITY_ALLOCATION + CORE_ALLOCATION + TREASURY_ALLOCATION;
        if (address(this).balance < total) revert InvalidFunding();

        funded = true;
        _send(address(liquidityVault), LIQUIDITY_ALLOCATION);
        _send(address(coreVestingVault), CORE_ALLOCATION);
        _send(address(treasuryVault), TREASURY_ALLOCATION);

        emit GenesisVaultsFunded(
            address(liquidityVault), address(coreVestingVault), address(treasuryVault)
        );
    }

    function burnRecycleVault() external pure returns (address) {
        return BURN_RECYCLE_VAULT;
    }

    function _send(address destination, uint256 amount) internal {
        (bool ok,) = destination.call{value: amount}("");
        if (!ok) revert FundingFailed();
    }
}

contract DGNLiquidityVault {
    struct Transaction {
        address destination;
        uint256 value;
        bool executed;
        uint256 confirmations;
    }

    address public immutable initialLiquidityAddress;
    uint256 public immutable requiredConfirmations;
    uint256 public transactionCount;

    mapping(address => bool) public isOwner;
    mapping(uint256 => Transaction) public transactions;
    mapping(uint256 => mapping(address => bool)) public confirmed;

    error InvalidOwnerConfiguration();
    error NotOwner();
    error InvalidTransaction();
    error AlreadyConfirmed();
    error AlreadyExecuted();
    error InsufficientConfirmations();
    error TransferFailed();

    event TransactionSubmitted(uint256 indexed transactionId, address destination, uint256 value);
    event TransactionConfirmed(uint256 indexed transactionId, address indexed owner);
    event TransactionExecuted(uint256 indexed transactionId);

    constructor(address[] memory owners, uint256 required, address initialAddress) {
        if (owners.length == 0 || required == 0 || required > owners.length) {
            revert InvalidOwnerConfiguration();
        }

        initialLiquidityAddress = initialAddress;
        requiredConfirmations = required;
        for (uint256 i = 0; i < owners.length; ++i) {
            if (owners[i] == address(0) || isOwner[owners[i]]) {
                revert InvalidOwnerConfiguration();
            }
            isOwner[owners[i]] = true;
        }
    }

    receive() external payable {}

    function submitTransaction(address destination, uint256 value)
        external
        returns (uint256 transactionId)
    {
        if (!isOwner[msg.sender]) revert NotOwner();
        if (destination == address(0)) revert InvalidTransaction();

        transactionId = transactionCount++;
        transactions[transactionId] = Transaction({
            destination: destination, value: value, executed: false, confirmations: 0
        });
        emit TransactionSubmitted(transactionId, destination, value);
    }

    function confirmTransaction(uint256 transactionId) external {
        if (!isOwner[msg.sender]) revert NotOwner();
        Transaction storage transaction = transactions[transactionId];
        if (transaction.destination == address(0)) revert InvalidTransaction();
        if (transaction.executed) revert AlreadyExecuted();
        if (confirmed[transactionId][msg.sender]) revert AlreadyConfirmed();

        confirmed[transactionId][msg.sender] = true;
        transaction.confirmations += 1;
        emit TransactionConfirmed(transactionId, msg.sender);
    }

    function executeTransaction(uint256 transactionId) external {
        if (!isOwner[msg.sender]) revert NotOwner();
        Transaction storage transaction = transactions[transactionId];
        if (transaction.destination == address(0)) revert InvalidTransaction();
        if (transaction.executed) revert AlreadyExecuted();
        if (transaction.confirmations < requiredConfirmations) {
            revert InsufficientConfirmations();
        }
        if (transaction.value > address(this).balance) revert InvalidTransaction();

        transaction.executed = true;
        (bool ok,) = transaction.destination.call{value: transaction.value}("");
        if (!ok) revert TransferFailed();
        emit TransactionExecuted(transactionId);
    }
}

contract DGNCoreVestingVault {
    uint256 public constant DGN_BASE_UNITS = 1e8;
    uint256 public constant ALLOCATION = 15_000_000_000 * DGN_BASE_UNITS;
    uint256 public constant CLIFF_DURATION = 6 * 30 days;
    uint256 public constant VESTING_DURATION = 48 * 30 days;

    address public immutable beneficiary;
    uint256 public immutable start;
    uint256 public released;

    error NotBeneficiary();
    error NoReleasableTokens();
    error TransferFailed();

    event Released(address indexed beneficiary, uint256 amount);

    constructor(address beneficiary_, uint256 start_) {
        if (beneficiary_ == address(0)) revert NotBeneficiary();
        beneficiary = beneficiary_;
        start = start_ == 0 ? block.timestamp : start_;
    }

    receive() external payable {}

    function releasable() public view returns (uint256) {
        if (block.timestamp < start + CLIFF_DURATION) return 0;
        if (block.timestamp >= start + VESTING_DURATION) {
            return ALLOCATION - released;
        }

        uint256 elapsed = block.timestamp - start;
        uint256 vested = ALLOCATION * elapsed / VESTING_DURATION;
        return vested > released ? vested - released : 0;
    }

    function release() external {
        if (msg.sender != beneficiary) revert NotBeneficiary();
        uint256 amount = releasable();
        if (amount == 0) revert NoReleasableTokens();

        released += amount;
        (bool ok,) = beneficiary.call{value: amount}("");
        if (!ok) revert TransferFailed();
        emit Released(beneficiary, amount);
    }
}

contract DGNTreasuryVault {
    address public immutable initialTreasuryAddress;
    address public immutable governance;

    error NotGovernance();
    error InvalidRecipient();
    error InsufficientBalance();
    error TransferFailed();

    event GrantExecuted(address indexed recipient, uint256 amount);

    constructor(address initialAddress, address governance_) {
        if (initialAddress == address(0) || governance_ == address(0)) revert InvalidRecipient();
        initialTreasuryAddress = initialAddress;
        governance = governance_;
    }

    receive() external payable {}

    function grant(address recipient, uint256 amount) external {
        if (msg.sender != governance) revert NotGovernance();
        if (recipient == address(0)) revert InvalidRecipient();
        if (amount > address(this).balance) revert InsufficientBalance();

        (bool ok,) = recipient.call{value: amount}("");
        if (!ok) revert TransferFailed();
        emit GrantExecuted(recipient, amount);
    }
}
