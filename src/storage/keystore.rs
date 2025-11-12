use crate::error::{Result, SignetError};
use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use rand::RngCore;
use scrypt::{Params as ScryptParams, scrypt};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const SCRYPT_N: u32 = 32768; // CPU/memory cost parameter
const SCRYPT_R: u32 = 8; // Block size parameter
const SCRYPT_P: u32 = 1; // Parallelization parameter

/// Encrypted keystore following Web3 Secret Storage Definition
#[derive(Debug, Serialize, Deserialize)]
pub struct Keystore {
    pub address: String,
    pub crypto: CryptoParams,
    pub id: String,
    pub version: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CryptoParams {
    pub cipher: String,
    pub ciphertext: String,
    pub cipherparams: CipherParams,
    pub kdf: String,
    pub kdfparams: KdfParams,
    pub mac: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CipherParams {
    pub iv: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KdfParams {
    pub dklen: usize,
    pub n: u32,
    pub r: u32,
    pub p: u32,
    pub salt: String,
}

impl Keystore {
    #[allow(dead_code)]
    /// Create a new encrypted keystore
    pub fn new(private_key: &[u8], password: &str, address: &str) -> Result<Self> {
        // Generate random salt
        let mut salt = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut salt);

        // Derive encryption key using scrypt
        let mut derived_key = [0u8; 32];
        let params = ScryptParams::new(SCRYPT_N.ilog2() as u8, SCRYPT_R, SCRYPT_P, 32)
            .map_err(|e| SignetError::KeystoreError(e.to_string()))?;

        scrypt(password.as_bytes(), &salt, &params, &mut derived_key)
            .map_err(|_| SignetError::EncryptionError)?;

        // Use first 16 bytes as encryption key, last 16 for MAC
        let _encryption_key = &derived_key[..16];

        // Generate random IV
        let mut iv = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut iv);

        // Encrypt private key using AES-256-GCM
        let cipher =
            Aes256Gcm::new_from_slice(&derived_key).map_err(|_| SignetError::EncryptionError)?;

        //Use GenericArray directly to avoid deprecated from_slice
        let nonce = Nonce::from(iv); // or Nonce::from_slice(&iv) if using slice

        let ciphertext = cipher
            .encrypt(&nonce, private_key)
            .map_err(|_| SignetError::EncryptionError)?;

        // Calculate MAC
        let mac = Self::calculate_mac(&derived_key[16..], &ciphertext);

        // Generate UUID
        let id = uuid::Uuid::new_v4().to_string();

        Ok(Keystore {
            address: address.to_string(),
            crypto: CryptoParams {
                cipher: "aes-256-gcm".to_string(),
                ciphertext: hex::encode(&ciphertext),
                cipherparams: CipherParams {
                    iv: hex::encode(iv),
                },
                kdf: "scrypt".to_string(),
                kdfparams: KdfParams {
                    dklen: 32,
                    n: SCRYPT_N,
                    r: SCRYPT_R,
                    p: SCRYPT_P,
                    salt: hex::encode(salt),
                },
                mac: hex::encode(mac),
            },
            id,
            version: 3,
        })
    }

    /// Decrypt keystore and return private key
    pub fn decrypt(&self, password: &str) -> Result<Vec<u8>> {
        // Derive key using scrypt
        let salt = hex::decode(&self.crypto.kdfparams.salt)?;
        let mut derived_key = [0u8; 32];

        let params = ScryptParams::new(
            self.crypto.kdfparams.n.ilog2() as u8,
            self.crypto.kdfparams.r,
            self.crypto.kdfparams.p,
            self.crypto.kdfparams.dklen,
        )
        .map_err(|e| SignetError::KeystoreError(e.to_string()))?;

        scrypt(password.as_bytes(), &salt, &params, &mut derived_key)
            .map_err(|_| SignetError::DecryptionError)?;

        // Verify MAC
        let ciphertext = hex::decode(&self.crypto.ciphertext)?;
        let expected_mac = Self::calculate_mac(&derived_key[16..], &ciphertext);
        let actual_mac = hex::decode(&self.crypto.mac)?;

        if expected_mac != actual_mac.as_slice() {
            return Err(SignetError::DecryptionError);
        }

        // Decrypt
        let cipher =
            Aes256Gcm::new_from_slice(&derived_key).map_err(|_| SignetError::DecryptionError)?;

        let iv_bytes = hex::decode(&self.crypto.cipherparams.iv)?;

        // Convert slice into array safely
        let nonce_array: [u8; 12] = iv_bytes
            .try_into()
            .map_err(|_| SignetError::DecryptionError)?;

        // Construct Nonce directly
        let nonce = Nonce::from(nonce_array);

        let plaintext = cipher
            .decrypt(&nonce, ciphertext.as_ref())
            .map_err(|_| SignetError::DecryptionError)?;

        Ok(plaintext)
    }

    /// Save keystore to file
    pub fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    /// Load keystore from file
    pub fn load(path: &Path) -> Result<Self> {
        let json = fs::read_to_string(path)?;
        let keystore: Keystore = serde_json::from_str(&json)?;
        Ok(keystore)
    }

    /// Calculate MAC for verification
    fn calculate_mac(key: &[u8], ciphertext: &[u8]) -> Vec<u8> {
        use sha3::{Digest, Keccak256};
        let mut hasher = Keccak256::new();
        hasher.update(key);
        hasher.update(ciphertext);
        hasher.finalize().to_vec()
    }
}
