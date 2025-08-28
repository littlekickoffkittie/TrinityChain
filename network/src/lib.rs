// This is the main library file for the network crate.
// It will export the public modules.

// Note: This assumes a `core` crate exists at the same level.
// In a real workspace, you would add `trinitychain-core` to the dependencies.
extern crate trinitychain_core as core;

pub mod p2p;
pub mod sync;
pub mod security;
pub mod discovery;
pub mod gossip;
