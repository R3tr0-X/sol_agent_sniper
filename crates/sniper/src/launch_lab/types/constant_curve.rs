use std::ops::Add;

use carbon_core::{borsh, CarbonDeserialize};
use super::ceil_div_bn;
use super::super::LaunchLabPool;


#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash, Default
)]
pub struct ConstantCurve {
    pub supply: u64,
    pub total_base_sell: u64,
    pub total_quote_fund_raising: u64,
    pub migrate_type: u8,
}

pub fn constant_curve_swap(pool: &LaunchLabPool, amount: u64, is_base: bool) -> u64 {
    match is_base{
        false => {
            return base_exact_in(pool.virtual_base, pool.virtual_quote, pool.real_base, pool.real_quote, amount)
        },
        true => {
            return quote_exact_in(pool.virtual_base, pool.virtual_quote, pool.real_base, pool.real_quote, amount)
        },
    }
}

 
fn base_exact_in( 
    virtual_base: u64, 
    virtual_quote: u64,
    real_base: u64, 
    real_quote: u64,  
    amount: u64
) -> u64 {
    get_amount_out(
    amount,
        virtual_base.saturating_add(real_base),
        virtual_quote.saturating_sub(real_quote),
    )
}

fn base_exact_out(
    virtual_base: u64, 
    virtual_quote: u64,
    real_base: u64, 
    real_quote: u64,  
    amount: u64
) -> u64 {
    get_amount_in(
        amount,
        virtual_base.saturating_add(real_base),
        virtual_quote.saturating_sub(real_quote),
    )
}

fn quote_exact_in(
    virtual_base: u64, 
    virtual_quote: u64,
    real_base: u64, 
    real_quote: u64,  
    amount: u64
) -> u64 {
    get_amount_out(
        amount,
        virtual_base.saturating_add(real_base),
        virtual_quote.saturating_sub(real_quote),
    )
}

fn quote_exact_out(
    virtual_base: u64, 
    virtual_quote: u64,
    real_base: u64, 
    real_quote: u64,  
    amount: u64
) -> u64 {
    get_amount_in(
        amount,
        virtual_base.saturating_add(real_base),
        virtual_quote.saturating_sub(real_quote),
    )
}

fn get_amount_out(
    amount_in: u64, 
    input_reserve: u64, 
    output_reserve: u64
) -> u64 {
    
    if amount_in == 0 || input_reserve == 0 || output_reserve == 0 {
        return 0;
    }
        
    // Use u128 for intermediate calculations to prevent overflow
    let numerator = (amount_in as u128) * (output_reserve as u128);
    let denominator = (input_reserve as u128) + (amount_in as u128);
        
    if denominator == 0 {
        return 0;
    }
        
    (numerator / denominator) as u64
}

fn get_amount_in(amount_out: u64, input_reserve: u64, output_reserve: u64) -> u64 {
    if amount_out == 0 || input_reserve == 0 || output_reserve == 0 || amount_out >= output_reserve {
        return 0;
    }
        
    // Use u128 for intermediate calculations to prevent overflow
    let numerator = (input_reserve as u128) * (amount_out as u128);
    let denominator = (output_reserve as u128) - (amount_out as u128);
        
    if denominator == 0 {
        return 0;
    }
        
    // Ceiling division equivalent
    ceil_div_bn(numerator, denominator) as u64
}

