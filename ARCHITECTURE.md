# Signet Architecture

This document explains the architecture and design decisions of Signet.

## System Overview

```mermaid
graph TD
    subgraph layer1 [CLI / Library API]
        cli("CLI / Library API")
    end

    subgraph layer2 [Wallet Layer]
        direction LR
        wallet(Wallet)
        hdManager(HdWalletManager)
    end

    subgraph layer3 [Core Components]
        direction LR
        crypto(Crypto)
        address(Address)
        hdWallet(HD Wallet)
        keystore(Keystore)
    end

    subgraph layer4 [Transaction Layer]
        direction LR
        legacyTx(LegacyTransaction)
        eip1559Tx(Eip1559Transaction)
    end

    subgraph layer5 [Cryptographic Primitives]
        direction LR
        secp(secp256k1)
        keccak(Keccak256)
        scrypt(Scrypt)
        aes(AES-GCM)
    end

    %% Define the vertical flow between layers
    layer1 --> layer2
    layer2 --> layer3
    layer3 --> layer4
    layer4 --> layer5
```

## Module Breakdown

### 1. crypto.rs - Cryptographic Core

**Purpose:** Low-level cryptographic operations

**Key Functions:**

- `generate_private_key()` - Random private key generation
- `derive_public_key()` - Get public key from private key
- `sign_message()` - Sign with EIP-191 format
- `verify_signature()` - Verify signatures
- `recover_public_key()` - Recover signer from signature
- `keccak256()` - Hash function

**Dependencies:**

- `k256` - secp256k1 elliptic curve operations
- `sha3` - Keccak256 hashing
- `rand` - Secure random number generation

**Design Decisions:**

- Uses `SigningKey` and `VerifyingKey` from k256 for type safety
- Implements EIP-191 message prefixing for replay protection
- Calculates recovery ID for signature verification

### 2. address.rs - Address Management

**Purpose:** Ethereum address derivation and formatting

**Key Features:**

- Derive addresses from public keys
- EIP-55 checksumming
- Hex encoding/decoding
- Address validation

**Algorithm:**

```mermaid
graph TD
    A[Public Key (65 bytes, uncompressed)] --> B(Remove first byte 0x04 prefix);
    B --> C(Keccak256 hash (64 bytes));
    C --> D(Take last 20 bytes);
    D --> E[Ethereum Address];
```

**Checksum Algorithm (EIP-55):**

```
Address (hex) → Keccak256 → Hash
For each character in address:
  If hash[i] >= 8: uppercase
  Else: lowercase
```

### 3. hd_wallet.rs - Hierarchical Deterministic Wallets

**Purpose:** BIP39/BIP32 implementation for multiple accounts

**Key Components:**

- `HdWallet` - Core HD wallet with seed
- `WordCount` - Enum for mnemonic lengths

**Derivation Flow:**

```mermaid
graph TD
    A[Mnemonic Phrase (12-24 words)] -- BIP39 --> B[Seed (512 bits)];
    B -- BIP32 --> C[Master Key];
    C -- "Derivation Path (m/44'/60'/0'/0/n)" --> D[Account Private Key];
```

**Standard Paths:**

- Ethereum: `m/44'/60'/0'/0/{index}`
- Bitcoin: `m/44'/0'/0'/0/{index}`

### 4. keystore.rs - Secure Storage

**Purpose:** Encrypted key storage following Web3 Secret Storage

**Encryption Process:**

```mermaid
graph TD
    A[Private Key + Password] --> B(Scrypt);
    B --> C[Derived Key (32 bytes)];
    C --> D1(Encryption Key (16 bytes));
    C --> D2(MAC Key (16 bytes));
    D1 & D2 --> E(AES-256-GCM);
    E --> F[Encrypted Private Key];
    F --> G(Keccak256);
    G --> H[MAC for verification];
```

**Security Parameters:**

- Scrypt N: 32768 (CPU/memory cost)
- Scrypt r: 8 (block size)
- Scrypt p: 1 (parallelization)
- AES-256-GCM for encryption

### 5. transaction.rs - Transaction Building

**Purpose:** Build and sign Ethereum transactions

**Transaction Types:**

**Legacy Transaction:**

```
RLP([nonce, gasPrice, gasLimit, to, value, data, v, r, s])
```

**EIP-1559 Transaction:**

```
0x02 || RLP([chainId, nonce, maxPriorityFee, maxFee,
             gasLimit, to, value, data, accessList, v, r, s])
```

**Signing Process:**

```mermaid
graph TD
    A[Transaction Data] -- RLP Encode --> B[Encoded Transaction];
    B -- Keccak256 --> C[Transaction Hash];
    C -- ECDSA Sign --> D[Signature (r, s, v)];
    D --> E[Signed Transaction];
```

### 6. wallet.rs - High-Level Interface

**Purpose:** User-friendly wallet operations

**Features:**

- Simple wallet creation and import
- Message signing/verification
- Transaction signing
- Keystore operations
- HD wallet management

**Design Pattern:**

- Builder pattern for transactions
- Result type for error handling
- Clone for wallet copying (be careful!)

## Security Architecture

### Threat Model

**Protected Against:**

- Unauthorized key access (encryption at rest)
- Password brute force (scrypt KDF)
- Transaction replay (EIP-155 chain ID)
- Message replay (EIP-191 prefixing)
- Typos (EIP-55 checksums)

**Not Protected Against:**

- Memory attacks (keys in memory)
- Side-channel attacks
- Physical device compromise
- Social engineering

### Security Layers

1. **Key Generation:** OS-level random number generation
2. **Key Storage:** Scrypt + AES-256-GCM encryption
3. **Key Usage:** Memory-safe operations
4. **Transaction Signing:** Chain ID binding (EIP-155)
5. **Message Signing:** Domain separation (EIP-191)

## Design Principles

### 1. Separation of Concerns

Each module has a single, well-defined responsibility.

### 2. Type Safety

Use Rust's type system to prevent errors:

- `SigningKey` vs `VerifyingKey`
- `Address` wrapper type
- Result types for all fallible operations

### 3. Standards Compliance

Follow Ethereum standards strictly:

- EIP-55 (Checksummed addresses)
- EIP-155 (Simple replay attack protection)
- EIP-191 (Signed data standard)
- EIP-1559 (Fee market)
- BIP39 (Mnemonic phrases)
- BIP32 (HD wallets)

### 4. Explicit Over Implicit

- Explicit error handling with Result
- Explicit conversions (no automatic coercion)
- Clear function names

### 5. Learning-Focused

- Comprehensive documentation
- Examples in every module
- Clear code over clever code

## Data Flow Examples

### Creating and Using a Wallet

````mermaid
flowchart TD
    User --> A[Wallet::new()];
    A --> B{crypto::generate_private_key()};
    B --> C{crypto::derive_public_key()};
    C --> D{address::Address::from_public_key()};
    D --> E[Wallet { signing_key, address }];
```http://googleusercontent.com/image_generation_content/0

This uses a `flowchart` which gives a slightly different look than `graph TD`.

* `TD` means Top-Down.
* Square brackets `[]` create rectangular nodes.
* Curly braces `{}` create cylinder/process nodes.
* Parentheses `()` create rounded rectangle nodes.
````

### Signing a Message

```mermaid
graph TD
    A[User] --> B(Wallet.sign_message(message));
    B --> C(crypto::eth_message(message)<br><i>Add EIP-191 prefix</i>);
    C --> D(crypto::keccak256()<br><i>Hash</i>);
    D --> E(ECDSA sign with private key);
    E --> F(Calculate recovery ID);
    F --> G([r, s, v] signature);
```

### Creating HD Wallet

```mermaid
graph TD
    A[User] --> B(HdWalletManager::new(WordCount::Words12));
    B --> C(BIP39: Generate random entropy);
    C -- "BIP39" --> D(Entropy → Mnemonic words);
    D -- "BIP39" --> E(Mnemonic → Seed 512 bits);
    E -- "BIP32" --> F(Seed → Master private key);
    F --> G[HdWallet { mnemonic, seed }];
```

## Future Architecture (I will be implementing this soon)

### Planned Improvements

1. **Transaction Pool**

   - Queue transactions
   - Nonce management
   - Gas estimation

2. **RPC Client**

   - Connect to Ethereum nodes
   - Broadcast transactions
   - Query balances and state

3. **Smart Contract Interface**

   - ABI encoding/decoding
   - Contract calls
   - Event filtering

4. **Hardware Wallet Support**
   - USB device communication
   - Secure signing

## Testing Strategy

### Unit Tests

- Test each function independently
- Mock external dependencies
- Test edge cases and errors

### Integration Tests

- Test module interactions
- End-to-end workflows
- Real cryptographic operations

### Property-Based Tests (Future)

- Generate random inputs
- Verify invariants hold
- Find edge cases automatically

## Performance Considerations

### Bottlenecks

1. **Scrypt KDF** - Intentionally slow (security)
2. **ECDSA Signing** - CPU-bound
3. **RLP Encoding** - Memory allocation

### Optimizations

- Reuse allocations where possible
- Batch operations when signing multiple transactions
- Consider async for I/O operations

## Learning Path

To understand the codebase:

1. Start with `crypto.rs` - Core cryptography
2. Read `address.rs` - See how addresses work
3. Study `wallet.rs` - High-level interface
4. Explore `hd_wallet.rs` - Advanced key derivation
5. Dive into `transaction.rs` - Transaction mechanics
6. Review `keystore.rs` - Secure storage

---

This architecture is designed to be:

- **Educational** - Easy to understand and learn from
- **Correct** - Follows Ethereum standards
- **Secure** - Uses best practices
- **Extensible** - Easy to add features
