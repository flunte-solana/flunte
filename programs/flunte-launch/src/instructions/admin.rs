use anchor_lang::prelude::*;

use crate::constants::PLATFORM_SEED;
use crate::error::FlunteError;
use crate::state::Platform;

#[event]
pub struct PlatformUpdated {
    pub admin: Pubkey,
    pub pending_admin: Option<Pubkey>,
    pub operator: Pubkey,
    pub fee_claimer: Pubkey,
}

fn emit_updated(platform: &Platform) {
    emit!(PlatformUpdated {
        admin: platform.admin,
        pending_admin: platform.pending_admin,
        operator: platform.operator,
        fee_claimer: platform.fee_claimer,
    });
}

#[derive(Accounts)]
pub struct AdminOnly<'info> {
    pub admin: Signer<'info>,
    #[account(
        mut,
        seeds = [PLATFORM_SEED],
        bump = platform.bump,
        has_one = admin @ FlunteError::Unauthorized
    )]
    pub platform: Account<'info, Platform>,
}

pub fn handle_set_operator(ctx: Context<AdminOnly>, operator: Pubkey) -> Result<()> {
    require_keys_neq!(operator, Pubkey::default(), FlunteError::InvalidAddress);
    ctx.accounts.platform.operator = operator;
    emit_updated(&ctx.accounts.platform);
    Ok(())
}

pub fn handle_set_fee_claimer(ctx: Context<AdminOnly>, fee_claimer: Pubkey) -> Result<()> {
    require_keys_neq!(fee_claimer, Pubkey::default(), FlunteError::InvalidAddress);
    ctx.accounts.platform.fee_claimer = fee_claimer;
    emit_updated(&ctx.accounts.platform);
    Ok(())
}

pub fn handle_propose_admin(ctx: Context<AdminOnly>, new_admin: Option<Pubkey>) -> Result<()> {
    if let Some(key) = new_admin {
        require_keys_neq!(key, Pubkey::default(), FlunteError::InvalidAddress);
    }
    ctx.accounts.platform.pending_admin = new_admin;
    emit_updated(&ctx.accounts.platform);
    Ok(())
}

#[derive(Accounts)]
pub struct AcceptAdmin<'info> {
    pub new_admin: Signer<'info>,
    #[account(
        mut,
        seeds = [PLATFORM_SEED],
        bump = platform.bump,
        constraint = platform.pending_admin == Some(new_admin.key()) @ FlunteError::Unauthorized
    )]
    pub platform: Account<'info, Platform>,
}

pub fn handle_accept_admin(ctx: Context<AcceptAdmin>) -> Result<()> {
    let platform = &mut ctx.accounts.platform;
    platform.admin = ctx.accounts.new_admin.key();
    platform.pending_admin = None;
    emit_updated(platform);
    Ok(())
}
