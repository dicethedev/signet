use signet::storage::{Keystore};

#[test]
fn test_encrypt_decrypt() {
    let private_key = b"test_private_key_32_bytes_long!!";
    let password = "test_password";
    let address = "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb";

    let keystore = Keystore::new(private_key, password, address).unwrap();
    let decrypted = keystore.decrypt(password).unwrap();

    assert_eq!(private_key, decrypted.as_slice());
}

#[test]
fn test_wrong_password() {
    let private_key = b"test_private_key_32_bytes_long!!";
    let password = "test_password";
    let address = "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb";

    let keystore = Keystore::new(private_key, password, address).unwrap();
    let result = keystore.decrypt("wrong_password");

    assert!(result.is_err());
}
