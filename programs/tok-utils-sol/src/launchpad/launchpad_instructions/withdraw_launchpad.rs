use crate::{error::CustomError, launchpad_state::LaunchpadProject, utils::transfer_checked_pda};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

#[derive(Accounts)]
pub struct WithdrawLaunchpad<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        has_one = authority @ CustomError::Unauthorized,
        has_one = payment_vault,
        has_one = payment_mint,
    )]
    pub project: Account<'info, LaunchpadProject>,

    pub payment_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = payment_mint,
        associated_token::authority = project,
        associated_token::token_program = payment_token_program,
    )]
    pub payment_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = payment_mint,
        associated_token::authority = authority,
        associated_token::token_program = payment_token_program,
    )]
    pub authority_ata: InterfaceAccount<'info, TokenAccount>,

    pub payment_token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn withdraw_funds_handler(ctx: Context<WithdrawLaunchpad>) -> Result<()> {
    let project = &ctx.accounts.project;
    let authority = project.authority;
    let token_mint_key = project.token_mint;
    let bump = project.bump;

    // --- 1. Validar que el proyecto este 100% financiado ---
    require!(
        project.tokens_sold == project.total_supply,
        CustomError::InvalidCalculation
    );

    let amount = ctx.accounts.payment_vault.amount;
    require!(amount > 0, CustomError::InvalidCalculation);

    let seeds: &[&[u8]] = &[
        b"launchpad_project",
        authority.as_ref(),
        token_mint_key.as_ref(),
        &[bump],
    ];

    // --- 2. Transferir todo el payment_vault al authority ---
    transfer_checked_pda(
        ctx.accounts.payment_vault.to_account_info(),
        ctx.accounts.authority_ata.to_account_info(),
        ctx.accounts.payment_mint.to_account_info(),
        ctx.accounts.project.to_account_info(),
        ctx.accounts.payment_token_program.to_account_info(),
        amount,
        ctx.accounts.payment_mint.decimals,
        seeds,
    )?;

    Ok(())
}
