use crate::crypto::signing_key_from_bytes;
use crate::error::{Result, SignetError};
use bip39::Mnemonic;
use coins_bip32::{
    path::DerivationPath,
    xkeys::{XPub},
};
use k256::Scalar;
use k256::ecdsa::SigningKey;
use k256::elliptic_curve::PrimeField;
use std::str::FromStr;

/// Standard Ethereum derivation path: m/44'/60'/0'/0
pub const ETH_DERIVATION_PATH: &str = "m/44'/60'/0'/0";

/// HD Wallet for hierarchical deterministic key derivation
#[derive(Debug, Clone)]
pub struct HdWallet {
    mnemonic: Mnemonic,
    seed: Vec<u8>,
}

/// Number of words in mnemonic phrase
#[derive(Debug, Clone, Copy)]
pub enum WordCount {
    Words12,
    Words15,
    Words18,
    Words21,
    Words24,
}

impl HdWallet {
    /// Generate a new HD wallet with random mnemonic
    pub fn new(word_count: WordCount) -> Self {
        use rand::RngCore;

        // Calculate entropy size based on word count
        // 12 words = 128 bits, 15 = 160, 18 = 192, 21 = 224, 24 = 256
        let entropy_bits = match word_count {
            WordCount::Words12 => 128,
            WordCount::Words15 => 160,
            WordCount::Words18 => 192,
            WordCount::Words21 => 224,
            WordCount::Words24 => 256,
        };

        let entropy_bytes = entropy_bits / 8;
        let mut entropy = vec![0u8; entropy_bytes];
        rand::thread_rng().fill_bytes(&mut entropy);

        let mnemonic =
            Mnemonic::from_entropy(&entropy).expect("Failed to generate mnemonic from entropy");

        let seed = mnemonic.to_seed("").to_vec();

        HdWallet { mnemonic, seed }
    }

    /// Create HD wallet from existing mnemonic phrase
    pub fn from_mnemonic(phrase: &str) -> Result<Self> {
        let mnemonic = Mnemonic::parse_in_normalized(bip39::Language::English, phrase)
            .map_err(|_| SignetError::InvalidMnemonic)?;

        let seed = mnemonic.to_seed("").to_vec();

        Ok(HdWallet { mnemonic, seed })
    }

    /// Create HD wallet from mnemonic with custom passphrase
    pub fn from_mnemonic_with_passphrase(phrase: &str, passphrase: &str) -> Result<Self> {
        let mnemonic = Mnemonic::parse_in_normalized(bip39::Language::English, phrase)
            .map_err(|_| SignetError::InvalidMnemonic)?;

        let seed = mnemonic.to_seed(passphrase).to_vec();

        Ok(HdWallet { mnemonic, seed })
    }

    /// Get the mnemonic phrase
    pub fn mnemonic_phrase(&self) -> String {
        self.mnemonic.to_string()
    }

    /// Get the seed bytes
    pub fn seed(&self) -> &[u8] {
        &self.seed
    }

    /// Derive a private key at the given derivation path
    pub fn derive_key(&self, path: &str) -> Result<SigningKey> {
        // Parse the derivation path
        let derivation_path = DerivationPath::from_str(path)
            .map_err(|e| SignetError::InvalidDerivationPath(e.to_string()))?;

        // Start with master key from seed
        let mut key_bytes = self.derive_master_key()?;
        let mut chain_code = self.derive_master_chain_code()?;

        // Derive each level in the path
        for child_number in derivation_path.iter() {
            let (new_key, new_chain) = self.derive_child(&key_bytes, &chain_code, *child_number)?;
            key_bytes = new_key;
            chain_code = new_chain;
        }

        signing_key_from_bytes(&key_bytes)
    }

    /// Derive master key from seed (BIP32)
    fn derive_master_key(&self) -> Result<[u8; 32]> {
        use hmac::{Hmac, Mac};
        use sha2::Sha512;

        type HmacSha512 = Hmac<Sha512>;

        let mut mac = HmacSha512::new_from_slice(b"Bitcoin seed")
            .map_err(|_| SignetError::InvalidDerivationPath("Failed to create HMAC".to_string()))?;
        mac.update(&self.seed);
        let result = mac.finalize().into_bytes();

        let mut key = [0u8; 32];
        key.copy_from_slice(&result[0..32]);
        Ok(key)
    }

    /// Derive master chain code from seed (BIP32)
    fn derive_master_chain_code(&self) -> Result<[u8; 32]> {
        use hmac::{Hmac, Mac};
        use sha2::Sha512;

        type HmacSha512 = Hmac<Sha512>;

        let mut mac = HmacSha512::new_from_slice(b"Bitcoin seed")
            .map_err(|_| SignetError::InvalidDerivationPath("Failed to create HMAC".to_string()))?;
        mac.update(&self.seed);
        let result = mac.finalize().into_bytes();

        let mut chain_code = [0u8; 32];
        chain_code.copy_from_slice(&result[32..64]);
        Ok(chain_code)
    }

    /// Derive child key using BIP32 (CKD function)
    fn derive_child(
        &self,
        parent_key: &[u8; 32],
        chain_code: &[u8; 32],
        child_number: u32,
    ) -> Result<([u8; 32], [u8; 32])> {
        use hmac::{Hmac, Mac};
        use sha2::Sha512;

        type HmacSha512 = Hmac<Sha512>;

        let mut mac = HmacSha512::new_from_slice(chain_code)
            .map_err(|_| SignetError::InvalidDerivationPath("Failed to create HMAC".to_string()))?;

        let hardened = child_number >= 0x80000000;

        if hardened {
            mac.update(&[0x00]);
            mac.update(parent_key);
        } else {
            let parent_signing_key = signing_key_from_bytes(parent_key)?;
            let parent_verifying_key = parent_signing_key.verifying_key();
            let parent_pubkey = parent_verifying_key.to_encoded_point(true); // compressed
            mac.update(parent_pubkey.as_bytes());
        }

        mac.update(&child_number.to_be_bytes());
        let result = mac.finalize().into_bytes();

        // Split into tweak and new chain code
        let mut tweak = [0u8; 32];
        tweak.copy_from_slice(&result[0..32]);

        let mut new_chain_code = [0u8; 32];
        new_chain_code.copy_from_slice(&result[32..64]);

        let parent_scalar = Scalar::from_repr_vartime((*parent_key).into()).ok_or(
            SignetError::InvalidDerivationPath("Invalid parent key".to_string()),
        )?;

        let tweak_scalar = Scalar::from_repr_vartime(tweak.into()).ok_or(
            SignetError::InvalidDerivationPath("Invalid tweak".to_string()),
        )?;

        let child_scalar = parent_scalar + tweak_scalar;

        if bool::from(child_scalar.is_zero()) {
            return Err(SignetError::InvalidDerivationPath(
                "Invalid child key (zero)".to_string(),
            ));
        }

        let mut child_key = [0u8; 32];
        child_key.copy_from_slice(&child_scalar.to_bytes());

        Ok((child_key, new_chain_code))
    }

    /// Derive a key at standard Ethereum path with account index
    /// Path: m/44'/60'/0'/0/{index}
    pub fn derive_account(&self, index: u32) -> Result<SigningKey> {
        let path = format!("{}/{}", ETH_DERIVATION_PATH, index);
        self.derive_key(&path)
    }

    /// Derive multiple accounts
    pub fn derive_accounts(&self, count: u32) -> Result<Vec<SigningKey>> {
        (0..count).map(|i| self.derive_account(i)).collect()
    }

    /// Get extended public key at path
    pub fn extended_public_key(&self, path: &str) -> Result<XPub> {
        // Derive the private key at the path
        let signing_key = self.derive_key(path)?;

        // Get the public key
        let verifying_key = signing_key.verifying_key();
        let public_key_compressed = verifying_key.to_encoded_point(true);

        // For simplicity, we'll create a basic XPub structure
        // In a full implementation, you'd track depth, fingerprint, etc.
        let derivation_path = DerivationPath::from_str(path)
            .map_err(|e| SignetError::InvalidDerivationPath(e.to_string()))?;

        // Get chain code for this path
        let mut chain_code = self.derive_master_chain_code()?;
        let mut key_bytes = self.derive_master_key()?;

        for child_number in derivation_path.iter() {
            let (new_key, new_chain) = self.derive_child(&key_bytes, &chain_code, *child_number)?;
            key_bytes = new_key;
            chain_code = new_chain;
        }

        // Build extended public key manually
        // Format: version(4) + depth(1) + fingerprint(4) + child(4) + chain(32) + pubkey(33)
        let mut xpub_bytes = Vec::with_capacity(78);

        // Version bytes for mainnet xpub (0x0488B21E)
        xpub_bytes.extend_from_slice(&[0x04, 0x88, 0xB2, 0x1E]);

        // Depth (number of derivations)
        xpub_bytes.push(derivation_path.iter().count() as u8);

        // Parent fingerprint (4 bytes) - simplified, use zeros
        xpub_bytes.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);

        // Child number (last in path, or 0 for master)
        let child_num = derivation_path.iter().last().copied().unwrap_or(0);
        xpub_bytes.extend_from_slice(&child_num.to_be_bytes());

        // Chain code
        xpub_bytes.extend_from_slice(&chain_code);

        // Public key (compressed)
        xpub_bytes.extend_from_slice(public_key_compressed.as_bytes());

        // Calculate checksum (double SHA-256)
        use sha2::{Digest, Sha256};
        let hash1 = Sha256::digest(&xpub_bytes);
        let hash2 = Sha256::digest(&hash1);
        xpub_bytes.extend_from_slice(&hash2[0..4]);

        // Encode to base58
        let xpub_str = bs58::encode(&xpub_bytes).into_string();

        // Parse back to XPub
        XPub::from_str(&xpub_str)
            .map_err(|e| SignetError::InvalidDerivationPath(format!("Failed to parse xpub: {}", e)))
    }
}
