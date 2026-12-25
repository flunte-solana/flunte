//! DBC accepts configs with team vesting, withdrawable liquidity, mutable metadata
//! or a 99% fee. A launch needs a config that passes every check below.

use anchor_lang::prelude::*;

use crate::constants::*;
use crate::dynamic_bonding_curve::accounts::PoolConfig;
use crate::dynamic_bonding_curve::types::{LiquidityVestingInfo, PoolFeesConfig};
use crate::error::FlunteError;
use crate::state::LaunchTerms;

pub fn check_config(
    config: &PoolConfig,
    fee_claimer: &Pubkey,
    launch_authority: &Pubkey,
) -> Result<LaunchTerms> {
    require_keys_eq!(config.quote_mint, WSOL_MINT, FlunteError::PolicyQuoteMint);
    require_keys_eq!(
        config.fee_claimer,
        *fee_claimer,
        FlunteError::PolicyFeeClaimer
    );
    require_keys_eq!(
        config.leftover_receiver,
        *launch_authority,
        FlunteError::PolicyLeftoverReceiver
    );

    // Not Token-2022, which allows transfer fees and hooks.
    require!(
        config.token_type == DBC_TOKEN_TYPE_SPL
            && config.token_decimal == TOKEN_DECIMALS
            && config.transfer_fee_flag == 0
            && config.transfer_fee_basis_points == 0,
        FlunteError::PolicyTokenType
    );
    require!(
        config.token_update_authority == DBC_TOKEN_AUTHORITY_IMMUTABLE,
        FlunteError::PolicyMetadata
    );

    // Vesting is how DBC hands tokens to the creator.
    let vesting = &config.locked_vesting_config;
    require!(
        vesting.amount_per_period == 0
            && vesting.cliff_unlock_amount == 0
            && vesting.number_of_period == 0
            && vesting.frequency == 0
            && vesting.cliff_duration_from_migration_time == 0,
        FlunteError::PolicyVesting
    );

    check_trading_fees(&config.pool_fees)?;
    // Fees are paid in SOL, never in the launched token.
    require!(
        config.collect_fee_mode == DBC_COLLECT_FEE_MODE_QUOTE
            && config.creator_trading_fee_percentage == 0
            && config.migration_fee_percentage == 0
            && config.creator_migration_fee_percentage == 0
            && config.pool_creation_fee == 0,
        FlunteError::PolicyExtraFee
    );
    check_supply(config)?;
    require!(
        config.enable_first_swap_with_min_fee == 0,
        FlunteError::PolicyFirstSwap
    );
    require!(
        config.activation_type == DBC_ACTIVATION_TYPE_SLOT,
        FlunteError::PolicyBaseFee
    );

    require!(
        config.migration_option == DBC_MIGRATION_OPTION_DAMM_V2
            && config.partner_permanent_locked_liquidity_percentage == 100
            && config.partner_liquidity_percentage == 0
            && config.creator_permanent_locked_liquidity_percentage == 0
            && config.creator_liquidity_percentage == 0
            && no_liquidity_vesting(&config.partner_liquidity_vesting_info)
            && no_liquidity_vesting(&config.creator_liquidity_vesting_info),
        FlunteError::PolicyLiquidityLock
    );
    require!(
        config.migration_fee_option == DBC_MIGRATION_FEE_OPTION_CUSTOMIZABLE
            && config.migrated_pool_fee_bps == MIGRATED_POOL_FEE_BPS
            && config.migrated_collect_fee_mode == DBC_COLLECT_FEE_MODE_QUOTE
            && config.migrated_dynamic_fee == 0
            && config.migrated_pool_base_fee_mode == 0
            && config.migrated_compounding_fee_bps == 0
            && config.migrated_pool_base_fee_bytes == [0u8; 16],
        FlunteError::PolicyMigratedFee
    );

    Ok(LaunchTerms {
        sqrt_start_price: config.sqrt_start_price,
        migration_sqrt_price: config.migration_sqrt_price,
        migration_quote_threshold: config.migration_quote_threshold,
        swap_base_amount: config.swap_base_amount,
        migration_base_amount: config.migration_base_threshold,
        anti_sniper_fee_numerator: config.pool_fees.base_fee.cliff_fee_numerator,
        anti_sniper_slots: ANTI_SNIPER_SLOTS as u32,
    })
}

fn check_supply(config: &PoolConfig) -> Result<()> {
    require!(
        config.fixed_token_supply_flag == 1
            && config.pre_migration_token_supply == TOTAL_SUPPLY
            && config.post_migration_token_supply == TOTAL_SUPPLY,
        FlunteError::PolicySupply
    );
    // Every token is either sold on the curve or locked in the pool.
    let used = config
        .swap_base_amount
        .checked_add(config.migration_base_threshold)
        .ok_or(FlunteError::PolicySupply)?;
    let dust = TOTAL_SUPPLY
        .checked_sub(used)
        .ok_or(FlunteError::PolicySupply)?;
    require!(dust <= MAX_LEFTOVER_DUST, FlunteError::PolicySupply);
    Ok(())
}

/// One anti-sniper rate during the first slots, then the base fee for good.
fn check_trading_fees(fees: &PoolFeesConfig) -> Result<()> {
    require!(
        fees.dynamic_fee.initialized == 0,
        FlunteError::PolicyExtraFee
    );

    // fee = cliff - periods_elapsed * reduction
    let base = &fees.base_fee;
    let cliff = base.cliff_fee_numerator;
    let periods = base.first_factor;
    let period_slots = base.second_factor;
    let reduction = base.third_factor;

    require!(
        base.base_fee_mode == DBC_BASE_FEE_MODE_LINEAR
            && periods == 1
            && period_slots == ANTI_SNIPER_SLOTS
            && cliff > BASE_FEE_NUMERATOR
            && cliff <= MAX_ANTI_SNIPER_FEE_NUMERATOR
            && cliff.checked_sub(reduction) == Some(BASE_FEE_NUMERATOR),
        FlunteError::PolicyBaseFee
    );
    Ok(())
}

fn no_liquidity_vesting(info: &LiquidityVestingInfo) -> bool {
    info.is_initialized == 0
        && info.vesting_percentage == 0
        && info.bps_per_period == 0
        && info.number_of_periods == 0
}
