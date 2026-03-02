use crate::{
    error::CustomError,
    launchpad_state::LaunchpadProject,
    utils::{transfer_checked_pda, transfer_checked_wallet, SafeMath},
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

#[derive(Accounts)]
pub struct BuyTokens<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(
        mut,
        has_one = token_vault,
        has_one = payment_vault,
        has_one = token_mint,
        has_one = payment_mint,
    )]
    pub project: Account<'info, LaunchpadProject>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub payment_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = payment_mint,
        associated_token::authority = buyer,
        associated_token::token_program = payment_token_program,
    )]
    pub buyer_payment_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = buyer,
        associated_token::mint = token_mint,
        associated_token::authority = buyer,
        associated_token::token_program = token_program,
    )]
    pub buyer_token_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = project,
        associated_token::token_program = token_program,
    )]
    pub token_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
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

pub fn buy_tokens_handler(ctx: Context<BuyTokens>, amount: u64) -> Result<()> {
    let project = &ctx.accounts.project;
    let authority = project.authority;
    let token_mint_key = ctx.accounts.token_mint.key();
    let bump = project.bump;

    // --- 1. Validar que haya suficientes tokens disponibles ---
    let tokens_available = project.total_supply.safe_sub(project.tokens_sold)?;
    require!(amount <= tokens_available, CustomError::InvalidCalculation);

    // --- 2. Calcular costo en payment_mint ---
    let payment_amount = (amount as u128)
        .safe_mul(project.price_per_token as u128)?
        .safe_div(10u128.pow(ctx.accounts.token_mint.decimals as u32))?
        as u64;

    // --- 3. Transferir pago del buyer al payment_vault ---
    transfer_checked_wallet(
        ctx.accounts.buyer_payment_ata.to_account_info(),
        ctx.accounts.payment_vault.to_account_info(),
        ctx.accounts.payment_mint.to_account_info(),
        ctx.accounts.buyer.to_account_info(),
        ctx.accounts.payment_token_program.to_account_info(),
        payment_amount,
        ctx.accounts.payment_mint.decimals,
    )?;

    // Seeds del project PDA para firmar
    let seeds: &[&[u8]] = &[
        b"launchpad_project",
        authority.as_ref(),
        token_mint_key.as_ref(),
        &[bump],
    ];

    // --- 4. Transferir tokens al buyer desde token_vault ---
    transfer_checked_pda(
        ctx.accounts.token_vault.to_account_info(),
        ctx.accounts.buyer_token_ata.to_account_info(),
        ctx.accounts.token_mint.to_account_info(),
        ctx.accounts.project.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        amount,
        ctx.accounts.token_mint.decimals,
        seeds,
    )?;

    // --- 5. Actualizar estado ---
    ctx.accounts.project.tokens_sold = project.tokens_sold.safe_add(amount)?;

    Ok(())
}
