use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    error::CustomError,
    stake::stake_state::{StakeEntry, StakeManager, StakePool},
    utils::{transfer_checked_pda, SafeMath},
};

#[derive(Accounts)]
pub struct Unstake<'info> {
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
        mut,
        seeds = [b"stake_manager", staker.key().as_ref(), stake_pool.key().as_ref()],
        bump,
    )]
    pub stake_manager: Account<'info, StakeManager>,

    #[account(
        mut,
        close = staker,
        has_one = staker @ CustomError::Unauthorized,
    )]
    pub stake_entry: Account<'info, StakeEntry>,

    pub token_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = stake_pool,
        associated_token::token_program = token_program,
    )]
    pub deposit_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = stake_pool,
        associated_token::token_program = token_program,
    )]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = staker,
        associated_token::token_program = token_program,
    )]
    pub staker_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn unstake_handler(ctx: Context<Unstake>) -> Result<()> {
    // Datos de la entry y el pool antes de cualquier borrow mutable
    let stake_entry = &ctx.accounts.stake_entry;
    let stake_pool = &ctx.accounts.stake_pool;
    let authority = ctx.accounts.stake_pool.authority;
    let mint_key = ctx.accounts.token_mint.key();
    let bump = ctx.accounts.stake_pool.bump;

    // --- 1. Validar que el periodo de bloqueo haya terminado ---
    let now = Clock::get()?.unix_timestamp;
    let unlock_time = stake_entry.start_timestamp + (stake_entry.days as i64 * 86400);
    require!(now >= unlock_time, CustomError::StakeStillLocked);

    let pending_rewards_after = stake_pool
        .pending_rewards
        .safe_sub(stake_entry.expected_rewards_base)?;

    // Seeds del stake_pool PDA para firmar las transferencias
    let seeds: &[&[u8]] = &[
        b"stake_pool",
        authority.as_ref(),
        mint_key.as_ref(),
        &[bump],
    ];

    // --- 3. Devolver el principal al staker desde el deposit_vault ---
    transfer_checked_pda(
        ctx.accounts.deposit_vault.to_account_info(),
        ctx.accounts.staker_ata.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.stake_pool.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        stake_entry.amount,
        ctx.accounts.token_mint.decimals,
        seeds,
    )?;

    // --- 4. Pagar rewards al staker desde el reward_vault ---
    transfer_checked_pda(
        ctx.accounts.reward_vault.to_account_info(),
        ctx.accounts.staker_ata.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.stake_pool.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        stake_entry.expected_rewards_base,
        ctx.accounts.token_mint.decimals,
        seeds,
    )?;

    // --- 5. Actualizar estado del pool ---
    ctx.accounts.stake_pool.pending_rewards = pending_rewards_after;

    // --- 6. Actualizar estado del manager ---
    ctx.accounts.stake_manager.total_staked = ctx
        .accounts
        .stake_manager
        .total_staked
        .safe_sub(stake_entry.amount)?;
    ctx.accounts.stake_manager.base_claimed = ctx
        .accounts
        .stake_manager
        .base_claimed
        .safe_add(stake_entry.expected_rewards_base)?;

    Ok(())
}
