use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace, Default)]
pub struct StakePool {
    pub authority: Pubkey,
    pub token_mint: Pubkey,
    pub deposit_vault: Pubkey,
    pub reward_vault: Pubkey,
    pub total_pool: u64,
    pub pending_rewards: u64,
    pub dust_limit: u64,
    pub bump: u8,
}
