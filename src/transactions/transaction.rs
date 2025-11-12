use k256::ecdsa::SigningKey;
use rlp::{RlpStream};
use crate::address::Address;
use crate::crypto::{sign_hash, keccak256};
use crate::error::{Result};

/// Ethereum transaction types
#[derive(Debug, Clone)]
pub enum Transaction {
    Legacy(LegacyTransaction),
    Eip1559(Eip1559Transaction),
}

/// Legacy Ethereum transaction (pre-EIP-1559)
#[derive(Debug, Clone)]
pub struct LegacyTransaction {
    pub nonce: u64,
    pub gas_price: u128,
    pub gas_limit: u64,
    pub to: Option<Address>,
    pub value: u128,
    pub data: Vec<u8>,
    pub chain_id: u64,
}

/// EIP-1559 transaction
#[derive(Debug, Clone)]
pub struct Eip1559Transaction {
    pub chain_id: u64,
    pub nonce: u64,
    pub max_priority_fee_per_gas: u128,
    pub max_fee_per_gas: u128,
    pub gas_limit: u64,
    pub to: Option<Address>,
    pub value: u128,
    pub data: Vec<u8>,
    pub access_list: Vec<AccessListItem>,
}

#[derive(Debug, Clone)]
pub struct AccessListItem {
    pub address: Address,
    pub storage_keys: Vec<[u8; 32]>,
}

/// Signed transaction
#[derive(Debug, Clone)]
pub struct SignedTransaction {
    pub transaction: Transaction,
    pub signature: TransactionSignature,
}

#[derive(Debug, Clone)]
pub struct TransactionSignature {
    pub v: u64,
    pub r: [u8; 32],
    pub s: [u8; 32],
}

impl LegacyTransaction {
    /// Create a new legacy transaction
    pub fn new(
        nonce: u64,
        gas_price: u128,
        gas_limit: u64,
        to: Option<Address>,
        value: u128,
        data: Vec<u8>,
        chain_id: u64,
    ) -> Self {
        LegacyTransaction {
            nonce,
            gas_price,
            gas_limit,
            to,
            value,
            data,
            chain_id,
        }
    }

    /// Create a simple ETH transfer transaction
    pub fn transfer(
        to: Address,
        value: u128,
        nonce: u64,
        gas_price: u128,
        gas_limit: u64,
        chain_id: u64,
    ) -> Self {
        Self::new(nonce, gas_price, gas_limit, Some(to), value, vec![], chain_id)
    }

    /// RLP encode for signing
    pub fn rlp_encode(&self) -> Vec<u8> {
        let mut stream = RlpStream::new();
        stream.begin_list(9);
        
        stream.append(&self.nonce);
        stream.append(&encode_u128(self.gas_price));
        stream.append(&self.gas_limit);
        
        if let Some(to) = self.to {
            stream.append(&to.as_bytes().as_ref());
        } else {
            stream.append_empty_data();
        }
        
        stream.append(&encode_u128(self.value));
        stream.append(&self.data);
        stream.append(&self.chain_id);
        stream.append(&0u8);
        stream.append(&0u8);
        
        stream.out().to_vec()
    }

    /// Sign the transaction
    pub fn sign(&self, signing_key: &SigningKey) -> Result<SignedTransaction> {
        let rlp = self.rlp_encode();
        let hash = keccak256(&rlp);
        let signature = sign_hash(signing_key, &hash)?;
        
        // Extract r, s, v
        let mut r = [0u8; 32];
        let mut s = [0u8; 32];
        r.copy_from_slice(&signature[..32]);
        s.copy_from_slice(&signature[32..64]);
        let recovery_id = signature[64];
        
        // EIP-155: v = chain_id * 2 + 35 + recovery_id
        let v = self.chain_id * 2 + 35 + recovery_id as u64;
        
        Ok(SignedTransaction {
            transaction: Transaction::Legacy(self.clone()),
            signature: TransactionSignature { v, r, s },
        })
    }
}

impl Eip1559Transaction {
    /// Create a new EIP-1559 transaction
    pub fn new(
        chain_id: u64,
        nonce: u64,
        max_priority_fee_per_gas: u128,
        max_fee_per_gas: u128,
        gas_limit: u64,
        to: Option<Address>,
        value: u128,
        data: Vec<u8>,
    ) -> Self {
        Eip1559Transaction {
            chain_id,
            nonce,
            max_priority_fee_per_gas,
            max_fee_per_gas,
            gas_limit,
            to,
            value,
            data,
            access_list: vec![],
        }
    }

    /// Create a simple ETH transfer transaction
    pub fn transfer(
        to: Address,
        value: u128,
        nonce: u64,
        max_priority_fee_per_gas: u128,
        max_fee_per_gas: u128,
        gas_limit: u64,
        chain_id: u64,
    ) -> Self {
        Self::new(
            chain_id,
            nonce,
            max_priority_fee_per_gas,
            max_fee_per_gas,
            gas_limit,
            Some(to),
            value,
            vec![],
        )
    }

    /// RLP encode for signing
    pub fn rlp_encode(&self) -> Vec<u8> {
        let mut stream = RlpStream::new();
        stream.begin_list(9);
        
        stream.append(&self.chain_id);
        stream.append(&self.nonce);
        stream.append(&encode_u128(self.max_priority_fee_per_gas));
        stream.append(&encode_u128(self.max_fee_per_gas));
        stream.append(&self.gas_limit);
        
        if let Some(to) = self.to {
            stream.append(&to.as_bytes().as_ref());
        } else {
            stream.append_empty_data();
        }
        
        stream.append(&encode_u128(self.value));
        stream.append(&self.data);
        
        // Access list
        stream.begin_list(self.access_list.len());
        for item in &self.access_list {
            stream.begin_list(2);
            stream.append(&item.address.as_bytes().as_ref());
            stream.begin_list(item.storage_keys.len());
            for key in &item.storage_keys {
                stream.append(&key.as_ref());
            }
        }
        
        stream.out().to_vec()
    }

    /// Sign the transaction
    pub fn sign(&self, signing_key: &SigningKey) -> Result<SignedTransaction> {
        let rlp = self.rlp_encode();
        let mut payload = vec![0x02]; // EIP-1559 transaction type
        payload.extend_from_slice(&rlp);
        
        let hash = keccak256(&payload);
        let signature = sign_hash(signing_key, &hash)?;
        
        let mut r = [0u8; 32];
        let mut s = [0u8; 32];
        r.copy_from_slice(&signature[..32]);
        s.copy_from_slice(&signature[32..64]);
        let v = signature[64] as u64;
        
        Ok(SignedTransaction {
            transaction: Transaction::Eip1559(self.clone()),
            signature: TransactionSignature { v, r, s },
        })
    }
}

impl SignedTransaction {
    /// Serialize to raw transaction bytes for broadcasting
    pub fn serialize(&self) -> Vec<u8> {
        match &self.transaction {
            Transaction::Legacy(tx) => self.serialize_legacy(tx),
            Transaction::Eip1559(tx) => self.serialize_eip1559(tx),
        }
    }

    fn serialize_legacy(&self, tx: &LegacyTransaction) -> Vec<u8> {
        let mut stream = RlpStream::new();
        stream.begin_list(9);
        
        stream.append(&tx.nonce);
        stream.append(&encode_u128(tx.gas_price));
        stream.append(&tx.gas_limit);
        
        if let Some(to) = tx.to {
            stream.append(&to.as_bytes().as_ref());
        } else {
            stream.append_empty_data();
        }
        
        stream.append(&encode_u128(tx.value));
        stream.append(&tx.data);
        stream.append(&self.signature.v);
        stream.append(&self.signature.r.as_ref());
        stream.append(&self.signature.s.as_ref());
        
        stream.out().to_vec()
    }

    fn serialize_eip1559(&self, tx: &Eip1559Transaction) -> Vec<u8> {
        let mut stream = RlpStream::new();
        stream.begin_list(12);
        
        stream.append(&tx.chain_id);
        stream.append(&tx.nonce);
        stream.append(&encode_u128(tx.max_priority_fee_per_gas));
        stream.append(&encode_u128(tx.max_fee_per_gas));
        stream.append(&tx.gas_limit);
        
        if let Some(to) = tx.to {
            stream.append(&to.as_bytes().as_ref());
        } else {
            stream.append_empty_data();
        }
        
        stream.append(&encode_u128(tx.value));
        stream.append(&tx.data);
        
        // Access list
        stream.begin_list(tx.access_list.len());
        for item in &tx.access_list {
            stream.begin_list(2);
            stream.append(&item.address.as_bytes().as_ref());
            stream.begin_list(item.storage_keys.len());
            for key in &item.storage_keys {
                stream.append(&key.as_ref());
            }
        }
        
        stream.append(&self.signature.v);
        stream.append(&self.signature.r.as_ref());
        stream.append(&self.signature.s.as_ref());
        
        let mut result = vec![0x02]; // Transaction type
        result.extend_from_slice(&stream.out());
        result
    }

    /// Get transaction hash
    pub fn hash(&self) -> [u8; 32] {
        keccak256(&self.serialize())
    }

    /// Get transaction hash as hex string
    pub fn hash_hex(&self) -> String {
        format!("0x{}", hex::encode(self.hash()))
    }
}

/// Helper to encode u128 as minimal bytes
fn encode_u128(value: u128) -> Vec<u8> {
    if value == 0 {
        return vec![0];
    }
    
    let bytes = value.to_be_bytes();
    let start = bytes.iter().position(|&b| b != 0).unwrap_or(0);
    bytes[start..].to_vec()
}

