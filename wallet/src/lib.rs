// This is the main library file for the wallet crate.
// It will export the public modules.

// Note: This assumes a `core` crate exists at the same level.
// In a real workspace, you would add `trinitychain-core` to the dependencies.
extern crate trinitychain_core as core;

pub mod hd_keys;
pub mod transaction_builder;
pub mod multi_sig;
pub mod hardware;
pub mod encryption;
