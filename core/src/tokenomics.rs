use std::time::{SystemTime, Duration};
use std::ops::{Add, Sub, Mul, Div, AddAssign};
use std::iter::Sum;
use crate::triangle::{Triangle, TriangleId, PublicKey};

pub const TOTAL_SUPPLY: u64 = 1_000_000_000; // 1 billion TRIN tokens
pub const DECIMALS: u8 = 18;

// A simple representation of a token amount.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TokenAmount(u64);

impl TokenAmount {
    pub fn zero() -> Self {
        TokenAmount(0)
    }

    pub fn from_f64(val: f64) -> Self {
        TokenAmount((val * 10f64.powi(DECIMALS as i32)) as u64)
    }

    pub fn as_f64(&self) -> f64 {
        self.0 as f64 / 10f64.powi(DECIMALS as i32)
    }

    pub fn as_u64(&self) -> u64 {
        self.0
    }
}

// Implement standard arithmetic operators for TokenAmount.
impl Add for TokenAmount {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        TokenAmount(self.0 + other.0)
    }
}

impl AddAssign for TokenAmount {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl Sum for TokenAmount {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(TokenAmount::zero(), |a, b| a + b)
    }
}

impl Sub for TokenAmount {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        TokenAmount(self.0 - other.0)
    }
}

impl Mul<u64> for TokenAmount {
    type Output = Self;
    fn mul(self, rhs: u64) -> Self {
        TokenAmount(self.0 * rhs)
    }
}

impl Div<u64> for TokenAmount {
    type Output = Self;
    fn div(self, rhs: u64) -> Self {
        TokenAmount(self.0 / rhs)
    }
}

#[derive(Debug, Clone)]
pub struct TrinityToken {
    pub symbol: String,        // "TRIN"
    pub total_supply: TokenAmount,
    pub circulating_supply: TokenAmount,
    pub staked_supply: TokenAmount,
    pub governance_reserve: TokenAmount,
}

#[derive(Debug, Clone)]
pub struct FractalRewards {
    pub base_reward: TokenAmount,
    pub subdivision_multiplier: f64,  // 0.618 (golden ratio)
    pub max_subdivision_rewards: u8,   // 12 levels
}

impl FractalRewards {
    /// Calculate reward for triangle at specific subdivision level
    pub fn reward_for_level(&self, level: u8) -> TokenAmount {
        if level > self.max_subdivision_rewards {
            return TokenAmount::zero();
        }

        let multiplier = self.subdivision_multiplier.powi(level as i32);
        TokenAmount::from_f64(self.base_reward.as_f64() * multiplier)
    }

    /// Calculate total possible rewards for a triangle tree
    pub fn total_tree_rewards(&self, max_level: u8) -> TokenAmount {
        (0..=max_level)
            .map(|level| {
                let level_reward = self.reward_for_level(level);
                let triangles_at_level = 3u64.pow(level as u32);
                level_reward * triangles_at_level
            })
            .sum()
    }
}

#[derive(Debug, Clone)]
pub struct GeometricStakePool {
    pub triangle_id: TriangleId,
    pub total_staked: TokenAmount,
    pub stakers: std::collections::HashMap<PublicKey, StakeInfo>,
    pub reward_rate: f64,  // APY based on geometric properties
    pub lock_period: Duration,
}

impl GeometricStakePool {
    /// Calculate APY based on triangle properties
    pub fn calculate_apy(&self, triangle: &Triangle) -> f64 {
        let base_apy = 0.08; // 8% base
        let area_bonus = (triangle.area() / 1000.0).min(0.12); // Up to 12% area bonus
        let level_bonus = (triangle.subdivision_level as f64) * 0.01; // 1% per level

        base_apy + area_bonus + level_bonus
    }

    /// Distribute rewards to stakers proportionally
    pub fn distribute_rewards(&mut self, total_rewards: TokenAmount) {
        for (_staker_key, stake_info) in &mut self.stakers {
            let proportion = stake_info.amount.as_f64() / self.total_staked.as_f64();
            let reward = TokenAmount::from_f64(total_rewards.as_f64() * proportion);
            stake_info.pending_rewards += reward;
        }
    }
}

#[derive(Debug, Clone)]
pub struct StakeInfo {
    pub amount: TokenAmount,
    pub stake_time: SystemTime,
    pub lock_end_time: SystemTime,
    pub pending_rewards: TokenAmount,
}

/// Calculate voting power based on token balance, owned triangles, and stake duration.
pub fn calculate_voting_power(
    token_balance: TokenAmount,
    owned_triangles: &[Triangle],
    stake_duration: Duration,
) -> u64 {
    let base_power = token_balance.as_u64() / 10u64.pow(DECIMALS as u32);

    // Geometric bonus: area of owned triangles
    let geometric_bonus = owned_triangles.iter()
        .map(|t| t.area() as u64)
        .sum::<u64>() / 1000; // Scale down

    // Time bonus: longer stakes get more power
    let time_multiplier = (stake_duration.as_secs() as f64 / (365.0 * 24.0 * 3600.0)).min(2.0); // Max 2x for 2+ years

    ((base_power + geometric_bonus) as f64 * (1.0 + time_multiplier * 0.5)) as u64
}
