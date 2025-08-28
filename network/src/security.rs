use crate::p2p::NodeId;
use std::collections::HashMap;

// A simple structure for network security management.
pub struct NetworkSecurity {
    // A simple reputation system for peers.
    peer_reputations: HashMap<NodeId, i32>,
    // A list of banned peers.
    banned_peers: Vec<NodeId>,
}

impl NetworkSecurity {
    pub fn new() -> Self {
        Self {
            peer_reputations: HashMap::new(),
            banned_peers: Vec::new(),
        }
    }

    // Report a misbehaving peer.
    pub fn report_peer(&mut self, node_id: NodeId, score_deduction: i32) {
        let reputation = self.peer_reputations.entry(node_id).or_insert(100);
        *reputation -= score_deduction;

        if *reputation <= 0 {
            self.ban_peer(node_id);
        }
    }

    // Ban a peer from the network.
    fn ban_peer(&mut self, node_id: NodeId) {
        if !self.banned_peers.contains(&node_id) {
            println!("Banning peer {}", node_id);
            self.banned_peers.push(node_id);
            // In a real implementation, this would also disconnect from the peer.
        }
    }

    // Check if a peer is banned.
    pub fn is_banned(&self, node_id: &NodeId) -> bool {
        self.banned_peers.contains(node_id)
    }
}
