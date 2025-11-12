use clap::{Parser, Subcommand};
use signet::wallet::{HdWalletManager, Wallet};
use signet::address::{Address};
use signet::hdwallet::{WordCount};
use signet::transactions::{Eip1559Transaction, LegacyTransaction};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "signet")]
#[command(about = "Ethereum wallet and signer", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a new wallet
    New {
        /// Save to keystore file
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Generate a new HD wallet
    Hd {
        /// Number of words in mnemonic (12, 15, 18, 21, 24)
        #[arg(short, long, default_value = "12")]
        words: usize,

        /// Number of accounts to derive
        #[arg(short, long, default_value = "1")]
        accounts: u32,
    },

    /// Recover wallet from mnemonic
    Recover {
        /// Mnemonic phrase
        mnemonic: String,

        /// Account index to derive
        #[arg(short, long, default_value = "0")]
        index: u32,
    },

    /// Import wallet from private key
    Import {
        /// Private key (hex)
        private_key: String,

        /// Save to keystore file
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Load wallet from keystore
    Load {
        /// Keystore file path
        path: PathBuf,
    },

    /// Sign a message
    Sign {
        /// Message to sign
        message: String,

        /// Private key (hex) or keystore path
        #[arg(short, long)]
        key: String,
    },

    /// Verify a signature
    Verify {
        /// Message
        message: String,

        /// Signature (hex)
        signature: String,

        /// Address to verify against
        address: String,
    },

    /// Get address from private key
    Address {
        /// Private key (hex)
        private_key: String,
    },

    /// Create and sign a transaction
    Tx {
        /// Recipient address
        to: String,

        /// Amount in wei
        value: String,

        /// Nonce
        #[arg(short, long)]
        nonce: u64,

        /// Gas price (gwei) for legacy transaction
        #[arg(long)]
        gas_price: Option<u128>,

        /// Max fee per gas (gwei) for EIP-1559
        #[arg(long)]
        max_fee: Option<u128>,

        /// Max priority fee per gas (gwei) for EIP-1559
        #[arg(long)]
        max_priority_fee: Option<u128>,

        /// Gas limit
        #[arg(short, long, default_value = "21000")]
        gas_limit: u64,

        /// Chain ID
        #[arg(short, long, default_value = "1")]
        chain_id: u64,

        /// Private key (hex)
        #[arg(short, long)]
        key: String,

        /// Transaction data (hex)
        #[arg(short, long)]
        data: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { output } => {
            let wallet = Wallet::new();
            println!("✨ New wallet generated!");
            println!("Address: {}", wallet.address());
            println!("Private Key: {}", wallet.private_key_hex());

            if let Some(path) = output {
                let password = read_password("Enter password to encrypt keystore: ");
                match wallet.save_keystore(&path, &password) {
                    Ok(_) => println!("Keystore saved to: {}", path.display()),
                    Err(e) => eprintln!("Error saving keystore: {}", e),
                }
            }
        }

        Commands::Hd { words, accounts } => {
            let word_count = match words {
                12 => WordCount::Words12,
                15 => WordCount::Words15,
                18 => WordCount::Words18,
                21 => WordCount::Words21,
                24 => WordCount::Words24,
                _ => {
                    eprintln!("Invalid word count. Use 12, 15, 18, 21, or 24");
                    return;
                }
            };

            let manager = HdWalletManager::new(word_count);
            println!("✨ HD Wallet generated!");
            println!("Mnemonic: {}", manager.mnemonic());
            println!("⚠️  SAVE THIS MNEMONIC SECURELY!\n");

            match manager.derive_wallets(accounts) {
                Ok(wallets) => {
                    for (i, wallet) in wallets.iter().enumerate() {
                        println!("Account {}: {}", i, wallet.address());
                    }
                }
                Err(e) => eprintln!("Error deriving wallets: {}", e),
            }
        }

        Commands::Recover { mnemonic, index } => match HdWalletManager::from_mnemonic(&mnemonic) {
            Ok(manager) => match manager.derive_wallet(index) {
                Ok(wallet) => {
                    println!("✨ Wallet recovered!");
                    println!("Address: {}", wallet.address());
                    println!("Private Key: {}", wallet.private_key_hex());
                }
                Err(e) => eprintln!("Error deriving wallet: {}", e),
            },
            Err(e) => eprintln!("Invalid mnemonic: {}", e),
        },

        Commands::Import {
            private_key,
            output,
        } => match Wallet::from_private_key_hex(&private_key) {
            Ok(wallet) => {
                println!("Wallet imported!");
                println!("Address: {}", wallet.address());

                if let Some(path) = output {
                    let password = read_password("Enter password to encrypt keystore: ");
                    match wallet.save_keystore(&path, &password) {
                        Ok(_) => println!("Keystore saved to: {}", path.display()),
                        Err(e) => eprintln!("Error saving keystore: {}", e),
                    }
                }
            }
            Err(e) => eprintln!("Invalid private key: {}", e),
        },

        Commands::Load { path } => {
            let password = read_password("Enter keystore password: ");
            match Wallet::from_keystore(&path, &password) {
                Ok(wallet) => {
                    println!("Wallet loaded!");
                    println!("Address: {}", wallet.address());
                }
                Err(e) => eprintln!("Error loading keystore: {}", e),
            }
        }

        Commands::Sign { message, key } => {
            let wallet = if key.starts_with("0x") || key.len() == 64 {
                // It's a private key
                match Wallet::from_private_key_hex(&key) {
                    Ok(w) => w,
                    Err(e) => {
                        eprintln!("Invalid private key: {}", e);
                        return;
                    }
                }
            } else {
                // It's a keystore path
                let password = read_password("Enter keystore password: ");
                match Wallet::from_keystore(&PathBuf::from(key), &password) {
                    Ok(w) => w,
                    Err(e) => {
                        eprintln!("Error loading keystore: {}", e);
                        return;
                    }
                }
            };

            match wallet.sign_message_hex(message.as_bytes()) {
                Ok(signature) => {
                    println!("✨ Message signed!");
                    println!("Signature: {}", signature);
                }
                Err(e) => eprintln!("Error signing message: {}", e),
            }
        }

        Commands::Verify {
            message,
            signature,
            address,
        } => {
            let sig = match hex::decode(signature.strip_prefix("0x").unwrap_or(&signature)) {
                Ok(bytes) if bytes.len() == 65 => {
                    let mut sig = [0u8; 65];
                    sig.copy_from_slice(&bytes);
                    sig
                }
                _ => {
                    eprintln!("Invalid signature format");
                    return;
                }
            };

            match signet::crypto::recover_public_key(message.as_bytes(), &sig) {
                Ok(pub_key) => {
                    let recovered_address = Address::from_public_key(&pub_key);
                    let expected_address = match Address::from_hex(&address) {
                        Ok(addr) => addr,
                        Err(e) => {
                            eprintln!("❌ Invalid address: {}", e);
                            return;
                        }
                    };

                    if recovered_address == expected_address {
                        println!("✅ Signature is valid!");
                    } else {
                        println!("❌ Signature is invalid!");
                        println!("Expected: {}", expected_address);
                        println!("Got: {}", recovered_address);
                    }
                }
                Err(e) => eprintln!("❌ Error verifying signature: {}", e),
            }
        }

        Commands::Address { private_key } => match Wallet::from_private_key_hex(&private_key) {
            Ok(wallet) => {
                println!("Address: {}", wallet.address());
            }
            Err(e) => eprintln!("Invalid private key: {}", e),
        },

        Commands::Tx {
            to,
            value,
            nonce,
            gas_price,
            max_fee,
            max_priority_fee,
            gas_limit,
            chain_id,
            key,
            data,
        } => {
            let wallet = match Wallet::from_private_key_hex(&key) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("Invalid private key: {}", e);
                    return;
                }
            };

            let to_address = match Address::from_hex(&to) {
                Ok(addr) => addr,
                Err(e) => {
                    eprintln!("Invalid recipient address: {}", e);
                    return;
                }
            };

            let value_wei: u128 = match value.parse() {
                Ok(v) => v,
                Err(_) => {
                    eprintln!("Invalid value");
                    return;
                }
            };
            //transaction_data
            let tx_data = if let Some(d) = data {
                match hex::decode(d.strip_prefix("0x").unwrap_or(&d)) {
                    Ok(bytes) => bytes,
                    Err(_) => {
                        eprintln!("Invalid data hex");
                        return;
                    }
                }
            } else {
                vec![]
            };

            let signed = if let Some(gp) = gas_price {
                // Legacy transaction
                let tx = LegacyTransaction::new(
                    nonce,
                    gp * 1_000_000_000, // Convert gwei to wei
                    gas_limit,
                    Some(to_address),
                    value_wei,
                    tx_data,
                    chain_id,
                );
                wallet.sign_legacy_transaction(&tx)
            } else if let (Some(max_fee), Some(max_priority)) = (max_fee, max_priority_fee) {
                // EIP-1559 transaction
                let tx = Eip1559Transaction::new(
                    chain_id,
                    nonce,
                    max_priority * 1_000_000_000,
                    max_fee * 1_000_000_000,
                    gas_limit,
                    Some(to_address),
                    value_wei,
                    tx_data,
                );
                wallet.sign_eip1559_transaction(&tx)
            } else {
                eprintln!(
                    "Specify either --gas-price (legacy) or both --max-fee and --max-priority-fee (EIP-1559)"
                );
                return;
            };

            match signed {
                Ok(tx) => {
                    println!("✨ Transaction signed!");
                    println!("Hash: {}", tx.hash_hex());
                    println!("Raw: 0x{}", hex::encode(tx.serialize()));
                }
                Err(e) => eprintln!("Error signing transaction: {}", e),
            }
        }
    }
}

fn read_password(prompt: &str) -> String {
    rpassword::prompt_password(prompt).unwrap_or_default()
}
