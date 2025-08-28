use crate::triangle::{TriangleId, PublicKey};
use crate::tokenomics::TokenAmount;
use std::time::Duration;

// Define placeholder types for missing components.
pub type SubdivisionType = u8;
pub type ProposalId = u64;
pub type Vote = bool;

#[derive(Debug, Clone)]
pub enum Transaction {
    Transfer {
        from: PublicKey,
        to: PublicKey,
        amount: TokenAmount,
        fee: TokenAmount,
    },
    TriangleTransfer {
        from: PublicKey,
        to: PublicKey,
        triangle_id: TriangleId,
        price: Option<TokenAmount>,
        fee: TokenAmount,
    },
    TriangleSubdivision {
        owner: PublicKey,
        triangle_id: TriangleId,
        subdivision_type: SubdivisionType,
        fee: TokenAmount,
    },
    StakeTokens {
        staker: PublicKey,
        pool_id: TriangleId,
        amount: TokenAmount,
        lock_duration: Duration,
    },
    GovernanceVote {
        voter: PublicKey,
        proposal_id: ProposalId,
        vote: Vote,
        voting_power: u64,
    },
}
