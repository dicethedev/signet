use signet::crypto::{generate_private_key, derive_public_key};
use signet::address::Address;

#[test]
fn test_address_from_public_key() {
    let key = generate_private_key();
     let pub_key = derive_public_key(&key);
    let address = Address::from_public_key(&pub_key);

    assert_eq!(address.as_bytes().len(), 20);
    assert!(address.to_hex().starts_with("0x"));
    assert_eq!(address.to_hex().len(), 42); // 0x + 40 chars
}

#[test]
fn test_address_from_hex() {
    let hex = "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb";
    let address = Address::from_hex(hex).unwrap();
    assert_eq!(address.to_hex().to_lowercase(), hex.to_lowercase());
}

#[test]
fn test_checksum() {
    let address = Address::from_hex("0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed").unwrap();
    let checksummed = address.to_checksum();
    assert_eq!(checksummed, "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
}

#[test]
fn test_verify_checksum() {
    assert!(Address::verify_checksum(
        "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"
    ));
    assert!(!Address::verify_checksum(
        "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed"
    )); // all lowercase
}
