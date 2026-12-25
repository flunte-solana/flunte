use anchor_lang::prelude::*;

#[error_code]
pub enum FlunteError {
    #[msg("Signer is not allowed to do this")]
    Unauthorized,
    #[msg("Address cannot be the default public key")]
    InvalidAddress,
    #[msg("Name, symbol or URI is empty, too long or contains control characters")]
    InvalidMetadataText,
    #[msg("Opening time is too soon or too far away")]
    InvalidOpeningTime,
    #[msg("The announced opening time has not been reached")]
    TooEarly,
    #[msg("The opening window has passed, announce the launch again")]
    OpeningWindowPassed,
    #[msg("This launch is not in the announced state")]
    NotAnnounced,
    #[msg("The base mint account already exists")]
    MintAlreadyExists,
    #[msg("Policy: quote token must be wrapped SOL")]
    PolicyQuoteMint,
    #[msg("Policy: fee claimer must be the address published by the platform")]
    PolicyFeeClaimer,
    #[msg("Policy: leftover tokens must go to the launch authority PDA")]
    PolicyLeftoverReceiver,
    #[msg("Policy: token must be a plain SPL token with 6 decimals and no transfer fee")]
    PolicyTokenType,
    #[msg("Policy: supply must be fixed at 100,000,000 tokens, all sold on the curve or locked in the pool")]
    PolicySupply,
    #[msg("Policy: metadata must be immutable")]
    PolicyMetadata,
    #[msg("Policy: no token vesting or allocation is allowed")]
    PolicyVesting,
    #[msg("Policy: base fee must be exactly 0.9% after an anti-sniper fee of at most 75% during 2 slots")]
    PolicyBaseFee,
    #[msg(
        "Policy: no extra fee is allowed (dynamic, creation, migration, creator or token-side fee)"
    )]
    PolicyExtraFee,
    #[msg("Policy: first swap at minimum fee must be disabled")]
    PolicyFirstSwap,
    #[msg("Policy: liquidity must migrate to DAMM v2 and be 100% permanently locked")]
    PolicyLiquidityLock,
    #[msg("Policy: migrated pool fee must be a fixed 0.9% collected in SOL")]
    PolicyMigratedFee,
    #[msg(
        "The launch transaction may only contain this instruction and compute budget instructions"
    )]
    BundledInstruction,
    #[msg("Post-launch check failed: supply or token authorities are wrong")]
    UnsafeMint,
    #[msg("Post-launch check failed: the pool does not hold 100% of the supply")]
    SupplyNotInPool,
    #[msg("Post-launch check failed: metadata is not immutable")]
    UnsafeMetadata,
}
