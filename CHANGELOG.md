# Changelog

All notable changes to the Signet project will be documented in this file.

## [0.1.0] - 2025-01-XX

### Added - Phase 1: Core Functionality
- Private/public key generation using secp256k1 curve
- Ethereum address derivation with EIP-55 checksumming
- Message signing with EIP-191 (personal_sign) format
- Signature verification
- Public key recovery from signatures
- Encrypted keystore implementation (Web3 Secret Storage Definition)
- Password-based encryption using scrypt and AES-256-GCM

### Added - Phase 2: HD Wallet Support
- BIP39 mnemonic generation (12, 15, 18, 21, 24 words)
- BIP39 mnemonic recovery with optional passphrase
- BIP32 hierarchical deterministic key derivation
- Standard Ethereum derivation path (m/44'/60'/0'/0/n)
- Custom derivation path support
- Multiple account derivation from single seed
- Extended public key generation

### Added - Phase 3: Transaction Handling
- Legacy transaction building and signing
- EIP-1559 transaction building and signing
- RLP encoding for transaction serialization
- Transaction hash calculation
- Support for contract calls with data payloads
- Access list support for EIP-1559 transactions
- Transaction signature with recovery ID

### Added - CLI
- `new` - Generate random wallet
- `hd` - Create HD wallet with mnemonic
- `recover` - Recover wallet from mnemonic
- `import` - Import wallet from private key
- `load` - Load wallet from keystore file
- `sign` - Sign messages
- `verify` - Verify signatures
- `address` - Get address from private key
- `tx` - Create and sign transactions

### Added - Documentation
- Comprehensive README with usage examples
- API documentation in code
- Basic usage examples
- Integration tests
- Project structure documentation

## [Unreleased]

### Planned Features
- EIP-712 typed data signing
- Hardware wallet integration (Ledger, Trezor)
- ERC-20 token transaction support
- ERC-721 NFT transaction support
- Gas estimation
- Transaction broadcasting to RPC nodes
- Address book management
- Multi-signature wallet support
- Smart contract interaction helpers

---

## Version History

- **0.1.0** - Initial release with all three phases complete