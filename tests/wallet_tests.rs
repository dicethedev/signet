
use signet::wallet::{Wallet, HdWalletManager};
use signet::hdwallet::{WordCount};

#[test]
fn test_create_wallet() {
    let wallet = Wallet::new();
    assert_eq!(wallet.address().as_bytes().len(), 20);
}

#[test]
fn test_from_private_key() {
    let wallet1 = Wallet::new();
    let pk = wallet1.private_key_bytes();

    let wallet2 = Wallet::from_private_key(&pk).unwrap();
    assert_eq!(wallet1.address(), wallet2.address());
}

#[test]
fn test_sign_and_verify() {
    let wallet = Wallet::new();
    let message = b"Hello, Signet!";

    let signature = wallet.sign_message(message).unwrap();
    assert!(wallet.verify_signature(message, &signature).unwrap());
}

#[test]
fn test_hd_wallet_manager() {
    let manager = HdWalletManager::new(WordCount::Words12);
    let mnemonic = manager.mnemonic();

    assert_eq!(mnemonic.split_whitespace().count(), 12);

    let wallet1 = manager.derive_wallet(0).unwrap();
    let wallet2 = manager.derive_wallet(1).unwrap();

    assert_ne!(wallet1.address(), wallet2.address());
}

#[test]
fn test_hd_wallet_deterministic() {
    let phrase = "test walk nut penalty hip pave soap entry language right filter choice";
    let manager1 = HdWalletManager::from_mnemonic(phrase).unwrap();
    let manager2 = HdWalletManager::from_mnemonic(phrase).unwrap();

    let wallet1 = manager1.derive_wallet(0).unwrap();
    let wallet2 = manager2.derive_wallet(0).unwrap();

    assert_eq!(wallet1.address(), wallet2.address());
}
