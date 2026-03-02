use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::{stake::stake_state::StakePool, utils::transfer_checked_wallet};

#[derive(Accounts)]
pub struct CreateStakePool<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = StakePool::INIT_SPACE + 8,
        seeds = [b"stake_pool", authority.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub stake_pool: Account<'info, StakePool>,
    pub token_mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = authority,
        associated_token::token_program = token_program,
    )]
    pub authority_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = authority,
        associated_token::mint = token_mint,
        associated_token::authority = stake_pool,
        associated_token::token_program = token_program,
    )]
    pub deposit_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = authority,
        associated_token::mint = token_mint,
        associated_token::authority = stake_pool,
        associated_token::token_program = token_program,
    )]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn create_stake_pool_handler(
    ctx: Context<CreateStakePool>,
    initial_deposit: u64,
    dust_limit: u64,
) -> Result<()> {
    let stake_pool = &mut ctx.accounts.stake_pool;
    stake_pool.authority = ctx.accounts.authority.key();
    stake_pool.token_mint = ctx.accounts.token_mint.key();
    stake_pool.deposit_vault = ctx.accounts.deposit_vault.key();
    stake_pool.reward_vault = ctx.accounts.reward_vault.key();
    stake_pool.total_pool = initial_deposit;
    stake_pool.dust_limit = dust_limit;
    stake_pool.bump = ctx.bumps.stake_pool;

    transfer_checked_wallet(
        ctx.accounts.authority_ata.to_account_info(),
        ctx.accounts.reward_vault.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.authority.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        initial_deposit,
        ctx.accounts.token_mint.decimals,
    )?;

    Ok(())
}
