use anchor_lang::prelude::*;

use crate::constants::PLATFORM_SEED;
use crate::error::FlunteError;
use crate::program::FlunteLaunch;
use crate::state::Platform;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct InitializePlatformArgs {
    pub admin: Pubkey,
    pub operator: Pubkey,
    pub fee_claimer: Pubkey,
}

/// Reserved to the upgrade authority, so that nobody can front-run the deployment.
#[derive(Accounts)]
pub struct InitializePlatform<'info> {
    #[account(mut)]
    pub upgrade_authority: Signer<'info>,
    #[account(
        init,
        payer = upgrade_authority,
        space = 8 + Platform::INIT_SPACE,
        seeds = [PLATFORM_SEED],
        bump
    )]
    pub platform: Account<'info, Platform>,
    #[account(
        constraint = program.programdata_address()? == Some(program_data.key())
            @ FlunteError::Unauthorized
    )]
    pub program: Program<'info, FlunteLaunch>,
    #[account(
        constraint = program_data.upgrade_authority_address == Some(upgrade_authority.key())
            @ FlunteError::Unauthorized
    )]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_platform(
    ctx: Context<InitializePlatform>,
    args: InitializePlatformArgs,
) -> Result<()> {
    for key in [args.admin, args.operator, args.fee_claimer] {
        require_keys_neq!(key, Pubkey::default(), FlunteError::InvalidAddress);
    }
    ctx.accounts.platform.set_inner(Platform {
        admin: args.admin,
        pending_admin: None,
        operator: args.operator,
        fee_claimer: args.fee_claimer,
        launch_count: 0,
        bump: ctx.bumps.platform,
        _reserved: [0; 64],
    });
    Ok(())
}
