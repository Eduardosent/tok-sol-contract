use crate::{utils::transfer_checked_wallet, vesting::vesting_state::VestingVault};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

#[derive(Accounts)]
#[instruction(id: u8)]
pub struct CreateVesting<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    pub receiver: SystemAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = VestingVault::INIT_SPACE + 8,
        seeds = [b"vesting", authority.key().as_ref(), receiver.key().as_ref(), token_mint.key().as_ref(), &[id]],
        bump,
    )]
    pub vesting_vault: Account<'info, VestingVault>,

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
        associated_token::authority = vesting_vault,
        associated_token::token_program = token_program,
    )]
    pub token_vault: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn create_vesting_handler(
    ctx: Context<CreateVesting>,
    id: u8,
    total_allocation: u64,
    cliff_days: u16,
    interval_days: u16,
    release_amount: u64,
) -> Result<()> {
    let vesting_vault = &mut ctx.accounts.vesting_vault;
    vesting_vault.authority = ctx.accounts.authority.key();
    vesting_vault.receiver = ctx.accounts.receiver.key();
    vesting_vault.token_mint = ctx.accounts.token_mint.key();
    vesting_vault.token_vault = ctx.accounts.token_vault.key();
    vesting_vault.start_timestamp = Clock::get()?.unix_timestamp;
    vesting_vault.total_allocation = total_allocation;
    vesting_vault.cliff_days = cliff_days;
    vesting_vault.interval_days = interval_days;
    vesting_vault.release_amount = release_amount;
    vesting_vault.id = id;
    vesting_vault.bump = ctx.bumps.vesting_vault;

    transfer_checked_wallet(
        ctx.accounts.authority_ata.to_account_info(),
        ctx.accounts.token_vault.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.authority.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        total_allocation,
        ctx.accounts.token_mint.decimals,
    )?;

    Ok(())
}
