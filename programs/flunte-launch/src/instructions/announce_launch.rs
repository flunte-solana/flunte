use anchor_lang::prelude::*;

use crate::constants::*;
use crate::dynamic_bonding_curve::accounts::PoolConfig;
use crate::error::FlunteError;
use crate::policy::check_config;
use crate::state::{Launch, LaunchStatus, LaunchTerms, Platform};

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct AnnounceLaunchArgs {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub metadata_sha256: [u8; 32],
    pub opens_at: i64,
}

#[event]
pub struct LaunchAnnounced {
    pub index: u64,
    pub launch: Pubkey,
    pub base_mint: Pubkey,
    pub config: Pubkey,
    pub fee_claimer: Pubkey,
    pub opens_at: i64,
    pub terms: LaunchTerms,
}

#[derive(Accounts)]
pub struct AnnounceLaunch<'info> {
    #[account(mut)]
    pub operator: Signer<'info>,
    #[account(
        mut,
        seeds = [PLATFORM_SEED],
        bump = platform.bump,
        has_one = operator @ FlunteError::Unauthorized
    )]
    pub platform: Account<'info, Platform>,
    /// Signs to prove that the announced address can really be used.
    #[account(
        constraint = base_mint.data_is_empty() && base_mint.owner == &System::id()
            @ FlunteError::MintAlreadyExists
    )]
    pub base_mint: Signer<'info>,
    #[account(
        init,
        payer = operator,
        space = 8 + Launch::INIT_SPACE,
        seeds = [LAUNCH_SEED, base_mint.key().as_ref()],
        bump
    )]
    pub launch: Account<'info, Launch>,
    pub config: AccountLoader<'info, PoolConfig>,
    /// CHECK: checked by its seeds.
    #[account(seeds = [LAUNCH_AUTHORITY_SEED], bump)]
    pub launch_authority: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handle_announce_launch(
    ctx: Context<AnnounceLaunch>,
    args: AnnounceLaunchArgs,
) -> Result<()> {
    check_text(&args.name, MAX_NAME_LEN)?;
    check_text(&args.symbol, MAX_SYMBOL_LEN)?;
    check_text(&args.uri, MAX_URI_LEN)?;

    let now = Clock::get()?.unix_timestamp;
    let notice = args
        .opens_at
        .checked_sub(now)
        .ok_or(FlunteError::InvalidOpeningTime)?;
    require!(
        (MIN_NOTICE_SECONDS..=MAX_NOTICE_SECONDS).contains(&notice),
        FlunteError::InvalidOpeningTime
    );

    let platform = &mut ctx.accounts.platform;
    let terms = check_config(
        &*ctx.accounts.config.load()?,
        &platform.fee_claimer,
        &ctx.accounts.launch_authority.key(),
    )?;

    let index = platform.launch_count;
    platform.launch_count = index.checked_add(1).unwrap();

    ctx.accounts.launch.set_inner(Launch {
        index,
        base_mint: ctx.accounts.base_mint.key(),
        config: ctx.accounts.config.key(),
        fee_claimer: platform.fee_claimer,
        pool: Pubkey::default(),
        status: LaunchStatus::Announced,
        announced_at: now,
        opens_at: args.opens_at,
        opened_at: 0,
        metadata_sha256: args.metadata_sha256,
        terms,
        bump: ctx.bumps.launch,
        _reserved: [0; 64],
        name: args.name,
        symbol: args.symbol,
        uri: args.uri,
    });

    emit!(LaunchAnnounced {
        index,
        launch: ctx.accounts.launch.key(),
        base_mint: ctx.accounts.base_mint.key(),
        config: ctx.accounts.config.key(),
        fee_claimer: platform.fee_claimer,
        opens_at: args.opens_at,
        terms,
    });
    Ok(())
}

fn check_text(value: &str, max_len: usize) -> Result<()> {
    require!(
        !value.trim().is_empty() && value.len() <= max_len && !value.chars().any(char::is_control),
        FlunteError::InvalidMetadataText
    );
    Ok(())
}
