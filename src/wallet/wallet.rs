use k256::ecdsa::SigningKey;
use std::path::Path;
use crate::address::Address;
use crate::crypto::{generate_private_key, derive_public_key, sign_message, verify_signature, signing_key_from_bytes};
use crate::error::{Result};
use crate::storage::Keystore;
use crate::hdwallet::{HdWallet, WordCount};
use crate::transactions::{LegacyTransaction, Eip1559Transaction, SignedTransaction};

/// Main wallet struct
#[derive(Debug, Clone)]
pub struct Wallet {
    signing_key: SigningKey,
    address: Address,
}

impl Wallet {
    /// Create a new wallet with a random private key
    pub fn new() -> Self {
        let signing_key = generate_private_key();
        let public_key = derive_public_key(&signing_key);
        let address = Address::from_public_key(&public_key);

        Wallet {
            signing_key,
            address,
        }
    }

    /// Create wallet from private key bytes
    pub fn from_private_key(private_key: &[u8]) -> Result<Self> {
        let signing_key = signing_key_from_bytes(private_key)?;
        let public_key = derive_public_key(&signing_key);
        let address = Address::from_public_key(&public_key);

        Ok(Wallet {
            signing_key,
            address,
        })
    }

    /// Create wallet from private key hex string
    pub fn from_private_key_hex(hex: &str) -> Result<Self> {
        let hex = hex.strip_prefix("0x").unwrap_or(hex);
        let bytes = hex::decode(hex)?;
        Self::from_private_key(&bytes)
    }

    /// Create wallet from encrypted keystore file
    pub fn from_keystore(path: &Path, password: &str) -> Result<Self> {
        let keystore = Keystore::load(path)?;
        let private_key = keystore.decrypt(password)?;
        Self::from_private_key(&private_key)
    }

    /// Get the wallet's address
    pub fn address(&self) -> Address {
        self.address
    }

    /// Get the private key as bytes
    pub fn private_key_bytes(&self) -> Vec<u8> {
        self.signing_key.to_bytes().to_vec()
    }

    /// Get the private key as hex string
    pub fn private_key_hex(&self) -> String {
        format!("0x{}", hex::encode(self.private_key_bytes()))
    }

    /// Get the public key bytes
    pub fn public_key_bytes(&self) -> Vec<u8> {
        let public_key = derive_public_key(&self.signing_key);
        crate::crypto::public_key_bytes(&public_key)
    }

    /// Sign a message (EIP-191 personal_sign format)
    pub fn sign_message(&self, message: &[u8]) -> Result<[u8; 65]> {
        sign_message(&self.signing_key, message)
    }

    /// Sign a message and return hex string
    pub fn sign_message_hex(&self, message: &[u8]) -> Result<String> {
        let signature = self.sign_message(message)?;
        Ok(format!("0x{}", hex::encode(signature)))
    }

    /// Verify a signature
    pub fn verify_signature(&self, message: &[u8], signature: &[u8; 65]) -> Result<bool> {
        let public_key = derive_public_key(&self.signing_key);
        verify_signature(&public_key, message, signature)
    }

    /// Sign a legacy transaction
    pub fn sign_legacy_transaction(&self, tx: &LegacyTransaction) -> Result<SignedTransaction> {
        tx.sign(&self.signing_key)
    }

    /// Sign an EIP-1559 transaction
    pub fn sign_eip1559_transaction(&self, tx: &Eip1559Transaction) -> Result<SignedTransaction> {
        tx.sign(&self.signing_key)
    }

    /// Save wallet to encrypted keystore file
    pub fn save_keystore(&self, path: &Path, password: &str) -> Result<()> {
        let private_key = self.private_key_bytes();
        let keystore = Keystore::new(&private_key, password, &self.address.to_hex())?;
        keystore.save(path)
    }

    /// Export wallet as JSON keystore string
    pub fn to_keystore_json(&self, password: &str) -> Result<String> {
        let private_key = self.private_key_bytes();
        let keystore = Keystore::new(&private_key, password, &self.address.to_hex())?;
        Ok(serde_json::to_string_pretty(&keystore)?)
    }
}

impl Default for Wallet {
    fn default() -> Self {
        Self::new()
    }
}

/// HD Wallet Manager for managing multiple accounts
#[derive(Debug, Clone)]
pub struct HdWalletManager {
    hd_wallet: HdWallet,
}

impl HdWalletManager {
    /// Create a new HD wallet with random mnemonic
    pub fn new(word_count: WordCount) -> Self {
        let hd_wallet = HdWallet::new(word_count);
        HdWalletManager { hd_wallet }
    }

    /// Create HD wallet from existing mnemonic
    pub fn from_mnemonic(phrase: &str) -> Result<Self> {
        let hd_wallet = HdWallet::from_mnemonic(phrase)?;
        Ok(HdWalletManager { hd_wallet })
    }

    /// Create HD wallet from mnemonic with passphrase
    pub fn from_mnemonic_with_passphrase(phrase: &str, passphrase: &str) -> Result<Self> {
        let hd_wallet = HdWallet::from_mnemonic_with_passphrase(phrase, passphrase)?;
        Ok(HdWalletManager { hd_wallet })
    }

    /// Get the mnemonic phrase
    pub fn mnemonic(&self) -> String {
        self.hd_wallet.mnemonic_phrase()
    }

    /// Derive a wallet at account index
    pub fn derive_wallet(&self, index: u32) -> Result<Wallet> {
        let signing_key = self.hd_wallet.derive_account(index)?;
        let public_key = derive_public_key(&signing_key);
        let address = Address::from_public_key(&public_key);

        Ok(Wallet {
            signing_key,
            address,
        })
    }

    /// Derive multiple wallets
    pub fn derive_wallets(&self, count: u32) -> Result<Vec<Wallet>> {
        (0..count)
            .map(|i| self.derive_wallet(i))
            .collect()
    }

    /// Derive wallet at custom derivation path
    pub fn derive_wallet_at_path(&self, path: &str) -> Result<Wallet> {
        let signing_key = self.hd_wallet.derive_key(path)?;
        let public_key = derive_public_key(&signing_key);
        let address = Address::from_public_key(&public_key);

        Ok(Wallet {
            signing_key,
            address,
        })
    }
}