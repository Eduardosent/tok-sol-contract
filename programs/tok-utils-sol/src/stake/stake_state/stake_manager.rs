use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct StakeManager {
    pub staker: Pubkey,
    pub total_staked: u64,
    pub base_claimed: u64,
    pub stake_counter: u16,
}
