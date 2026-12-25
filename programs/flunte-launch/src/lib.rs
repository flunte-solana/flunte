//! Flunte launch guard, on top of Meteora's Dynamic Bonding Curve (DBC).
//! Refuses any launch that breaks the policy and keeps a public record of each one.
//! Never holds funds or tokens, and has no power over a live token.

use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod policy;
pub mod state;

use instructions::*;

declare_id!("3wezAmPr9xneUWBS5fJ9eEeTtCheyzvD4v7oN5jiLTrb");
declare_program!(dynamic_bonding_curve);

#[program]
pub mod flunte_launch {
    use super::*;

    pub fn initialize_platform(
        ctx: Context<InitializePlatform>,
        args: InitializePlatformArgs,
    ) -> Result<()> {
        handle_initialize_platform(ctx, args)
    }

    pub fn set_operator(ctx: Context<AdminOnly>, operator: Pubkey) -> Result<()> {
        handle_set_operator(ctx, operator)
    }

    /// Launches already announced keep their fee claimer.
    pub fn set_fee_claimer(ctx: Context<AdminOnly>, fee_claimer: Pubkey) -> Result<()> {
        handle_set_fee_claimer(ctx, fee_claimer)
    }

    pub fn propose_admin(ctx: Context<AdminOnly>, new_admin: Option<Pubkey>) -> Result<()> {
        handle_propose_admin(ctx, new_admin)
    }

    pub fn accept_admin(ctx: Context<AcceptAdmin>) -> Result<()> {
        handle_accept_admin(ctx)
    }

    pub fn announce_launch(ctx: Context<AnnounceLaunch>, args: AnnounceLaunchArgs) -> Result<()> {
        handle_announce_launch(ctx, args)
    }

    pub fn open_launch(ctx: Context<OpenLaunch>) -> Result<()> {
        handle_open_launch(ctx)
    }

    pub fn cancel_launch(ctx: Context<CancelLaunch>) -> Result<()> {
        handle_cancel_launch(ctx)
    }
}
