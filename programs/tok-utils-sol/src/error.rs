use anchor_lang::prelude::*;

#[error_code]
pub enum CustomError {
    // Reutilizables
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Arithmetic calculation error")]
    InvalidCalculation,
    // Stake
    #[msg("Insufficient rewards in vault")]
    InsufficientRewards,
    #[msg("Stake option is not active")]
    InactiveStakeOption,
    #[msg("Stake is still locked")]
    StakeStillLocked,
    // Vesting
    #[msg("Cliff period has not been met")]
    CliffNotMet,
    #[msg("Nothing to claim")]
    NothingToClaim,
    // Launchpad
    #[msg("Project is not fully funded")]
    NotFullyFunded,
}
