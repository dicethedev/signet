use signet::wallet::{HdWalletManager, Wallet};
use signet::address::{Address};
use signet::hdwallet::{WordCount};
use signet::transactions::{Eip1559Transaction, LegacyTransaction};
use signet::crypto::{recover_public_key};
use tempfile::NamedTempFile;

#[test]
fn test_wallet_creation() {
    let wallet = Wallet::new();
    assert_eq!(wallet.address().as_bytes().len(), 20);
    assert_eq!(wallet.private_key_bytes().len(), 32);
}

#[test]
fn test_wallet_from_private_key() {
    let wallet1 = Wallet::new();
    let pk = wallet1.private_key_bytes();
    
    let wallet2 = Wallet::from_private_key(&pk).unwrap();
    assert_eq!(wallet1.address(), wallet2.address());
}

#[test]
fn test_wallet_from_private_key_hex() {
    let wallet1 = Wallet::new();
    let pk_hex = wallet1.private_key_hex();
    
    let wallet2 = Wallet::from_private_key_hex(&pk_hex).unwrap();
    assert_eq!(wallet1.address(), wallet2.address());
}

#[test]
fn test_sign_and_verify_message() {
    let wallet = Wallet::new();
    let message = b"Test message for signing";
    
    let signature = wallet.sign_message(message).unwrap();
    assert_eq!(signature.len(), 65);
    
    let is_valid = wallet.verify_signature(message, &signature).unwrap();
    assert!(is_valid);
}

#[test]
fn test_sign_message_hex() {
    let wallet = Wallet::new();
    let message = b"Test message";
    
    let sig_hex = wallet.sign_message_hex(message).unwrap();
    assert!(sig_hex.starts_with("0x"));
    assert_eq!(sig_hex.len(), 132); // 0x + 130 hex chars
}

#[test]
fn test_keystore_save_and_load() {
    let wallet = Wallet::new();
    let temp_file = NamedTempFile::new().unwrap();
    let password = "test_password_123";
    
    // Save
    wallet.save_keystore(temp_file.path(), password).unwrap();
    
    // Load
    let loaded_wallet = Wallet::from_keystore(temp_file.path(), password).unwrap();
    
    assert_eq!(wallet.address(), loaded_wallet.address());
}

#[test]
fn test_keystore_wrong_password() {
    let wallet = Wallet::new();
    let temp_file = NamedTempFile::new().unwrap();
    
    wallet.save_keystore(temp_file.path(), "correct_password").unwrap();
    
    let result = Wallet::from_keystore(temp_file.path(), "wrong_password");
    assert!(result.is_err());
}

#[test]
fn test_hd_wallet_creation() {
    let manager = HdWalletManager::new(WordCount::Words12);
    let mnemonic = manager.mnemonic();
    
    assert_eq!(mnemonic.split_whitespace().count(), 12);
}

#[test]
fn test_hd_wallet_from_mnemonic() {
    let phrase = "test walk nut penalty hip pave soap entry language right filter choice";
    let manager = HdWalletManager::from_mnemonic(phrase).unwrap();
    
    assert_eq!(manager.mnemonic(), phrase);
}

#[test]
fn test_hd_wallet_derive_account() {
    let manager = HdWalletManager::new(WordCount::Words12);
    
    let wallet0 = manager.derive_wallet(0).unwrap();
    let wallet1 = manager.derive_wallet(1).unwrap();
    
    assert_ne!(wallet0.address(), wallet1.address());
}

#[test]
fn test_hd_wallet_derive_multiple() {
    let manager = HdWalletManager::new(WordCount::Words12);
    let wallets = manager.derive_wallets(5).unwrap();
    
    assert_eq!(wallets.len(), 5);
    
    // All addresses should be unique
    for i in 0..wallets.len() {
        for j in (i + 1)..wallets.len() {
            assert_ne!(wallets[i].address(), wallets[j].address());
        }
    }
}

#[test]
fn test_hd_wallet_deterministic() {
    let phrase = "test walk nut penalty hip pave soap entry language right filter choice";
    
    let manager1 = HdWalletManager::from_mnemonic(phrase).unwrap();
    let manager2 = HdWalletManager::from_mnemonic(phrase).unwrap();
    
    let wallet1 = manager1.derive_wallet(0).unwrap();
    let wallet2 = manager2.derive_wallet(0).unwrap();
    
    assert_eq!(wallet1.address(), wallet2.address());
    assert_eq!(wallet1.private_key_bytes(), wallet2.private_key_bytes());
}

#[test]
fn test_address_from_hex() {
    let hex = "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb";
    let address = Address::from_hex(hex).unwrap();
    
    assert_eq!(address.to_hex().to_lowercase(), hex.to_lowercase());
}

#[test]
fn test_address_checksum() {
    let address = Address::from_hex("0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed").unwrap();
    let checksummed = address.to_checksum();
    
    assert_eq!(checksummed, "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
    assert!(Address::verify_checksum(&checksummed));
}

#[test]
fn test_legacy_transaction_sign() {
    let wallet = Wallet::new();
    let to = Address::from_hex("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb").unwrap();
    
    let tx = LegacyTransaction::transfer(
        to,
        1_000_000_000_000_000_000,
        0,
        21_000_000_000,
        21_000,
        1,
    );
    
    let signed = wallet.sign_legacy_transaction(&tx).unwrap();
    let serialized = signed.serialize();
    
    assert!(!serialized.is_empty());
    assert_eq!(signed.hash().len(), 32);
}

#[test]
fn test_eip1559_transaction_sign() {
    let wallet = Wallet::new();
    let to = Address::from_hex("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb").unwrap();
    
    let tx = Eip1559Transaction::transfer(
        to,
        1_000_000_000_000_000_000,
        0,
        2_000_000_000,
        30_000_000_000,
        21_000,
        1,
    );
    
    let signed = wallet.sign_eip1559_transaction(&tx).unwrap();
    let serialized = signed.serialize();
    
    assert!(!serialized.is_empty());
    assert_eq!(serialized[0], 0x02); // EIP-1559 transaction type
}

#[test]
fn test_transaction_with_data() {
    let wallet = Wallet::new();
    let to = Address::from_hex("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb").unwrap();
    let data = hex::decode("a9059cbb").unwrap(); // ERC-20 transfer function selector
    
    let tx = LegacyTransaction::new(
        0,
        21_000_000_000,
        100_000,
        Some(to),
        0,
        data,
        1,
    );
    
    let signed = wallet.sign_legacy_transaction(&tx).unwrap();
    assert!(!signed.serialize().is_empty());
}

#[test]
fn test_recover_signer_from_signature() {
    let wallet = Wallet::new();
    let message = b"Test message";
    
    let signature = wallet.sign_message(message).unwrap();
    
    // Recover public key
    let recovered_pub_key = recover_public_key(message, &signature).unwrap();
    let recovered_address = Address::from_public_key(&recovered_pub_key);
    
    assert_eq!(wallet.address(), recovered_address);
}