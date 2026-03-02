use crate::{launchpad_state::LaunchpadProject, utils::transfer_checked_wallet};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

#[derive(Accounts)]
pub struct CreateProject<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = LaunchpadProject::INIT_SPACE + 8,
        seeds = [b"launchpad_project", authority.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub project: Account<'info, LaunchpadProject>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub payment_mint: InterfaceAccount<'info, Mint>,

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
        associated_token::authority = project,
        associated_token::token_program = token_program,
    )]
    pub token_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = authority,
        associated_token::mint = payment_mint,
        associated_token::authority = project,
        associated_token::token_program = payment_token_program,
    )]
    pub payment_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub payment_token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn create_project_handler(
    ctx: Context<CreateProject>,
    price_per_token: u64,
    total_supply: u64,
) -> Result<()> {
    let project = &mut ctx.accounts.project;
    project.authority = ctx.accounts.authority.key();
    project.token_mint = ctx.accounts.token_mint.key();
    project.payment_mint = ctx.accounts.payment_mint.key();
    project.token_vault = ctx.accounts.token_vault.key();
    project.payment_vault = ctx.accounts.payment_vault.key();
    project.price_per_token = price_per_token;
    project.total_supply = total_supply;
    project.tokens_sold = 0;
    project.bump = ctx.bumps.project;

    transfer_checked_wallet(
        ctx.accounts.authority_ata.to_account_info(),
        ctx.accounts.token_vault.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.authority.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        total_supply,
        ctx.accounts.token_mint.decimals,
    )?;

    Ok(())
}
