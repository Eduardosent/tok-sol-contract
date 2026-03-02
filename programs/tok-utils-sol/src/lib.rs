use anchor_lang::prelude::*;

declare_id!("DudFawXVKcCzApa9iNWsg939HC87EvYk4fPiR9N8oXBq");

mod error;
pub mod utils;
pub use utils::*;

pub mod stake;
pub use stake::*;
pub mod vesting;
pub use vesting::*;
pub mod launchpad;
pub use launchpad::*;

#[program]
pub mod tok_utils_sol {
    use super::*;

    // Stake
    pub fn create_stake_pool(
        ctx: Context<CreateStakePool>,
        initial_deposit: u64,
        dust_limit: u64,
    ) -> Result<()> {
        create_stake_pool_handler(ctx, initial_deposit, dust_limit)
    }

    pub fn create_stake_option(ctx: Context<CreateStakeOption>, days: u16, apr: u16) -> Result<()> {
        create_stake_option_handler(ctx, days, apr)
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        stake_handler(ctx, amount)
    }

    pub fn unstake(ctx: Context<Unstake>) -> Result<()> {
        unstake_handler(ctx)
    }
}
