use anchor_lang::prelude::*;
use anchor_spl::{
    token::{self, Transfer},
    token_interface::{self, TransferChecked},
};

// ============================================================================
// CHECKED TRANSFERS (Safer, requires Mint + Decimals. For Token2022 & RWA)
// ============================================================================

// Helper for checked transfers signed by a PDA
pub fn transfer_checked_pda<'info>(
    from: AccountInfo<'info>,
    to: AccountInfo<'info>,
    mint: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    token_program: AccountInfo<'info>,
    amount: u64,
    decimals: u8,
    signer_seeds: &[&[u8]],
) -> Result<()> {
    let cpi_accounts = TransferChecked {
        from,
        mint,
        to,
        authority,
    };

    let signers_seeds = &[signer_seeds];
    let cpi_ctx = CpiContext::new_with_signer(token_program, cpi_accounts, signers_seeds);
    token_interface::transfer_checked(cpi_ctx, amount, decimals)
}

// Helper for checked transfers signed by a Wallet
pub fn transfer_checked_wallet<'info>(
    from: AccountInfo<'info>,
    to: AccountInfo<'info>,
    mint: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    token_program: AccountInfo<'info>,
    amount: u64,
    decimals: u8,
) -> Result<()> {
    let cpi_accounts = TransferChecked {
        from,
        mint,
        to,
        authority,
    };

    let cpi_ctx = CpiContext::new(token_program, cpi_accounts);
    token_interface::transfer_checked(cpi_ctx, amount, decimals)
}

// ============================================================================
// STANDARD TRANSFERS (Classic SPL, No Mint/Decimals needed. For USDC/Payment)
// ============================================================================

// Helper for standard transfers signed by a PDA
pub fn transfer_pda<'info>(
    from: AccountInfo<'info>,
    to: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    token_program: AccountInfo<'info>,
    amount: u64,
    signer_seeds: &[&[u8]],
) -> Result<()> {
    let cpi_accounts = Transfer {
        from,
        to,
        authority,
    };

    // Note: uses 'transfer' struct and method, not 'checked'
    let signers_seeds = &[signer_seeds];
    let cpi_ctx = CpiContext::new_with_signer(token_program, cpi_accounts, signers_seeds);
    token::transfer(cpi_ctx, amount)
}

// Helper for standard transfers signed by a Wallet
pub fn transfer_wallet<'info>(
    from: AccountInfo<'info>,
    to: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    token_program: AccountInfo<'info>,
    amount: u64,
) -> Result<()> {
    let cpi_accounts = Transfer {
        from,
        to,
        authority,
    };

    // Note: uses 'transfer' struct and method, not 'checked'
    let cpi_ctx = CpiContext::new(token_program, cpi_accounts);
    token::transfer(cpi_ctx, amount)
}
