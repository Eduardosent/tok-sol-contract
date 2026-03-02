use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct LaunchpadProject {
    pub authority: Pubkey,
    pub token_mint: Pubkey,
    pub payment_mint: Pubkey,
    pub token_vault: Pubkey,
    pub payment_vault: Pubkey,
    pub price_per_token: u64,
    pub total_supply: u64,
    pub tokens_sold: u64,
    pub bump: u8,
}
