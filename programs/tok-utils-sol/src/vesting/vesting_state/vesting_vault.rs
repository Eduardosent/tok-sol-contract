use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct VestingVault {
    pub authority: Pubkey,
    pub receiver: Pubkey,
    pub token_mint: Pubkey,
    pub token_vault: Pubkey,
    pub start_timestamp: i64,
    pub total_allocation: u64,
    pub cliff_days: u16,
    pub interval_days: u16,
    pub release_amount: u64,
    pub id: u8,
    pub bump: u8,
}
