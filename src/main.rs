use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};
use secp256k1::{Secp256k1, SecretKey, PublicKey, Message, ecdsa::Signature, Scalar};
use rand::{thread_rng, RngCore};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Transaction {
    sender: PublicKey,
    recipient: PublicKey, 
    ephemeral_pub_key: PublicKey, 
    amount: u64,
    signature: Option<Signature>,
}

impl Transaction {
    fn new(sender: PublicKey, recipient: PublicKey, ephemeral_pub_key: PublicKey, amount: u64) -> Self {
        Transaction {
            sender,
            recipient,
            ephemeral_pub_key,
            amount,
            signature: None,
        }
    }

    fn sign(&mut self, secret_key: &SecretKey) {
        let secp = Secp256k1::new();
        let message_str = format!("{}{}{}{}", self.sender, self.recipient, self.ephemeral_pub_key, self.amount);
        let mut hasher = Sha256::new();
        hasher.update(message_str.as_bytes());
        let hash = hasher.finalize();
        
        let message = Message::from_digest(hash.into());
        self.signature = Some(secp.sign_ecdsa(&message, secret_key));
    }
}

#[derive(Debug)]
struct Wallet {
    secret_key: SecretKey,
    public_key: PublicKey,
}

impl Wallet {
    fn new() -> Self {
        let secp = Secp256k1::new();
        let (secret_key, public_key) = secp.generate_keypair(&mut thread_rng());
        Wallet { secret_key, public_key }
    }

    fn generate_stealth_address(&self, bob_pub_key: &PublicKey) -> (PublicKey, PublicKey) {
        let secp = Secp256k1::new();
        let mut rng = thread_rng();
        let mut r_bytes = [0u8; 32];
        rng.fill_bytes(&mut r_bytes);
        
        let r_key = SecretKey::from_slice(&r_bytes).unwrap();
        let r_pub = PublicKey::from_secret_key(&secp, &r_key);
        
        // s = r * Bob_PubKey
        let shared_secret = bob_pub_key.mul_tweak(&secp, &Scalar::from(r_key).into()).unwrap();
        
        let stealth_pub_key = shared_secret.combine(&bob_pub_key).unwrap();
        
        (stealth_pub_key, r_pub)
    }

    fn scan_stealth_address(&self, tx: &Transaction) -> bool {
        let secp = Secp256k1::new();
        // s = Bob_PrivKey * Ephemeral_Pub_Key
        let shared_secret = tx.ephemeral_pub_key.mul_tweak(&secp, &Scalar::from(self.secret_key).into()).unwrap();
        
        let expected_stealth_pub_key = shared_secret.combine(&self.public_key).unwrap();
        
        expected_stealth_pub_key == tx.recipient
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Block {
    index: u64,
    timestamp: u64,
    transactions: Vec<Transaction>,
    previous_hash: String,
    hash: String,
    nonce: u64,
}

impl Block {
    fn new(index: u64, transactions: Vec<Transaction>, previous_hash: String) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_secs();

        let mut block = Block {
            index,
            timestamp,
            transactions,
            previous_hash,
            hash: String::new(),
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    fn calculate_hash(&self) -> String {
        let input = format!("{:?}{}{}{}{:?}", self.index, self.timestamp, self.previous_hash, self.nonce, self.transactions);
        let mut hasher = Sha256::new();
        hasher.update(input);
        format!("{:x}", hasher.finalize())
    }

    fn mine(&mut self, difficulty: usize) {
        let target = "0".repeat(difficulty);
        while &self.hash[..difficulty] != target {
            self.nonce += 1;
            self.hash = self.calculate_hash();
        }
        println!("Block mined! Hash: {}", self.hash);
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wallet_a = Wallet::new();
    let wallet_b = Wallet::new();

    let (stealth_addr, ephemeral_pub_key) = wallet_a.generate_stealth_address(&wallet_b.public_key);
    
    let mut tx = Transaction::new(wallet_a.public_key, stealth_addr, ephemeral_pub_key, 50);
    tx.sign(&wallet_a.secret_key);
    
    let is_mine = wallet_b.scan_stealth_address(&tx);
    println!("Is transaction mine? {}", is_mine);

    Ok(())
}
