use signet::address::{Address};
use signet::crypto::{generate_private_key};
use signet::transactions::{LegacyTransaction, Eip1559Transaction};

#[test]
fn test_legacy_transaction_sign() {
    let key = generate_private_key();
    let to = Address::from_hex("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb").unwrap();

    let tx = LegacyTransaction::transfer(
        to,
        1_000_000_000_000_000_000, // 1 ETH in wei
        0,
        21_000_000_000, // 21 gwei
        21_000,
        1, // mainnet
    );

    let signed = tx.sign(&key).unwrap();
    assert_eq!(signed.serialize().len() > 0, true);
}

#[test]
fn test_eip1559_transaction_sign() {
    let key = generate_private_key();
    let to = Address::from_hex("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb").unwrap();

    let tx = Eip1559Transaction::transfer(
        to,
        1_000_000_000_000_000_000,
        0,
        2_000_000_000,  // 2 gwei tip
        30_000_000_000, // 30 gwei max
        21_000,
        1,
    );

    let signed = tx.sign(&key).unwrap();
    assert_eq!(signed.serialize().len() > 0, true);
}
