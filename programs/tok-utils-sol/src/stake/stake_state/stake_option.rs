use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct StakeOption {
    pub stake_pool: Pubkey,
    pub days: u16,
    pub apr: u16,
    pub is_active: bool,
}
