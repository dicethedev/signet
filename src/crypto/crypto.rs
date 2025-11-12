use crate::error::{Result, SignetError};
use k256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Verifier};
use rand::rngs::OsRng;
use sha3::{Digest, Keccak256};
// Use sign_prehash_recoverable to get both signature and recovery id
use k256::ecdsa::RecoveryId;

/// Generate a random private key
pub fn generate_private_key() -> SigningKey {
    SigningKey::random(&mut OsRng)
}

/// Create a SigningKey from raw bytes
pub fn signing_key_from_bytes(bytes: &[u8]) -> Result<SigningKey> {
    SigningKey::from_slice(bytes).map_err(|_| SignetError::InvalidPrivateKey)
}

/// Get the public key from a private key
pub fn derive_public_key(signing_key: &SigningKey) -> VerifyingKey {
    *signing_key.verifying_key()
}

/// Get uncompressed public key bytes (65 bytes: 0x04 + x + y)
pub fn public_key_bytes(verifying_key: &VerifyingKey) -> Vec<u8> {
    verifying_key.to_encoded_point(false).as_bytes().to_vec()
}

/// Sign a message hash using EIP-191 personal_sign format
/// Message is prefixed with "\x19Ethereum Signed Message:\n{len}"
pub fn sign_message(signing_key: &SigningKey, message: &[u8]) -> Result<[u8; 65]> {
    let prefixed_message = eth_message(message);
    let message_hash = keccak256(&prefixed_message);

    let (signature, recovery_id): (Signature, RecoveryId) = signing_key
        .sign_prehash_recoverable(&message_hash)
        .map_err(|_| SignetError::InvalidSignature)?;

    let signature_bytes = signature.to_bytes();

    // Combine r, s, and v into 65-byte signature
    let mut sig = [0u8; 65];
    sig[..64].copy_from_slice(&signature_bytes);
    sig[64] = recovery_id.to_byte();

    Ok(sig)
}

/// Sign a raw hash (for transactions)
pub fn sign_hash(signing_key: &SigningKey, hash: &[u8; 32]) -> Result<[u8; 65]> {
    let (signature, recovery_id): (Signature, RecoveryId) = signing_key
        .sign_prehash_recoverable(hash)
        .map_err(|_| SignetError::InvalidSignature)?;

    let signature_bytes = signature.to_bytes();

    let mut sig = [0u8; 65];
    sig[..64].copy_from_slice(&signature_bytes);
    sig[64] = recovery_id.to_byte();

    Ok(sig)
}

/// Verify a signature against a message and public key
pub fn verify_signature(
    verifying_key: &VerifyingKey,
    message: &[u8],
    signature: &[u8; 65],
) -> Result<bool> {
    let prefixed_message = eth_message(message);
    let message_hash = keccak256(&prefixed_message);

    // Extract r and s from signature (first 64 bytes)
    let signature =
        Signature::from_slice(&signature[..64]).map_err(|_| SignetError::InvalidSignature)?;

    Ok(verifying_key.verify(&message_hash, &signature).is_ok())
}

/// Recover public key from signature and message
pub fn recover_public_key(message: &[u8], signature: &[u8; 65]) -> Result<VerifyingKey> {
    let prefixed_message = eth_message(message);
    let message_hash = keccak256(&prefixed_message);

    recover_public_key_from_hash(&message_hash, signature)
}

/// Recover public key from hash and signature
pub fn recover_public_key_from_hash(hash: &[u8; 32], signature: &[u8; 65]) -> Result<VerifyingKey> {
    use k256::ecdsa::RecoveryId;
    use k256::ecdsa::Signature;

    let recovery_id = RecoveryId::from_byte(signature[64]).ok_or(SignetError::InvalidSignature)?;

    let signature =
        Signature::from_slice(&signature[..64]).map_err(|_| SignetError::InvalidSignature)?;

    VerifyingKey::recover_from_prehash(hash, &signature, recovery_id)
        .map_err(|_| SignetError::InvalidSignature)
}

/// Create Ethereum personal_sign message format
fn eth_message(message: &[u8]) -> Vec<u8> {
    let mut eth_message = format!("\x19Ethereum Signed Message:\n{}", message.len()).into_bytes();
    eth_message.extend_from_slice(message);
    eth_message
}

/// Keccak256 hash
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak256::new();
    hasher.update(data);
    let result = hasher.finalize();
    result.into()
}
