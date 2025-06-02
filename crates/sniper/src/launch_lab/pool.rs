use anyhow::{Result, format_err};
use solana_sdk::pubkey::Pubkey;

pub const TEN_THOUSAND: u128 = 10000;


#[derive(Clone, Default, Debug)]
pub struct LaunchLabPool {
    pub pool_address: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub lp_fee_basis_points: u64,
    pub virtual_base: u64,
    pub virtual_quote: u64,
    pub real_base: u64, 
    pub real_quote: u64,
    pub base_decimals: u8,
    pub quote_decimals: u8,
    pub migrate_type: u8,
    pub is_base: bool
}


impl LaunchLabPool {
    pub fn amount_with_slippage(&self, amount: u64, up_towards: bool) -> Result<u64> {
        return Ok(1)
    }

    pub fn swap(&self, amount_in: u64, is_base: bool) -> u64 {
        
        return 1
    }


}