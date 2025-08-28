// This is the main library file for the Rust SDK.
// It will export the public modules and types.

// Note: This assumes a `core` crate exists at the same level.
// In a real workspace, you would add `trinitychain-core` to the dependencies.
extern crate trinitychain_core as core;

pub mod client;
pub mod utils;

// Re-export key types for convenience.
pub use client::Client;
pub use core::triangle::{Triangle, Point};
pub use core::transactions::Transaction;
pub use core::consensus::GeometricProof;
