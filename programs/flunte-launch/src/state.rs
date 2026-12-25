use anchor_lang::prelude::*;

use crate::constants::{MAX_NAME_LEN, MAX_SYMBOL_LEN, MAX_URI_LEN};

#[account]
#[derive(InitSpace)]
pub struct Platform {
    /// Can change the operator, and the fee claimer of future launches.
    pub admin: Pubkey,
    pub pending_admin: Option<Pubkey>,
    /// Can only announce, open and cancel.
    pub operator: Pubkey,
    pub fee_claimer: Pubkey,
    pub launch_count: u64,
    pub bump: u8,
    pub _reserved: [u8; 64],
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum LaunchStatus {
    Announced,
    Live,
    Cancelled,
}

/// Copied from the Meteora config when the launch is announced.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub struct LaunchTerms {
    /// Q64.64 square root of a price in lamports per base unit.
    pub sqrt_start_price: u128,
    pub migration_sqrt_price: u128,
    pub migration_quote_threshold: u64,
    pub swap_base_amount: u64,
    pub migration_base_amount: u64,
    pub anti_sniper_fee_numerator: u64,
    pub anti_sniper_slots: u32,
}

/// Public record of a launch. Never closed, even when cancelled.
#[account]
#[derive(InitSpace)]
pub struct Launch {
    pub index: u64,
    pub base_mint: Pubkey,
    pub config: Pubkey,
    pub fee_claimer: Pubkey,
    /// Default until the launch opens.
    pub pool: Pubkey,
    pub status: LaunchStatus,
    pub announced_at: i64,
    pub opens_at: i64,
    /// 0 until the launch opens.
    pub opened_at: i64,
    /// SHA-256 of the metadata JSON served at `uri`.
    pub metadata_sha256: [u8; 32],
    pub terms: LaunchTerms,
    pub bump: u8,
    pub _reserved: [u8; 64],
    #[max_len(MAX_NAME_LEN)]
    pub name: String,
    #[max_len(MAX_SYMBOL_LEN)]
    pub symbol: String,
    #[max_len(MAX_URI_LEN)]
    pub uri: String,
}
