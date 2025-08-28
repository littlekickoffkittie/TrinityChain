use crate::p2p::{P2PNetwork, P2PMessage, NodeId};
use crate::core::transactions::Transaction;
use crate::core::chain::Block;
use std::collections::HashSet;

// A simplified gossip protocol implementation.
pub struct GossipProtocol {
    network: P2PNetwork,
    // A set of seen message hashes to prevent re-broadcasting.
    seen_messages: HashSet<Vec<u8>>,
}

impl GossipProtocol {
    pub fn new(network: P2PNetwork) -> Self {
        Self {
            network,
            seen_messages: HashSet::new(),
        }
    }

    // Broadcast a transaction to the network.
    pub async fn broadcast_transaction(&mut self, transaction: Transaction) {
        let message = P2PMessage::TransactionBroadcast { transactions: vec![transaction] };
        let serialized_message = bincode::serialize(&message).unwrap();

        // A simple hash of the message to check for duplicates.
        let message_hash = blake3::hash(&serialized_message).as_bytes().to_vec();

        if !self.seen_messages.contains(&message_hash) {
            self.seen_messages.insert(message_hash);
            if let Err(e) = self.network.broadcast(message).await {
                eprintln!("Failed to broadcast transaction: {:?}", e);
            }
        }
    }

    // Broadcast a new block to the network.
    pub async fn broadcast_block(&mut self, block: Block) {
        // In a real implementation, the geometric proof would be part of the block or a separate message.
        let proof = crate::core::consensus::GeometricProof {
            challenge_id: 0,
            subdivision_steps: vec![],
            resulting_triangles: vec![],
            proof_hash: [0; 32],
            nonce: 0,
        };
        let message = P2PMessage::BlockProposal { block, geometric_proof: proof };
        let serialized_message = bincode::serialize(&message).unwrap();
        let message_hash = blake3::hash(&serialized_message).as_bytes().to_vec();

        if !self.seen_messages.contains(&message_hash) {
            self.seen_messages.insert(message_hash);
            if let Err(e) = self.network.broadcast(message).await {
                eprintln!("Failed to broadcast block: {:?}", e);
            }
        }
    }
}
