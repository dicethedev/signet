use signet::crypto::{generate_private_key, derive_public_key, public_key_bytes};
use signet::crypto::{sign_message, verify_signature, recover_public_key};

#[test]
fn test_key_generation() {
    let key = generate_private_key();
    let pub_key = derive_public_key(&key);
    assert_eq!(public_key_bytes(&pub_key).len(), 65);
}

#[test]
fn test_sign_and_verify() {
    let key = generate_private_key();
    let pub_key = derive_public_key(&key);
    let message = b"Hello, Ethereum!";

    let signature = sign_message(&key, message).unwrap();
    assert!(verify_signature(&pub_key, message, &signature).unwrap());
}

#[test]
fn test_recover_public_key() {
    let key = generate_private_key();
    let pub_key = derive_public_key(&key);
    let message = b"Hello, Ethereum!";

    let signature = sign_message(&key, message).unwrap();
    let recovered = recover_public_key(message, &signature).unwrap();

    assert_eq!(public_key_bytes(&pub_key), public_key_bytes(&recovered));
}
