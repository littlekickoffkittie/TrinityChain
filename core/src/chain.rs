use crate::consensus::{GeometricProof};
use crate::transactions::Transaction;

// Define placeholder types for missing components.
pub type Hash = [u8; 32];
pub type Signature = Vec<u8>;

#[derive(Debug, Clone)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
    pub geometric_proof: Option<GeometricProof>,
    pub merkle_root: Hash,
    pub state_root: Hash,
}

#[derive(Debug, Clone)]
pub struct BlockHeader {
    pub version: u32,
    pub previous_hash: Hash,
    pub timestamp: u64,
    pub height: u64,
    pub geometric_score: f64,
    pub validator_signature: Signature,
    pub nonce: u64,
}

impl BlockHeader {
    // A simple hashing function for the header.
    pub fn hash(&self) -> Hash {
        // In a real implementation, this would use a proper cryptographic hash function.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&self.version.to_be_bytes());
        bytes.extend_from_slice(&self.previous_hash);
        bytes.extend_from_slice(&self.timestamp.to_be_bytes());
        bytes.extend_from_slice(&self.height.to_be_bytes());
        bytes.extend_from_slice(&self.geometric_score.to_be_bytes());
        bytes.extend_from_slice(&self.validator_signature);
        bytes.extend_from_slice(&self.nonce.to_be_bytes());

        let mut hash = [0u8; 32];
        let digest = blake3::hash(&bytes);
        hash.copy_from_slice(digest.as_bytes());
        hash
    }
}
