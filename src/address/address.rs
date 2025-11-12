use k256::ecdsa::VerifyingKey;
use crate::crypto::{public_key_bytes, keccak256};
use crate::error::{Result, SignetError};

/// Ethereum address (20 bytes)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address([u8; 20]);

impl Address {
    /// Create address from bytes
    pub fn from_bytes(bytes: [u8; 20]) -> Self {
        Address(bytes)
    }

    /// Create address from hex string (with or without 0x prefix)
    pub fn from_hex(hex: &str) -> Result<Self> {
        let hex = hex.strip_prefix("0x").unwrap_or(hex);
        
        if hex.len() != 40 {
            return Err(SignetError::InvalidAddress(
                "Address must be 40 hex characters".to_string()
            ));
        }
        
        let bytes = hex::decode(hex)
            .map_err(|_| SignetError::InvalidAddress("Invalid hex".to_string()))?;
        
        let mut address = [0u8; 20];
        address.copy_from_slice(&bytes);
        
        Ok(Address(address))
    }

    /// Derive address from public key
    pub fn from_public_key(verifying_key: &VerifyingKey) -> Self {
        let pub_key_bytes = public_key_bytes(verifying_key);
        
        // Skip the first byte (0x04 prefix for uncompressed key)
        let hash = keccak256(&pub_key_bytes[1..]);
        
        // Take last 20 bytes
        let mut address = [0u8; 20];
        address.copy_from_slice(&hash[12..]);
        
        Address(address)
    }

    /// Get raw bytes
    pub fn as_bytes(&self) -> &[u8; 20] {
        &self.0
    }

    /// Convert to hex string with 0x prefix
    pub fn to_hex(&self) -> String {
        format!("0x{}", hex::encode(self.0))
    }

    /// Convert to checksummed address (EIP-55)
    pub fn to_checksum(&self) -> String {
        let hex = hex::encode(self.0);
        let hash = hex::encode(keccak256(hex.as_bytes()));
        
        let mut result = String::from("0x");
        
        for (i, c) in hex.chars().enumerate() {
            if c.is_ascii_digit() {
                result.push(c);
            } else {
                // If hash digit >= 8, uppercase the letter
                let hash_char = hash.chars().nth(i).unwrap();
                if hash_char >= '8' {
                    result.push(c.to_ascii_uppercase());
                } else {
                    result.push(c);
                }
            }
        }
        
        result
    }

    /// Verify checksum (EIP-55)
    pub fn verify_checksum(address: &str) -> bool {
        if let Ok(addr) = Address::from_hex(address) {
            let checksummed = addr.to_checksum();
            address == checksummed
        } else {
            false
        }
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_checksum())
    }
}