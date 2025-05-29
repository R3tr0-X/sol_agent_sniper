use anyhow::{Result, format_err};
use solana_sdk::pubkey::Pubkey;

pub const TEN_THOUSAND: u128 = 10000;


#[derive(Clone, Default, Debug)]
pub struct PumpSwapPool {
    pub pool_address: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub lp_mint: Pubkey,
    pub pool_base_token_account: Pubkey,
    pub pool_quote_token_account: Pubkey,
    pub lp_fee_basis_points: u64,
    pub pool_base_reserves: u64,
    pub pool_quote_reserves: u64,
    pub lp_supply: u64,
    pub is_base: bool
}


impl PumpSwapPool {
    pub fn amount_with_slippage(&self, amount: u64, up_towards: bool) -> Result<u64> {
        let amount = amount as u128;
        let slippage_bps = self.lp_fee_basis_points as u128;
               
        let amount_with_slippage = if up_towards {
            amount
                .checked_mul(slippage_bps.checked_add(TEN_THOUSAND).unwrap())
                .unwrap()
                .checked_div(TEN_THOUSAND)
                .unwrap()
        } else {
            amount
                .checked_mul(TEN_THOUSAND.checked_sub(slippage_bps).unwrap())
                .unwrap()
                .checked_div(TEN_THOUSAND)
                .unwrap()
        };
        u64::try_from(amount_with_slippage)
            .map_err(|_| format_err!("failed to read keypair from {}", amount_with_slippage))
    }

    pub fn swap(&self, amount_in: u64, is_base: bool) -> u64 {
        let amount_out;
        match is_base {
            true => {
                let denominator: u128 = self.pool_base_reserves.checked_add(amount_in).unwrap() as u128;
                amount_out = (self.pool_quote_reserves as u128)
                    .checked_mul(amount_in as u128)
                    .unwrap()
                    .checked_div(denominator)
                    .unwrap();
            }, 
            false => {
                let denominator: u128 = self.pool_quote_reserves.checked_add(amount_in).unwrap() as u128;
                amount_out = (self.pool_base_reserves as u128)
                    .checked_mul(amount_in as u128)
                    .unwrap()
                    .checked_div(denominator)
                    .unwrap();
            }
        }
        return amount_out as u64
    }


}