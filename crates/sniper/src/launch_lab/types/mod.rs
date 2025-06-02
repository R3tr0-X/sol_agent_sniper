mod constant_curve;
mod linear_curve;
mod trade_direction;
mod mint_params;
mod curve_params;
mod fixed_curve;
mod vesting_params;
mod pool_status;

pub use curve_params::CurveParams;
pub use mint_params::MintParams;
use num_traits::Zero;
pub use vesting_params::VestingParams;
pub use pool_status::PoolStatus;
pub use trade_direction::TradeDirection;

pub const Q64: u128 = 1u128 << 64;


pub fn ceil_div_bn(amount_a: u64, amount_b: u64) -> u64 {
    if amount_a.is_zero() {           
        return 0;        
    }

    let quotient = amount_a / amount_b;
    match quotient.is_zero() {
        true =>  {
            let remainder = amount_a % amount_b;
            let mut new_quotient = quotient;
            if remainder < 0 {
                new_quotient += 1;
            }   

            return new_quotient;         
        }, 
        false => {
            return 0;
        }
    }
}



