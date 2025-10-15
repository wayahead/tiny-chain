use crate::{ProofOfWork, Transaction};

use bincode::serde::{encode_to_vec, decode_from_slice};
use sled::IVec;
use serde::{Serialize, Deserialize};
use std::convert::TryFrom;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Block {
    transactions: Vec<Transaction>,
    timestamp: i64,
    nonce: i64,
    height: usize,
    pre_block_hash: String,
    hash: String,
}

impl Block {
    pub fn new(txs: &[Transaction], pre_block_hash: String, height: usize) -> Block {
        let mut block = Block {
            transactions: txs.to_vec(),
            timestamp: crate::current_timestamp(),
            nonce: 0,
            height,
            pre_block_hash,
            hash: String::new(),
        };

        let pow = ProofOfWork::new(block.clone());
        let (nonce, hash) = pow.run();

        block.nonce = nonce;
        block.hash = hash;

        block
    }

    pub fn deserialize(bytes: &[u8]) -> Block {
        let config = bincode::config::standard();
        let (block, _len): (Block, usize) = decode_from_slice(bytes, config).unwrap();

        block
    }

    pub fn serialize(&self) -> Vec<u8> {
        let config = bincode::config::standard();
        let bytes: Vec<u8> = encode_to_vec(self, config).unwrap();

        bytes
    }

    pub fn generate_genesis_block(transaction: &Transaction) -> Block {
        let transactions = vec![transaction.clone()];

        Block::new(&transactions, String::from("None"), 0)
    }

    pub fn hash_transactions(&self) -> Vec<u8> {
        let mut hashes = vec![];
        for transaction in &self.transactions {
            hashes.extend(transaction.get_id());
        }

        crate::sha256_digest(hashes.as_slice())
    }

    pub fn get_transactions(&self) -> &[Transaction] {
        self.transactions.as_slice()
    }

    pub fn get_pre_block_hash(&self) -> String {
        self.pre_block_hash.clone()
    }

    pub fn get_hash(&self) -> &str {
        self.hash.as_str()
    }

    pub fn get_hash_bytes(&self) -> Vec<u8> {
        self.hash.as_bytes().to_vec()
    }

    pub fn get_timestamp(&self) -> i64 {
        self.timestamp
    }

    pub fn get_height(&self) -> usize {
        self.height
    }
}

impl From<Block> for IVec {
    fn from(block: Block) -> Self {
        let config = bincode::config::standard();
        let encoded: Vec<u8> = encode_to_vec(block, config).expect("failed to serialize Block");

        IVec::from(encoded)
    }
}

impl TryFrom<IVec> for Block {
    type Error = bincode::error::DecodeError;

    fn try_from(ivec: IVec) -> Result<Self, Self::Error> {
        let config = bincode::config::standard();

        decode_from_slice(&ivec, config).map(|(decoded, _len)| decoded)
    }
}
