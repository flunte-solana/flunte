use anchor_lang::prelude::*;

use crate::constants::{LAUNCH_SEED, PLATFORM_SEED};
use crate::error::FlunteError;
use crate::state::{Launch, LaunchStatus, Platform};

#[event]
pub struct LaunchCancelled {
    pub index: u64,
    pub base_mint: Pubkey,
}

/// Only before the opening. The record stays public.
#[derive(Accounts)]
pub struct CancelLaunch<'info> {
    pub operator: Signer<'info>,
    #[account(
        seeds = [PLATFORM_SEED],
        bump = platform.bump,
        has_one = operator @ FlunteError::Unauthorized
    )]
    pub platform: Account<'info, Platform>,
    #[account(
        mut,
        seeds = [LAUNCH_SEED, launch.base_mint.as_ref()],
        bump = launch.bump,
        constraint = launch.status == LaunchStatus::Announced @ FlunteError::NotAnnounced
    )]
    pub launch: Account<'info, Launch>,
}

pub fn handle_cancel_launch(ctx: Context<CancelLaunch>) -> Result<()> {
    let launch = &mut ctx.accounts.launch;
    launch.status = LaunchStatus::Cancelled;
    emit!(LaunchCancelled {
        index: launch.index,
        base_mint: launch.base_mint,
    });
    Ok(())
}
