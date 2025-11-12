use signet::crypto::{derive_public_key};
use signet::address::{Address};
use signet::hdwallet::{WordCount, HdWallet};

#[test]
fn test_generate_hd_wallet() {
    let wallet = HdWallet::new(WordCount::Words12);
    let phrase = wallet.mnemonic_phrase();

    // 12 words
    assert_eq!(phrase.split_whitespace().count(), 12);
}

#[test]
fn test_from_mnemonic() {
    let phrase = "test walk nut penalty hip pave soap entry language right filter choice";
    let wallet = HdWallet::from_mnemonic(phrase).unwrap();

    assert_eq!(wallet.mnemonic_phrase(), phrase);
}

#[test]
fn test_derive_account() {
    let phrase = "test walk nut penalty hip pave soap entry language right filter choice";
    let wallet = HdWallet::from_mnemonic(phrase).unwrap();

    let key0 = wallet.derive_account(0).unwrap();
    let key1 = wallet.derive_account(1).unwrap();

    let pub0 = derive_public_key(&key0);
    let pub1 = derive_public_key(&key1);

    let addr0 = Address::from_public_key(&pub0);
    let addr1 = Address::from_public_key(&pub1);

    // Addresses should be different
    assert_ne!(addr0, addr1);
}

#[test]
fn test_derive_multiple_accounts() {
    let wallet = HdWallet::new(WordCount::Words12);
    let accounts = wallet.derive_accounts(5).unwrap();

    assert_eq!(accounts.len(), 5);
}

#[test]
fn test_deterministic_derivation() {
    let phrase = "test walk nut penalty hip pave soap entry language right filter choice";
    let wallet1 = HdWallet::from_mnemonic(phrase).unwrap();
    let wallet2 = HdWallet::from_mnemonic(phrase).unwrap();

    let key1 = wallet1.derive_account(0).unwrap();
    let key2 = wallet2.derive_account(0).unwrap();

    // Same mnemonic should produce same keys
    assert_eq!(key1.to_bytes(), key2.to_bytes());
}
