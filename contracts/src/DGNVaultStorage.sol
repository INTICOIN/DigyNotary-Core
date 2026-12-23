// SPDX-License-Identifier: MIT
pragma solidity ^0.8.30;

contract DGNVaultStorage {
    struct Record {
        bytes32 previousRecordHash;
        bytes32 metadataHash;
        bytes32 brotliHash;
        address storageAddress;
        uint256 timestamp;
    }

    mapping(bytes32 => Record) public records;
    mapping(bytes32 => bool) public recordExists;
    bytes32 public latestRecordHash;

    error InvalidSstore2Prefix();
    error InvalidSstore2Length();
    error InvalidPreviousRecordHash();
    error RecordAlreadyExists();
    error Sstore2DeploymentFailed();

    event BinaryStored(address indexed storageAddress, uint256 size);
    event RecordAppended(bytes32 indexed recordHash, bytes32 indexed previousRecordHash);

    function storeBinary(bytes calldata data) external returns (address storageAddress) {
        return _storeBinary(data);
    }

    function readBinary(address storageAddress) public view returns (bytes memory data) {
        bytes memory code = readRaw(storageAddress);
        if (code.length == 0 || code[0] != 0x00) revert InvalidSstore2Prefix();

        data = new bytes(code.length - 1);
        for (uint256 i = 0; i < data.length; ++i) {
            data[i] = code[i + 1];
        }
    }

    function readRaw(address storageAddress) public view returns (bytes memory code) {
        uint256 size;
        assembly {
            size := extcodesize(storageAddress)
        }
        code = new bytes(size);
        assembly {
            extcodecopy(storageAddress, add(code, 0x20), 0, size)
        }
    }

    function readDataURI(address storageAddress, string calldata mime)
        external
        view
        returns (string memory)
    {
        bytes memory data = readBinary(storageAddress);
        return string(abi.encodePacked("data:", mime, ";base64,", _base64Encode(data)));
    }

    function appendMetadata(
        bytes calldata compressedBrotli,
        bytes32 metadataHash,
        bytes32 previousRecordHash
    ) external returns (bytes32 recordHash, address storageAddress) {
        if (previousRecordHash != latestRecordHash) {
            revert InvalidPreviousRecordHash();
        }

        storageAddress = _storeBinary(compressedBrotli);
        bytes32 brotliHash = keccak256(compressedBrotli);
        recordHash = keccak256(
            abi.encodePacked(
                previousRecordHash, metadataHash, brotliHash, storageAddress, block.timestamp
            )
        );
        if (recordExists[recordHash]) revert RecordAlreadyExists();

        records[recordHash] = Record({
            previousRecordHash: previousRecordHash,
            metadataHash: metadataHash,
            brotliHash: brotliHash,
            storageAddress: storageAddress,
            timestamp: block.timestamp
        });
        recordExists[recordHash] = true;
        latestRecordHash = recordHash;

        emit RecordAppended(recordHash, previousRecordHash);
    }

    function _storeBinary(bytes calldata data) internal returns (address storageAddress) {
        bytes memory content = data;
        if (content.length > 65_534) revert InvalidSstore2Length();

        uint256 runtimeSize = content.length + 1;
        bytes memory initCode = new bytes(content.length + 15);

        assembly {
            let ptr := add(initCode, 0x20)
            mstore8(ptr, 0x61)
            mstore8(add(ptr, 1), shr(8, runtimeSize))
            mstore8(add(ptr, 2), runtimeSize)
            mstore8(add(ptr, 3), 0x60)
            mstore8(add(ptr, 4), 0x0e)
            mstore8(add(ptr, 5), 0x60)
            mstore8(add(ptr, 6), 0x00)
            mstore8(add(ptr, 7), 0x39)
            mstore8(add(ptr, 8), 0x61)
            mstore8(add(ptr, 9), shr(8, runtimeSize))
            mstore8(add(ptr, 10), runtimeSize)
            mstore8(add(ptr, 11), 0x60)
            mstore8(add(ptr, 12), 0x00)
            mstore8(add(ptr, 13), 0xf3)
            mstore8(add(ptr, 14), 0x00)
        }

        for (uint256 i = 0; i < content.length; ++i) {
            assembly {
                let ptr := add(initCode, 0x20)
                mstore8(add(ptr, add(15, i)), byte(0, mload(add(content, add(0x20, i)))))
            }
        }

        assembly {
            let ptr := add(initCode, 0x20)
            let size := mload(initCode)
            storageAddress := create(0, ptr, size)
        }
        if (storageAddress == address(0)) revert Sstore2DeploymentFailed();

        emit BinaryStored(storageAddress, content.length);
    }

    function _base64Encode(bytes memory data) internal pure returns (string memory) {
        bytes memory alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        uint256 encodedLength = 4 * ((data.length + 2) / 3);
        bytes memory encoded = new bytes(encodedLength);

        uint256 inputIndex;
        uint256 outputIndex;
        while (inputIndex < data.length) {
            uint256 first = uint8(data[inputIndex]);
            uint256 second = inputIndex + 1 < data.length ? uint8(data[inputIndex + 1]) : 0;
            uint256 third = inputIndex + 2 < data.length ? uint8(data[inputIndex + 2]) : 0;
            uint256 triple = (first << 16) | (second << 8) | third;

            encoded[outputIndex] = alphabet[(triple >> 18) & 0x3f];
            encoded[outputIndex + 1] = alphabet[(triple >> 12) & 0x3f];
            encoded[outputIndex + 2] =
                inputIndex + 1 < data.length ? alphabet[(triple >> 6) & 0x3f] : bytes1("=");
            encoded[outputIndex + 3] =
                inputIndex + 2 < data.length ? alphabet[triple & 0x3f] : bytes1("=");

            inputIndex += 3;
            outputIndex += 4;
        }

        return string(encoded);
    }
}
