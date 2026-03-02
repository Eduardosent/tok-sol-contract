use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    error::CustomError,
    utils::{transfer_checked_pda, SafeMath},
    vesting::vesting_state::VestingVault,
};

#[derive(Accounts)]
pub struct ClaimVesting<'info> {
    #[account(mut)]
    pub receiver: Signer<'info>,

    #[account(
        has_one = receiver @ CustomError::Unauthorized,
        has_one = token_vault,
        has_one = token_mint,
    )]
    pub vesting_vault: Account<'info, VestingVault>,

    pub token_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = vesting_vault,
        associated_token::token_program = token_program,
    )]
    pub token_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = receiver,
        associated_token::token_program = token_program,
    )]
    pub receiver_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn claim_vesting_handler(ctx: Context<ClaimVesting>) -> Result<()> {
    let vesting = &ctx.accounts.vesting_vault;
    let vault_balance = ctx.accounts.token_vault.amount;
    let authority = vesting.authority;
    let receiver_key = ctx.accounts.receiver.key();
    let mint_key = ctx.accounts.token_mint.key();
    let bump = vesting.bump;
    let id = vesting.id;

    // --- 1. Validar cliff ---
    let now = Clock::get()?.unix_timestamp;
    let cliff_seconds = vesting.cliff_days as i64 * 86400;
    require!(
        now >= vesting.start_timestamp + cliff_seconds,
        CustomError::CliffNotMet
    );

    // --- 2. Calcular claimable ---
    let elapsed_days = now.safe_sub(vesting.start_timestamp)?.safe_div(86400)? as u64;

    let intervals_elapsed = elapsed_days
        .safe_sub(vesting.cliff_days as u64)?
        .safe_div(vesting.interval_days as u64)?;

    let total_unlocked = intervals_elapsed
        .safe_mul(vesting.release_amount)?
        .min(vesting.total_allocation);

    let already_claimed = vesting.total_allocation.safe_sub(vault_balance)?;
    let claimable = total_unlocked.safe_sub(already_claimed)?;

    require!(claimable > 0, CustomError::NothingToClaim);

    // Seeds del vesting_vault PDA
    let seeds: &[&[u8]] = &[
        b"vesting",
        authority.as_ref(),
        receiver_key.as_ref(),
        mint_key.as_ref(),
        &[id],
        &[bump],
    ];

    // --- 3. Transferir al receiver ---
    transfer_checked_pda(
        ctx.accounts.token_vault.to_account_info(),
        ctx.accounts.receiver_ata.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.vesting_vault.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        claimable,
        ctx.accounts.token_mint.decimals,
        seeds,
    )?;

    Ok(())
}
