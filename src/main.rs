use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};
use secp256k1::{Secp256k1, SecretKey, PublicKey, Message, ecdsa::Signature, Scalar};
use rand::{thread_rng, RngCore};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Commitment(PublicKey);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Transaction {
    sender: PublicKey,
    recipient: PublicKey, 
    ephemeral_pub_key: PublicKey, 
    commitment: Commitment, 
    signature: Option<Signature>,
}

impl Transaction {
    fn create_commitment(amount: u64, blinding_factor: [u8; 32]) -> Commitment {
        let secp = Secp256k1::new();
        let r = Scalar::from_be_bytes(blinding_factor).unwrap();
        // แปลง u64 เป็น [u8; 32] เพื่อสร้าง Scalar
        let mut v_bytes = [0u8; 32];
        v_bytes[24..32].copy_from_slice(&amount.to_be_bytes());
        let v = Scalar::from_be_bytes(v_bytes).unwrap();
        
        let h = PublicKey::from_secret_key(&secp, &SecretKey::from_slice(&[1u8; 32]).unwrap());
        let g = PublicKey::from_secret_key(&secp, &SecretKey::from_slice(&[2u8; 32]).unwrap());
        
        let v_h = h.mul_tweak(&secp, &v.into()).unwrap();
        let r_g = g.mul_tweak(&secp, &r.into()).unwrap();
        
        Commitment(v_h.combine(&r_g).unwrap())
    }

    fn new(sender: PublicKey, recipient: PublicKey, ephemeral_pub_key: PublicKey, amount: u64, blinding_factor: [u8; 32]) -> Self {
        Transaction {
            sender,
            recipient,
            ephemeral_pub_key,
            commitment: Self::create_commitment(amount, blinding_factor),
            signature: None,
        }
    }

    fn sign(&mut self, secret_key: &SecretKey) {
        let secp = Secp256k1::new();
        let message_str = format!("{:?}{:?}{:?}{:?}", self.sender, self.recipient, self.ephemeral_pub_key, self.commitment);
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
        
        let shared_secret = bob_pub_key.mul_tweak(&secp, &Scalar::from(r_key).into()).unwrap();
        let stealth_pub_key = shared_secret.combine(&bob_pub_key).unwrap();
        
        (stealth_pub_key, r_pub)
    }

    fn scan_stealth_address(&self, tx: &Transaction) -> bool {
        let secp = Secp256k1::new();
        let shared_secret = tx.ephemeral_pub_key.mul_tweak(&secp, &Scalar::from(self.secret_key).into()).unwrap();
        
        let expected_stealth_pub_key = shared_secret.combine(&self.public_key).unwrap();
        
        expected_stealth_pub_key == tx.recipient
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wallet_a = Wallet::new();
    let wallet_b = Wallet::new();

    let (stealth_addr, ephemeral_pub_key) = wallet_a.generate_stealth_address(&wallet_b.public_key);
    
    let mut blinding_factor = [0u8; 32];
    thread_rng().fill_bytes(&mut blinding_factor);

    let mut tx = Transaction::new(wallet_a.public_key, stealth_addr, ephemeral_pub_key, 50, blinding_factor);
    tx.sign(&wallet_a.secret_key);
    
    let is_mine = wallet_b.scan_stealth_address(&tx);
    println!("Is transaction mine? {}", is_mine);
    println!("Transaction Commitment: {:?}", tx.commitment);

    Ok(())
}
