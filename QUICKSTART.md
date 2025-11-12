# Signet Quick Start Guide

Get up and running with Signet in 5 minutes!

## Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))

```bash
# Check your Rust version
rustc --version
cargo --version
```

## Step 1: Build the Project

```bash
cd signet

# Build in release mode (optimized)
cargo build --release

# Or build in debug mode (faster compilation)
cargo build
```

## Step 2: Run the Examples

```bash
# Run the basic usage example
cargo run --example basic_usage
```

You should see output showing:
- Wallet creation
- Message signing
- HD wallet generation
- Transaction signing
- Keystore operations

## Step 3: Use the CLI

### Generate a New Wallet

```bash
cargo run -- new
```

Output:
```
New wallet generated!
Address: 0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb
Private Key: 0x1234...5678
```

⚠️ **Save your private key securely!**

### Create HD Wallet with Mnemonic

```bash
cargo run -- hd --words 12 --accounts 3
```

Output:
```
HD Wallet generated!
Mnemonic: test walk nut penalty hip pave soap entry language right filter choice
⚠️  SAVE THIS MNEMONIC SECURELY!

Account 0: 0x1234...5678
Account 1: 0x9abc...def0
Account 2: 0x1111...2222
```

### Sign a Message

```bash
cargo run -- sign "Hello, Ethereum!" --key 0xYOUR_PRIVATE_KEY
```

### Create a Transaction

```bash
cargo run -- tx 0xRECIPIENT_ADDRESS 1000000000000000000 \
  --nonce 0 \
  --gas-price 21 \
  --gas-limit 21000 \
  --chain-id 1 \
  --key 0xYOUR_PRIVATE_KEY
```

## Step 4: Use as a Library

Add to your `Cargo.toml`:

```toml
[dependencies]
signet = { path = "../signet" }
```

Then in your code:

```rust
use signet::{Wallet, HdWalletManager, WordCount};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a wallet
    let wallet = Wallet::new();
    println!("Address: {}", wallet.address());

    // Sign a message
    let message = b"Hello, Signet!";
    let signature = wallet.sign_message(message)?;
    println!("Signature: 0x{}", hex::encode(signature));

    // Create HD wallet
    let manager = HdWalletManager::new(WordCount::Words12);
    println!("Mnemonic: {}", manager.mnemonic());

    Ok(())
}
```

## Step 5: Run Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_wallet_creation
```

## Common Use Cases

### 1. Generate Multiple Accounts

```rust
use signet::{HdWalletManager, WordCount};

let manager = HdWalletManager::new(WordCount::Words12);
let wallets = manager.derive_wallets(10)?;

for (i, wallet) in wallets.iter().enumerate() {
    println!("Account {}: {}", i, wallet.address());
}
```

### 2. Import Existing Wallet

```rust
use signet::Wallet;

let private_key = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
let wallet = Wallet::from_private_key_hex(private_key)?;
```

### 3. Save Encrypted Keystore

```rust
use signet::Wallet;
use std::path::Path;

let wallet = Wallet::new();
let path = Path::new("my_wallet.json");
let password = "secure_password_123";

wallet.save_keystore(path, password)?;
```

### 4. Sign a Transaction

```rust
use signet::{Wallet, LegacyTransaction, Address};

let wallet = Wallet::new();
let recipient = Address::from_hex("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb")?;

let tx = LegacyTransaction::transfer(
    recipient,
    1_000_000_000_000_000_000, // 1 ETH
    0,                          // nonce
    21_000_000_000,            // 21 gwei
    21_000,                     // gas limit
    1,                          // mainnet
);

let signed = wallet.sign_legacy_transaction(&tx)?;
println!("TX Hash: {}", signed.hash_hex());
```

## Security Best Practices

1. **Never commit private keys or mnemonics to version control**
2. **Use encrypted keystores for storage**
3. **Test on testnets first** (Sepolia, Goerli)
4. **Verify addresses with checksums**
5. **Keep backups of mnemonics in secure locations**

## Troubleshooting

### Build Errors

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build
```

### Test Failures

```bash
# Run tests in single-threaded mode
cargo test -- --test-threads=1
```

### Module Not Found

Make sure you're in the project directory:
```bash
cd signet
cargo build
```

## Next Steps

1. Read the [README.md](README.md) for comprehensive documentation
2. Check [ARCHITECTURE.md](ARCHITECTURE.md) to understand the design
3. Explore [examples/](examples/) for more code examples
4. Read [CONTRIBUTING.md](CONTRIBUTING.md) if you want to contribute

## Learning Resources

- [Ethereum Documentation](https://ethereum.org/en/developers/docs/)
- [Mastering Ethereum Book](https://github.com/ethereumbook/ethereumbook)
- [Ethereum Protocol Book](https://epf.wiki/)
- [BIP39 Tool](https://iancoleman.io/bip39/) - Test mnemonic derivation
- [Etherscan](https://etherscan.io/) - Explore real transactions

## Pro Tips

1. **Use HD wallets** for managing multiple accounts
2. **Always test with small amounts** first
3. **Double-check recipient addresses** before sending
4. **Keep your mnemonics offline** (paper backup)
5. **Use hardware wallets** for large amounts

---

Happy coding! 🦀 If you run into issues, check the [issues page](https://github.com/dicethedev/signet/issues).