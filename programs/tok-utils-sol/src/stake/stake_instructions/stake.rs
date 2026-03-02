use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    error::CustomError,
    stake::stake_state::{StakeEntry, StakeManager, StakeOption, StakePool},
    utils::transfer_checked_wallet,
};

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub staker: Signer<'info>,

    #[account(
        mut,
        has_one = deposit_vault,
        has_one = reward_vault,
        has_one = token_mint,
    )]
    pub stake_pool: Account<'info, StakePool>,

    #[account(
        init_if_needed,
        payer = staker,
        space = StakeManager::INIT_SPACE + 8,
        seeds = [b"stake_manager", stake_pool.key().as_ref(), staker.key().as_ref()],
        bump,
    )]
    pub stake_manager: Account<'info, StakeManager>,

    #[account(
        init,
        payer = staker,
        space = StakeEntry::INIT_SPACE + 8,
        seeds = [b"stake_entry", stake_pool.key().as_ref(), staker.key().as_ref(), stake_manager.stake_counter.to_le_bytes().as_ref()],
        bump,
    )]
    pub stake_entry: Account<'info, StakeEntry>,

    #[account(
        has_one = stake_pool,
        constraint = stake_option.is_active,
    )]
    pub stake_option: Account<'info, StakeOption>,

    pub token_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = staker,
        associated_token::token_program = token_program,
    )]
    pub staker_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = stake_pool,
        associated_token::token_program = token_program,
    )]
    pub deposit_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        associated_token::mint = token_mint,
        associated_token::authority = stake_pool,
        associated_token::token_program = token_program,
    )]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn stake_handler(ctx: Context<Stake>, amount: u64) -> Result<()> {
    let stake_pool = &mut ctx.accounts.stake_pool;
    let stake_option = &ctx.accounts.stake_option;

    // Calcular rewards
    let rewards = calc_rewards(amount, stake_option.apr, stake_option.days)?;

    // Validar que el vault tenga suficiente para pagar rewards
    let available = ctx
        .accounts
        .reward_vault
        .amount
        .checked_sub(stake_pool.pending_rewards)
        .ok_or(CustomError::InsufficientRewards)?;
    require!(available >= rewards, CustomError::InsufficientRewards);

    // Transferir tokens al deposit_vault
    transfer_checked_wallet(
        ctx.accounts.staker_ata.to_account_info(),
        ctx.accounts.deposit_vault.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.staker.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        amount,
        ctx.accounts.token_mint.decimals,
    )?;

    // Actualizar stake_entry
    let stake_entry = &mut ctx.accounts.stake_entry;
    stake_entry.staker = ctx.accounts.staker.key();
    stake_entry.start_timestamp = Clock::get()?.unix_timestamp;
    stake_entry.expected_rewards_base = rewards;
    stake_entry.amount = amount;
    stake_entry.days = stake_option.days;
    stake_entry.apr = stake_option.apr;

    // Actualizar stake_manager
    let stake_manager = &mut ctx.accounts.stake_manager;
    if stake_manager.stake_counter == 0 {
        stake_manager.staker = ctx.accounts.staker.key();
    }
    stake_manager.stake_counter = stake_manager.stake_counter.checked_add(1).unwrap();
    stake_manager.total_staked = stake_manager.total_staked.checked_add(amount).unwrap();

    // Actualizar stake_pool
    stake_pool.pending_rewards = stake_pool.pending_rewards.checked_add(rewards).unwrap();

    Ok(())
}

pub fn calc_rewards(amount: u64, apr: u16, days: u16) -> Result<u64> {
    let rewards = (amount as u128)
        .checked_mul(apr as u128)
        .unwrap()
        .checked_mul(days as u128)
        .unwrap()
        .checked_div(365 * 10000)
        .unwrap() as u64;
    Ok(rewards)
}
