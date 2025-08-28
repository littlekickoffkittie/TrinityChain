use crate::core::transactions::Transaction;
use crate::core::tokenomics::TokenAmount;
use crate::core::triangle::{TriangleId, PublicKey};
use std::time::Duration;

// A builder for creating transactions.
pub struct TransactionBuilder {
    from: PublicKey,
    fee: TokenAmount,
}

impl TransactionBuilder {
    pub fn new(from: PublicKey, fee: TokenAmount) -> Self {
        Self { from, fee }
    }

    // Build a token transfer transaction.
    pub fn transfer(self, to: PublicKey, amount: TokenAmount) -> Transaction {
        Transaction::Transfer {
            from: self.from,
            to,
            amount,
            fee: self.fee,
        }
    }

    // Build a triangle transfer transaction.
    pub fn transfer_triangle(self, to: PublicKey, triangle_id: TriangleId, price: Option<TokenAmount>) -> Transaction {
        Transaction::TriangleTransfer {
            from: self.from,
            to,
            triangle_id,
            price,
            fee: self.fee,
        }
    }

    // Build a stake tokens transaction.
    pub fn stake_tokens(self, pool_id: TriangleId, amount: TokenAmount, lock_duration: Duration) -> Transaction {
        Transaction::StakeTokens {
            staker: self.from,
            pool_id,
            amount,
            lock_duration,
        }
    }
}
