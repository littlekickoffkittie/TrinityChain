use crate::chain::Hash;
use crate::transactions::Transaction;

// A simple Merkle tree implementation.
pub struct MerkleTree {
    root: Hash,
    leaves: Vec<Hash>,
}

impl MerkleTree {
    pub fn new(transactions: &[Transaction]) -> Self {
        let leaves: Vec<Hash> = transactions.iter().map(|tx| tx.hash()).collect();
        let root = Self::build_merkle_root(&leaves);

        Self {
            root,
            leaves,
        }
    }

    pub fn root(&self) -> &Hash {
        &self.root
    }

    fn build_merkle_root(leaves: &[Hash]) -> Hash {
        if leaves.is_empty() {
            return [0u8; 32];
        }
        if leaves.len() == 1 {
            return leaves[0];
        }

        let mut next_level = Vec::new();
        let mut i = 0;
        while i < leaves.len() {
            let left = leaves[i];
            let right = if i + 1 < leaves.len() { leaves[i + 1] } else { left }; // Duplicate last leaf if odd number

            let mut combined = Vec::new();
            combined.extend_from_slice(&left);
            combined.extend_from_slice(&right);

            let mut hash = [0u8; 32];
            let digest = blake3::hash(&combined);
            hash.copy_from_slice(digest.as_bytes());
            next_level.push(hash);

            i += 2;
        }

        Self::build_merkle_root(&next_level)
    }
}

// A simple hash function for transactions to be used in the Merkle tree.
impl Transaction {
    pub fn hash(&self) -> Hash {
        let mut bytes = Vec::new();
        // A real implementation would serialize the transaction enum properly.
        // This is a simplified version for demonstration.
        match self {
            Transaction::Transfer { from, to, amount, fee } => {
                bytes.extend_from_slice(from);
                bytes.extend_from_slice(to);
                bytes.extend_from_slice(&amount.to_be_bytes());
                bytes.extend_from_slice(&fee.to_be_bytes());
            },
            _ => {
                // Handle other transaction types
            }
        }

        let mut hash = [0u8; 32];
        let digest = blake3::hash(&bytes);
        hash.copy_from_slice(digest.as_bytes());
        hash
    }
}
