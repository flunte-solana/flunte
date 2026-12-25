//! The launch policy. Changing a value requires a program upgrade, visible on-chain.

use anchor_lang::prelude::*;

pub const PLATFORM_SEED: &[u8] = b"platform";
pub const LAUNCH_SEED: &[u8] = b"launch";
/// Pool creator and leftover receiver. The program signs for it only while
/// creating a pool, so nobody can use the rights of a pool creator.
pub const LAUNCH_AUTHORITY_SEED: &[u8] = b"launch_authority";

pub const TOKEN_DECIMALS: u8 = 6;
pub const TOTAL_SUPPLY: u64 = 100_000_000 * 1_000_000;
/// Rounding of the curve: at most 0.001% of the supply, stuck on the launch authority PDA.
pub const MAX_LEFTOVER_DUST: u64 = 1_000 * 1_000_000;
pub const MAX_NAME_LEN: usize = 32;
pub const MAX_SYMBOL_LEN: usize = 10;
pub const MAX_URI_LEN: usize = 200;

// Fee numerators are over 1_000_000_000.
/// 0.9%
pub const BASE_FEE_NUMERATOR: u64 = 9_000_000;
/// 75%. The fee applies to sells too: without a ceiling it could work like a honeypot.
pub const MAX_ANTI_SNIPER_FEE_NUMERATOR: u64 = 750_000_000;
/// The slot of the opening and the next one: about 400 ms.
pub const ANTI_SNIPER_SLOTS: u64 = 2;
pub const MIGRATED_POOL_FEE_BPS: u16 = 90;

pub const MIN_NOTICE_SECONDS: i64 = 5 * 60;
pub const MAX_NOTICE_SECONDS: i64 = 30 * 24 * 60 * 60;
pub const OPENING_WINDOW_SECONDS: i64 = 60 * 60;

// Meteora DBC enum values (dynamic-bonding-curve 0.2.2)
pub const DBC_BASE_FEE_MODE_LINEAR: u8 = 0;
pub const DBC_COLLECT_FEE_MODE_QUOTE: u8 = 0;
pub const DBC_MIGRATION_OPTION_DAMM_V2: u8 = 1;
pub const DBC_ACTIVATION_TYPE_SLOT: u8 = 0;
pub const DBC_TOKEN_TYPE_SPL: u8 = 0;
pub const DBC_TOKEN_AUTHORITY_IMMUTABLE: u8 = 1;
pub const DBC_MIGRATION_FEE_OPTION_CUSTOMIZABLE: u8 = 6;

pub const WSOL_MINT: Pubkey = pubkey!("So11111111111111111111111111111111111111112");
pub const COMPUTE_BUDGET_PROGRAM_ID: Pubkey =
    pubkey!("ComputeBudget111111111111111111111111111111");
