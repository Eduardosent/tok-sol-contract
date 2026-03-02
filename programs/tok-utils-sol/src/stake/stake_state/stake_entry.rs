use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct StakeEntry {
    pub staker: Pubkey,
    pub start_timestamp: i64,
    pub expected_rewards_base: u64,
    pub amount: u64,
    pub days: u16,
    pub apr: u16, //bps 10000 = 100%
}
//56 + 8 bytes
