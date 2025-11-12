use signet::wallet::{HdWalletManager, Wallet};
use signet::address::{Address};
use signet::hdwallet::{WordCount};
use signet::transactions::{LegacyTransaction};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Signet Wallet Examples ===\n");

    // Example 1: Create a random wallet
    println!("1. Creating a random wallet...");
    let wallet = Wallet::new();
    println!("   Address: {}", wallet.address());
    println!("   Private Key: {}\n", wallet.private_key_hex());


    // Example 2: Sign and verify a message
    println!("2. Signing a message...");
    let message = b"Hello, Ethereum!";
    let signature = wallet.sign_message(message)?;
    println!("   Message: {:?}", String::from_utf8_lossy(message));
    println!("   Signature: 0x{}", hex::encode(signature));
    
    let is_valid = wallet.verify_signature(message, &signature)?;
    println!("   Verification: {}\n", if is_valid { "Valid" } else { "Invalid" });



    // Example 3: Create HD wallet
    println!("3. Creating HD wallet with mnemonic...");
    let hd_manager = HdWalletManager::new(WordCount::Words12);
    println!("   Mnemonic: {}", hd_manager.mnemonic());
    println!("   SAVE THIS SECURELY!\n");



    // Example 4: Derive multiple accounts
    println!("4. Deriving multiple accounts from HD wallet...");
    let accounts = hd_manager.derive_wallets(3)?;
    for (i, wallet) in accounts.iter().enumerate() {
        println!("   Account {}: {}", i, wallet.address());
    }
    println!();



    // Example 5: Recover wallet from mnemonic
    println!("5. Recovering wallet from mnemonic...");
    let test_mnemonic = "test walk nut penalty hip pave soap entry language right filter choice";
    let recovered_manager = HdWalletManager::from_mnemonic(test_mnemonic)?;
    let recovered_wallet = recovered_manager.derive_wallet(0)?;
    println!("   Recovered Address: {}\n", recovered_wallet.address());



    // Example 6: Import wallet from private key
    println!("6. Importing wallet from private key...");
    let private_key = wallet.private_key_hex();
    let imported_wallet = Wallet::from_private_key_hex(&private_key)?;
    println!("   Imported Address: {}", imported_wallet.address());
    println!("   Match: {}\n", if wallet.address() == imported_wallet.address() {
        "Yes"
    } else {
        "No"
    });



    // Example 7: Create and sign a transaction
    println!("7. Creating and signing a transaction...");
    let recipient = Address::from_hex("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb0")?;
    let tx = LegacyTransaction::transfer(
        recipient,
        1_000_000_000_000_000_000, // 1 ETH in wei
        0,                          // nonce
        21_000_000_000,            // 21 gwei gas price
        21_000,                     // gas limit
        1,                          // mainnet chain ID
    );
    
    let signed_tx = wallet.sign_legacy_transaction(&tx)?;
    println!("   Transaction Hash: {}", signed_tx.hash_hex());
    println!("   Raw Transaction: 0x{}\n", hex::encode(&signed_tx.serialize()[..64])); // Show first 64 bytes



    // Example 8: Save and load keystore
    println!("8. Saving wallet to encrypted keystore...");
    let keystore_path = std::path::Path::new("/tmp/test_keystore.json");
    let password = "secure_password_123";
    
    wallet.save_keystore(keystore_path, password)?;
    println!("   Saved to: {}", keystore_path.display());

    let loaded_wallet = Wallet::from_keystore(keystore_path, password)?;
    println!("   Loaded Address: {}", loaded_wallet.address());
    println!("   Match: {}\n", if wallet.address() == loaded_wallet.address() {
        "Yes"
    } else {
        "No"
    });

    // Cleanup
    let _ = std::fs::remove_file(keystore_path);

    println!("=== All examples completed successfully! ===");

    Ok(())
}