use carbon_core::{borsh, CarbonDeserialize};
use super::Q64;
use super::super::LaunchLabPool;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash, Default
)]
pub struct LinearCurve {
    pub supply: u64,
    pub total_quote_fund_raising: u64,
    pub migrate_type: u8,
}

pub fn linear_curve_swap(pool: &LaunchLabPool, amount: u64, is_base: bool) -> u64 {
    match is_base{
        true => {
            return base_exact_out(pool.real_base, pool.real_quote, pool.virtual_base, amount)
        },
        false => {
            return quote_exact_out(pool.real_base, pool.real_quote, pool.virtual_base, amount)
        },
    }
}


#[inline]
pub fn base_exact_in(
    real_base: u64, 
    real_quote: u64,
    virtual_base: u64, 
    amount: u64
) -> u64 {
    let new_quote = real_quote + amount;
    let term_inside_sqrt = (2u128 * new_quote as u128 * Q64) / virtual_base as u128;
    let sqrt_term = integer_sqrt(term_inside_sqrt) as u64;
    sqrt_term - real_base
}


#[inline]
pub fn base_exact_out(
    real_base: u64, 
    real_quote: u64,
    virtual_base: u64, 
    amount: u64
) -> u64 {
    let new_base = real_base + amount;
    let new_base_squared = (new_base as u128) * (new_base as u128);
    let numerator = (virtual_base as u128) * new_base_squared;
    let denominator = 2u128 * Q64;
        
    let (new_quote_div, new_quote_mod) = (numerator / denominator, numerator % denominator);
    let new_quote = if new_quote_mod == 0 {
        new_quote_div
    } else {
        new_quote_div + 1
    };
        
    (new_quote as u64) - real_quote
}


#[inline]
pub fn quote_exact_in(
    real_base: u64, 
    real_quote: u64,
    virtual_base: u64, 
    amount: u64
) -> u64 {
    let new_base = real_base - amount;
    let new_base_squared = (new_base as u128) * (new_base as u128);
    let numerator = (virtual_base as u128) * new_base_squared;
    let denominator = 2u128 * Q64;
        
    let (new_quote_div, new_quote_mod) = (numerator / denominator, numerator % denominator);
    let new_quote = if new_quote_mod == 0 {
        new_quote_div
    } else {
        new_quote_div + 1
    };
        
    real_quote - (new_quote as u64)
}



#[inline]
pub fn quote_exact_out(
    real_base: u64, 
    real_quote: u64,
    virtual_base: u64, 
    amount: u64
) -> u64 {
        let new_quote = real_quote - amount;
        let term_inside_sqrt = (2u128 * new_quote as u128 * Q64) / virtual_base as u128;
        let sqrt_term = integer_sqrt(term_inside_sqrt) as u64;
        real_base - sqrt_term
}



#[inline]
// For truncated division (JavaScript-like behavior)
pub fn div_mod_truncated(num: u128, v: u128) -> (u128, u128) {
    let q = num / v;  // Truncated division
    let r = num % v;  // Remainder with same sign as dividend
    (q, r)
}



#[inline]
// Integer square root using Newton's method
fn integer_sqrt(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    
    let mut x = n;
    let mut y = (x + 1) / 2;    
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    
    x
}