use anyhow::{Result, format_err};

pub const TEN_THOUSAND: u128 = 10000;


#[derive(Debug, Default, Clone)]
pub struct LiquidityPool {
    pub virtual_token_reserve: u64,
    pub virtual_sol_reserve: u64,
    pub total_supply: u64,  // Total supply of liquidity tokens
    pub token_reserve: u64, // Reserve amount of token in the pool
    pub sol_reserve: u64,   // Reserve amount of sol_token in the pool
    pub feebps: u32,
    pub is_complete: bool,

}

impl LiquidityPool {
    pub fn new() -> Self {

        let pool = LiquidityPool {
            virtual_token_reserve: 1073000000000000,
            virtual_sol_reserve: 30000000000,
            total_supply: 1000000000000000,
            token_reserve: 793100000000000,
            sol_reserve: 0, 
            feebps: 100,
            is_complete: false
        };

        pool
    }

    pub fn get_bonding_curve_progress(&self) -> u64 {
        let initial_reserve_tokens = 793100000000000u64;
        let reserved_tokens = self.total_supply - initial_reserve_tokens;

        //206900000000000
        //782476237623763
            

        let left_token = (self.token_reserve as u128).wrapping_sub(reserved_tokens as u128);

        let left_token_product = left_token.wrapping_mul(100);
        let result = ( left_token_product / initial_reserve_tokens as u128) as u64;


        100_u64.wrapping_sub(result)
    }


    pub fn get_buy_price(&self, amount: u64) -> Result<f64, &'static str> {
        if self.is_complete {
            return Err("Curve is complete");
        }

        if amount == 0 {
            return Ok(0.0);
        }

        // Calculate the product of virtual reserves using u128 to avoid overflow
        let n: f64 = (self.virtual_sol_reserve as f64) * (self.virtual_token_reserve as f64);

        // Calculate the new virtual sol reserves after the purchase
        let i: f64 = (self.virtual_sol_reserve as f64) + (amount as f64);

        // Calculate the new virtual token reserves after the purchase
        let r: f64 = n / i + 1.0;


        // Calculate the amount of tokens to be purchased
        let s: f64 = (self.virtual_token_reserve as f64) - r;
      

        // Convert back to u64 and return the minimum of calculated tokens and real reserves
        let s_u64 = s as f64;
        Ok(if s_u64 < self.token_reserve as f64 {
            s_u64
        } else {
            self.token_reserve as f64
        })
    }


    pub fn get_sell_price(&self, amount: u64, /*fee_basis_points: u64*/) -> Result<f64, &'static str> {
        if self.is_complete {
            return Err("Curve is complete");
        }

        if amount == 0 {
            return Ok(0.0);
        }

        // Calculate the proportional amount of virtual sol reserves to be received using u128
        let n: f64 = ((amount as f64) * (self.virtual_sol_reserve as f64))
            / ((self.virtual_token_reserve as f64) + (amount as f64));

        

        // Return the net amount after deducting the fee, converting back to u64
        Ok(n as f64)
    }


    /// Calculates the price to buy out all remaining tokens
    ///
    /// # Arguments
    /// * `amount` - Amount of tokens to buy
    /// * `fee_basis_points` - Fee in basis points (1/100th of a percent)
    pub fn get_buy_out_price(&self, amount: u64, fee_basis_points: u64) -> u64 {
        // Get the effective amount of sol tokens
        let sol_tokens: u128 = if amount < self.sol_reserve {
            self.sol_reserve as u128
        } else {
            amount as u128
        };

        // Calculate total sell value
        let total_sell_value: u128 = (sol_tokens * (self.virtual_sol_reserve as u128))
            / ((self.virtual_token_reserve as u128) - sol_tokens)
            + 1;

        // Calculate fee
        let fee: u128 = (total_sell_value * (fee_basis_points as u128)) / 10000;

        // Return total including fee, converting back to u64
        (total_sell_value + fee) as u64
    }

    pub fn amount_with_slippage(&self, amount: u64, up_towards: bool) -> Result<u64> {
        let amount = amount as u128;
        let slippage_bps = 2 as u128;
               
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

}
