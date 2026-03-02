use crate::stake::stake_state::{StakeOption, StakePool};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(days: u16)]
pub struct CreateStakeOption<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(has_one = authority)]
    pub stake_pool: Account<'info, StakePool>,
    #[account(
        init,
        payer = authority,
        space = StakeOption::INIT_SPACE + 8,
        seeds = [b"stake_option", stake_pool.key().as_ref(), &days.to_le_bytes()],
        bump,
    )]
    pub stake_option: Account<'info, StakeOption>,
    pub system_program: Program<'info, System>,
}

pub fn create_stake_option_handler(
    ctx: Context<CreateStakeOption>,
    days: u16,
    apr: u16,
) -> Result<()> {
    let stake_option = &mut ctx.accounts.stake_option;
    stake_option.stake_pool = ctx.accounts.stake_pool.key();
    stake_option.days = days;
    stake_option.apr = apr;
    stake_option.is_active = true;
    Ok(())
}
