use carbon_core::{borsh, CarbonDeserialize};
use num_traits::Zero;
use super::super::account::PoolState;
use super::Q64;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
pub struct LinearCurve {
    pub supply: u64,
    pub total_quote_fund_raising: u64,
    pub migrate_type: u8,
}


fn buy_base_exact(
    pool_info: &PoolState, 
    amount: u64
) -> u64 {
    let new_quote = pool_info.real_quote + amount;
    let term_inside_sqrt = 2 * (new_quote as u128 * Q64) / pool_info.virtual_quote as u128;
    let term_inside_decimal = term_inside_sqrt as f64;
    let sqrt_term =  term_inside_decimal.sqrt() as u64;
    let amount_out = sqrt_term - pool_info.real_base;

    return amount_out;
  }

fn buy_quote_exact(
    pool_info: &PoolState, 
    amount: u64
) -> u64 {

    let new_base = pool_info.real_base + amount;
    let new_base_squared = new_base * new_base;
    let (new_quote_div, new_quote_mod) = div_mod_truncated((pool_info.virtual_base * new_base_squared) as u128, 2 * Q64);
    let new_quote = match new_quote_mod.is_zero() {
        true => {
            new_quote_div as u64
        },
        false => {
            (new_quote_div + 1) as u64
        }
    }; 
    return new_quote - pool_info.real_base
  }

  pub fn sell_exact_in(
     pool_info: &PoolState, 
     amount: u64
  ) -> u64 {
    let new_base = pool_info.real_base - amount;
    let new_base_squared = new_base * new_base;

    let (new_quote_div, new_quote_mod) = div_mod_truncated((pool_info.virtual_base * new_base_squared) as u128, 2 * Q64);
    let new_quote = match new_quote_mod.is_zero() {
        true => {
            new_quote_div as u64
        },
        false => {
            (new_quote_div + 1) as u64
        }
    }; 

    return pool_info.real_base - new_quote;
  }

//   pub fn sell_exact_out(
//     pool_info: &PoolState, 
//     amount: u64
//   ) -> u64 {
//     let new_base = pool_info.real_quo.sub(amount);
//     const termInsideSqrt = new BN(2).mul(newB).mul(Q64).div(poolInfo.virtualA);

//     const sqrtTerm = new BN(new Decimal(termInsideSqrt.toString()).sqrt().toFixed(0));

//     const amountIn = poolInfo.realA.sub(sqrtTerm);

//     return amountIn;
//   }


// For truncated division (JavaScript-like behavior)
pub fn div_mod_truncated(num: u128, v: u128) -> (u128, u128) {
    let q = num / v;  // Truncated division
    let r = num % v;  // Remainder with same sign as dividend
    (q, r)
}