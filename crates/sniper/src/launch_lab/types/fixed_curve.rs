use carbon_core::{borsh, CarbonDeserialize};
use super::ceil_div_bn;
use super::super::LaunchLabPool;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash, Default
)]
pub struct FixedCurve {
    pub supply: u64,
    pub total_quote_fund_raising: u64,
    pub migrate_type: u8,
}

pub fn fixed_curve_swap(pool: &LaunchLabPool, amount: u64, is_base: bool) -> u64 {
    match is_base{
        true => {
            return base_exact_out(pool.virtual_base, pool.virtual_quote, amount)
        },
        false => {
            return quote_exact_out(pool.virtual_base, pool.virtual_quote, amount)
        },
    }
}

fn base_exact_in(virtual_base: u64, virtual_quote: u64, amount: u64) -> u64 {
    get_amount_out(amount, virtual_base, virtual_quote)
}

fn base_exact_out(virtual_base: u64, virtual_quote: u64, amount: u64) -> u64 {
    get_amount_in(amount, virtual_base, virtual_quote)
}

fn quote_exact_in(virtual_base: u64, virtual_quote: u64, amount: u64) -> u64 {
    get_amount_out(amount, virtual_base, virtual_quote)
}

fn quote_exact_out(virtual_base: u64, virtual_quote: u64, amount: u64) -> u64 {
    get_amount_in(amount, virtual_base, virtual_quote)
}

fn get_amount_out(amount_in: u64, init_input: u64, init_output: u64) -> u64 {
    let numerator = (init_output as u128) * (amount_in as u128);
    let amount_out = numerator / (init_input as u128);
    amount_out as u64
}

fn get_amount_in(amount_out: u64, init_input: u64, init_output: u64) -> u64 {
    let numerator = (init_input as u128) * (amount_out as u128);
    let amount_in = ceil_div_bn(numerator, init_output as u128);
    amount_in as u64
}