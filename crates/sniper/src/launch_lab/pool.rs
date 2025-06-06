use anyhow::{Result, format_err};
use solana_sdk::pubkey::Pubkey;
use super::types::*;

pub const TEN_THOUSAND: u128 = 10000;


#[derive(Clone, Default, Debug)]
pub struct LaunchLabPool {
    pub curve_params: CurveParams,
    pub pool_address: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub authority: Pubkey,
    pub platform_config: Pubkey,
    pub lp_fee_basis_points: u64,
    pub virtual_base: u64,
    pub virtual_quote: u64,
    pub real_base: u64, 
    pub real_quote: u64,
    pub base_decimals: u8,
    pub quote_decimals: u8,
    pub is_base: bool
}


impl LaunchLabPool {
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
        match &self.curve_params {
            CurveParams::Constant { data: _ } => {
                return constant_curve_swap(&self, amount_in, is_base)
            },
            CurveParams::Fixed { data: _ } => {
                return fixed_curve_swap(&self, amount_in, is_base)
            },
            CurveParams::Linear { data: _ } => {
                return linear_curve_swap(&self, amount_in, is_base)
            },
        }
    }


}