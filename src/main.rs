use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};
use secp256k1::{Secp256k1, SecretKey, PublicKey, Message, ecdsa::Signature};
use rand::thread_rng;
use serde::{Serialize, Deserialize};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Transaction {
    sender: PublicKey,
    recipient: PublicKey,
    amount: u64,
    signature: Option<Signature>,
}

impl Transaction {
    fn new(sender: PublicKey, recipient: PublicKey, amount: u64) -> Self {
        Transaction {
            sender,
            recipient,
            amount,
            signature: None,
        }
    }

    fn sign(&mut self, secret_key: &SecretKey) {
        let secp = Secp256k1::new();
        let message_str = format!("{}{}{}", self.sender, self.recipient, self.amount);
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

async fn start_server(addr: &str) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(addr).await?;
    println!("Node listening on {}", addr);

    loop {
        let (mut socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            let mut buf = [0; 1024];
            if let Ok(n) = socket.read(&mut buf).await {
                if n > 0 {
                    let msg = String::from_utf8_lossy(&buf[..n]);
                    println!("Received: {}", msg);
                    let _ = socket.write_all(b"Block received").await;
                }
            }
        });
    }
}

async fn send_block(addr: &str, block: &Block) -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(addr).await?;
    let serialized = serde_json::to_string(block)?;
    stream.write_all(serialized.as_bytes()).await?;
    println!("Sent block to {}", addr);
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    
    // จำลองการรัน Node (ถ้ามี argument จะเป็น Client ถ้าไม่มีจะเป็น Server)
    if args.len() > 1 && args[1] == "client" {
        let wallet_a = Wallet::new();
        let mut tx = Transaction::new(wallet_a.public_key, wallet_a.public_key, 10);
        let mut block = Block::new(1, vec![tx], "prev_hash".to_string());
        
        send_block("127.0.0.1:8080", &block).await?;
    } else {
        start_server("127.0.0.1:8080").await?;
    }

    Ok(())
}
