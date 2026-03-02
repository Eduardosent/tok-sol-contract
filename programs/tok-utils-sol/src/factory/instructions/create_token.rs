use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, spl_token_2022};
use anchor_spl::token_interface::{Mint, Token2022};
// Necesitas importar estas interfaces directamente
use solana_program::program::invoke;
use spl_token_metadata_interface::instruction::initialize as initialize_metadata;

pub fn create_token_with_metadata(
    ctx: Context<CreateToken>,
    name: String,
    symbol: String,
    uri: String,
) -> Result<()> {
    // 1. Inicializar el Metadata Pointer (CPI manual)
    // Esto le dice al mint que su metadata está en su propia cuenta
    let ix = spl_token_2022::extension::metadata_pointer::instruction::initialize(
        &ctx.accounts.token_program.key(),
        &ctx.accounts.mint.key(),
        Some(ctx.accounts.payer.key()), // Authority que puede cambiar el puntero
        Some(ctx.accounts.mint.key()),  // La dirección donde vive la metadata (sí mismo)
    )?;
    invoke(
        &ix,
        &[
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.payer.to_account_info(),
        ],
    )?;

    // 2. Inicializar el Mint (estándar)
    let cpi_accounts = token_2022::InitializeMint2 {
        mint: ctx.accounts.mint.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token_2022::initialize_mint2(
        cpi_ctx,
        9,
        &ctx.accounts.payer.key(),
        Some(&ctx.accounts.payer.key()),
    )?;

    // 3. Inicializar la Metadata (La parte que reemplaza a Metaplex)
    let ix = initialize_metadata(
        &ctx.accounts.token_program.key(),
        &ctx.accounts.mint.key(),  // metadata
        &ctx.accounts.payer.key(), // update authority
        &ctx.accounts.mint.key(),  // mint
        &ctx.accounts.payer.key(), // mint authority
        name,
        symbol,
        uri,
    );
    invoke(
        &ix,
        &[
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.payer.to_account_info(),
        ],
    )?;

    Ok(())
}

#[derive(Accounts)]
pub struct CreateToken<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        // CÁLCULO DE ESPACIO: Importante para no pagar de más ni quedarte corto
        // Mint base + MetadataPointer + Espacio para los strings de metadata
        space = 8 + 170 + 100,
        owner = token_program.key(),
    )]
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}
