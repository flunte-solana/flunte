use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{get_stack_height, TRANSACTION_LEVEL_STACK_HEIGHT};
use anchor_spl::metadata::{Metadata, MetadataAccount};
use anchor_spl::token::{Mint, Token, TokenAccount};
use solana_instructions_sysvar as instructions_sysvar;

use crate::constants::*;
use crate::dynamic_bonding_curve::accounts::PoolConfig;
use crate::dynamic_bonding_curve::program::DynamicBondingCurve;
use crate::dynamic_bonding_curve::{self, types::InitializePoolParameters};
use crate::error::FlunteError;
use crate::policy::check_config;
use crate::state::{Launch, LaunchStatus, Platform};

#[event]
pub struct LaunchOpened {
    pub index: u64,
    pub launch: Pubkey,
    pub base_mint: Pubkey,
    pub pool: Pubkey,
    pub opened_at: i64,
}

/// Creates the token and its Meteora pool, then reads them back. If any check
/// fails, no token exists.
#[derive(Accounts)]
pub struct OpenLaunch<'info> {
    #[account(mut)]
    pub operator: Signer<'info>,
    #[account(
        seeds = [PLATFORM_SEED],
        bump = platform.bump,
        has_one = operator @ FlunteError::Unauthorized
    )]
    pub platform: Box<Account<'info, Platform>>,
    #[account(
        mut,
        seeds = [LAUNCH_SEED, base_mint.key().as_ref()],
        bump = launch.bump,
        has_one = config,
        constraint = launch.status == LaunchStatus::Announced @ FlunteError::NotAnnounced
    )]
    pub launch: Box<Account<'info, Launch>>,
    /// CHECK: checked by its seeds.
    #[account(seeds = [LAUNCH_AUTHORITY_SEED], bump)]
    pub launch_authority: UncheckedAccount<'info>,

    pub config: AccountLoader<'info, PoolConfig>,
    #[account(mut)]
    pub base_mint: Signer<'info>,
    /// CHECK: checked by its address.
    #[account(address = WSOL_MINT)]
    pub quote_mint: UncheckedAccount<'info>,
    /// CHECK: created and checked by DBC.
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
    /// CHECK: created and checked by DBC.
    #[account(mut)]
    pub base_vault: UncheckedAccount<'info>,
    /// CHECK: created and checked by DBC.
    #[account(mut)]
    pub quote_vault: UncheckedAccount<'info>,
    /// CHECK: created and checked by Metaplex.
    #[account(mut)]
    pub mint_metadata: UncheckedAccount<'info>,
    /// CHECK: checked by DBC.
    pub pool_authority: UncheckedAccount<'info>,
    /// CHECK: checked by DBC.
    pub dbc_event_authority: UncheckedAccount<'info>,

    pub dbc_program: Program<'info, DynamicBondingCurve>,
    pub metadata_program: Program<'info, Metadata>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    /// CHECK: checked by its address.
    #[account(address = instructions_sysvar::ID)]
    pub instructions_sysvar: UncheckedAccount<'info>,
}

pub fn handle_open_launch(ctx: Context<OpenLaunch>) -> Result<()> {
    require_standalone_transaction(&ctx.accounts.instructions_sysvar)?;

    let now = Clock::get()?.unix_timestamp;
    let launch = &ctx.accounts.launch;
    require!(now >= launch.opens_at, FlunteError::TooEarly);
    require!(
        now.saturating_sub(launch.opens_at) <= OPENING_WINDOW_SECONDS,
        FlunteError::OpeningWindowPassed
    );

    // Meteora can upgrade DBC, so the config is checked again.
    {
        let terms = check_config(
            &*ctx.accounts.config.load()?,
            &launch.fee_claimer,
            &ctx.accounts.launch_authority.key(),
        )?;
        require!(terms == launch.terms, FlunteError::NotAnnounced);
    }

    create_pool(&ctx)?;
    check_created_token(&ctx)?;

    let launch = &mut ctx.accounts.launch;
    launch.pool = ctx.accounts.pool.key();
    launch.opened_at = now;
    launch.status = LaunchStatus::Live;
    emit!(LaunchOpened {
        index: launch.index,
        launch: launch.key(),
        base_mint: launch.base_mint,
        pool: launch.pool,
        opened_at: now,
    });
    Ok(())
}

fn create_pool(ctx: &Context<OpenLaunch>) -> Result<()> {
    let a = &ctx.accounts;
    let bump = [ctx.bumps.launch_authority];
    let signer: &[&[&[u8]]] = &[&[LAUNCH_AUTHORITY_SEED, &bump]];

    dynamic_bonding_curve::cpi::initialize_virtual_pool_with_spl_token(
        CpiContext::new_with_signer(
            a.dbc_program.key(),
            dynamic_bonding_curve::cpi::accounts::InitializeVirtualPoolWithSplToken {
                config: a.config.to_account_info(),
                pool_authority: a.pool_authority.to_account_info(),
                creator: a.launch_authority.to_account_info(),
                base_mint: a.base_mint.to_account_info(),
                quote_mint: a.quote_mint.to_account_info(),
                pool: a.pool.to_account_info(),
                base_vault: a.base_vault.to_account_info(),
                quote_vault: a.quote_vault.to_account_info(),
                mint_metadata: a.mint_metadata.to_account_info(),
                metadata_program: a.metadata_program.to_account_info(),
                payer: a.operator.to_account_info(),
                token_quote_program: a.token_program.to_account_info(),
                token_program: a.token_program.to_account_info(),
                system_program: a.system_program.to_account_info(),
                event_authority: a.dbc_event_authority.to_account_info(),
                program: a.dbc_program.to_account_info(),
            },
            signer,
        ),
        InitializePoolParameters {
            name: a.launch.name.clone(),
            symbol: a.launch.symbol.clone(),
            uri: a.launch.uri.clone(),
        },
    )
}

fn check_created_token(ctx: &Context<OpenLaunch>) -> Result<()> {
    let a = &ctx.accounts;

    let mint_data = a.base_mint.try_borrow_data()?;
    let mint = Mint::try_deserialize(&mut &mint_data[..])?;
    require!(
        a.base_mint.owner == &a.token_program.key()
            && mint.supply == TOTAL_SUPPLY
            && mint.decimals == TOKEN_DECIMALS
            && mint.mint_authority.is_none()
            && mint.freeze_authority.is_none(),
        FlunteError::UnsafeMint
    );

    // The whole supply is in the pool, so nobody holds a token.
    let vault_data = a.base_vault.try_borrow_data()?;
    let vault = TokenAccount::try_deserialize(&mut &vault_data[..])?;
    require!(
        a.base_vault.owner == &a.token_program.key()
            && vault.mint == a.base_mint.key()
            && vault.owner == a.pool_authority.key()
            && vault.amount == TOTAL_SUPPLY
            && vault.delegate.is_none()
            && vault.close_authority.is_none(),
        FlunteError::SupplyNotInPool
    );

    let metadata_data = a.mint_metadata.try_borrow_data()?;
    let metadata = MetadataAccount::try_deserialize(&mut &metadata_data[..])?;
    require!(
        a.mint_metadata.owner == &a.metadata_program.key()
            && metadata.mint == a.base_mint.key()
            && !metadata.is_mutable
            && metadata.update_authority == System::id(),
        FlunteError::UnsafeMetadata
    );
    Ok(())
}

/// The token cannot be bought in the transaction that creates it. This does not
/// stop a purchase in the next one.
fn require_standalone_transaction(sysvar: &AccountInfo) -> Result<()> {
    require!(
        get_stack_height() == TRANSACTION_LEVEL_STACK_HEIGHT,
        FlunteError::BundledInstruction
    );
    let current = usize::from(instructions_sysvar::load_current_index_checked(sysvar)?);
    let mut index = 0;
    while let Ok(ix) = instructions_sysvar::load_instruction_at_checked(index, sysvar) {
        require!(
            index == current || ix.program_id == COMPUTE_BUDGET_PROGRAM_ID,
            FlunteError::BundledInstruction
        );
        index += 1;
    }
    Ok(())
}
