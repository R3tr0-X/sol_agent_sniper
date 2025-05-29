use anyhow::{Result, format_err};
use crate::{types::AmmStatus, AmmInfo, error::AmmError};

use super::calculate::{Calculator, CheckedCeilDiv, InvariantPool, InvariantToken, RoundDirection, SwapDirection, U128};

pub const TEN_THOUSAND: u128 = 10000;

pub fn amount_with_slippage(amount: u64, slippage_bps: u64, up_towards: bool) -> Result<u64> {
    let amount = amount as u128;
    let slippage_bps = slippage_bps as u128;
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

#[allow(dead_code)]
fn deposit_exact_amount(
    pc_vault_amount_without_pnl: u64,
    coin_vault_amount_without_pnl: u64,
    input_amount: u64,
    base_side: u64,
    amm: &AmmInfo
) -> Result<(u64, u64, u64)> {
    // calc deposit amount
    let invariant = InvariantToken {
        token_coin: coin_vault_amount_without_pnl,
        token_pc: pc_vault_amount_without_pnl,
    };

    let deduct_pc_amount;
    let deduct_coin_amount;
    let mint_lp_amount;

    match base_side {
        0 => {
            // input amount is coin
            let deduct_pc_amount = invariant
                .exchange_coin_to_pc(input_amount, RoundDirection::Ceiling)
                .unwrap();

            deduct_coin_amount = input_amount;

            // coin_amount/ (total_coin_amount + coin_amount)  = output / (lp_mint.supply + output) =>  output = coin_amount / total_coin_amount * lp_mint.supply
            let invariant_coin = InvariantPool {
                token_input: deduct_coin_amount,
                token_total:  coin_vault_amount_without_pnl,
            };
            
            mint_lp_amount = invariant_coin
                .exchange_token_to_pool(amm.lp_amount, RoundDirection::Floor)
                .ok_or(AmmError::CalculationExRateFailure)?;


                Ok((deduct_pc_amount, deduct_coin_amount, mint_lp_amount))
            }
            _ => {
            // input amount is pc
            deduct_coin_amount = invariant
                .exchange_pc_to_coin(input_amount, RoundDirection::Ceiling)
                .unwrap();

            deduct_pc_amount = input_amount;

            // coin_amount/ (total_coin_amount + coin_amount)  = output / (lp_mint.supply + output) =>  output = coin_amount / total_coin_amount * lp_mint.supply
            let invariant_coin = InvariantPool {
                token_input: deduct_pc_amount,
                token_total: pc_vault_amount_without_pnl
            };

            let mint_lp_amount = invariant_coin
                .exchange_pool_to_token(amm.lp_amount, RoundDirection::Floor)
                .ok_or(AmmError::CalculationExRateFailure)?;

            Ok((deduct_pc_amount, deduct_coin_amount, mint_lp_amount))
        }
    }
}

fn withdraw_exact_amounts(
    pc_vault_amount_without_pnl: u64,
    coin_vault_amount_without_pnl: u64,
    pool_lp_amount: u64,
    withdraw_lp_amount: u64,
) -> Result<(u64, u64)> {
    // calc withdraw amount
    let invariant = InvariantPool {
        token_input: withdraw_lp_amount,
        token_total: pool_lp_amount,
    };
    let pc_amount = invariant
        .exchange_pool_to_token(
            pc_vault_amount_without_pnl,
            RoundDirection::Floor,
        )
        .unwrap();
    let coin_amount = invariant
        .exchange_pool_to_token(
            coin_vault_amount_without_pnl,
            RoundDirection::Floor,
        )
        .unwrap();

    Ok((pc_amount, coin_amount))
}

fn swap_exact_amount(
    pc_vault_amount: u64,
    coin_vault_amount: u64,
    swap_fee_numerator: u64,
    swap_fee_denominator: u64,
    swap_direction: SwapDirection,
    amount_specified: u64,
    swap_base_in: bool,
) -> Result<u64> {
    let other_amount_threshold = if swap_base_in {
        let swap_fee = U128::from(amount_specified)
            .checked_mul(swap_fee_numerator.into())
            .unwrap()
            .checked_ceil_div(swap_fee_denominator.into())
            .unwrap()
            .0;
        let swap_in_after_deduct_fee = U128::from(amount_specified).checked_sub(swap_fee).unwrap();
        let swap_amount_out = Calculator::swap_token_amount_base_in(
            swap_in_after_deduct_fee,
            pc_vault_amount.into(),
            coin_vault_amount.into(),
            swap_direction,
        )
        .as_u64();
        swap_amount_out
    } else {
        let swap_in_before_add_fee = Calculator::swap_token_amount_base_out(
            amount_specified.into(),
            pc_vault_amount.into(),
            coin_vault_amount.into(),
            swap_direction,
        );
        let swap_in_after_add_fee = swap_in_before_add_fee
            .checked_mul(swap_fee_denominator.into())
            .unwrap()
            .checked_ceil_div(
                (swap_fee_denominator
                    .checked_sub(swap_fee_numerator)
                    .unwrap())
                .into(),
            )
            .unwrap()
            .0
            .as_u64();

        swap_in_after_add_fee
    };

    Ok(other_amount_threshold)
}



#[allow(dead_code)]
pub fn deposit_amount_with_slippage(
    amm: &AmmInfo,
    amm_pc_amount: u64,
    amm_coin_amount: u64,
    amount_specified: u64,
    another_min_limit: bool,
    base_side: u64,
    pc_total_in_serum: u64,    
    coin_total_in_serum: u64,
    slippage_bps: u64,
) -> Result<(u64, u64, Option<u64>)> {

    let enable_orderbook;
    if AmmStatus::from_u64(amm.status).orderbook_permission() {
        enable_orderbook = true;
    } else {
        enable_orderbook = false;
    }

    let (total_pc_without_take_pnl, total_coin_without_take_pnl) = if enable_orderbook {  
        Calculator::calc_total_without_take_pnl(
            amm_pc_amount,
            amm_coin_amount,
            &amm,
            pc_total_in_serum,
            coin_total_in_serum,
        )?
    } else {
        Calculator::calc_total_without_take_pnl_no_orderbook(
            amm_pc_amount,
            amm_coin_amount,
                &amm,
        )?
    };


    let (deduct_pc_amount, deduct_coin_amount, _mint_lp) = deposit_exact_amount(
            total_pc_without_take_pnl,
        total_coin_without_take_pnl,
        amount_specified,
        base_side,
        amm
    )?;

    match base_side {
        0 => {
            let max_coin_amout = amount_specified;
            let max_pc_amount =
                amount_with_slippage(deduct_pc_amount, slippage_bps, true)?;
            let min_pc_amount = if another_min_limit {
                Some(amount_with_slippage(
                    deduct_pc_amount,
                    slippage_bps,
                    false,
                )?)
            } else {
                None
            };
            return Ok((max_coin_amout, max_pc_amount, min_pc_amount));
        }
        _ => {
            let max_coin_amount =
                amount_with_slippage(deduct_coin_amount, slippage_bps, true)?;
            let min_coin_amount = if another_min_limit {
                Some(amount_with_slippage(
                    deduct_coin_amount,
                    slippage_bps,
                    false,
                )?)
            } else {
                None
            };
            let max_pc_amount = amount_specified;
            return Ok((max_coin_amount, max_pc_amount, min_coin_amount));
        }
    }

}


#[allow(dead_code)]
pub fn deposit_amount_with_slippage_mut(
    amm: &mut AmmInfo,
    amm_pc_amount: &mut u64,
    amm_coin_amount: &mut u64,
    amount_specified: u64,
    another_min_limit: bool,
    base_side: u64,
    pc_total_in_serum: u64,    
    coin_total_in_serum: u64,
    slippage_bps: u64,
) -> Result<(u64, u64, Option<u64>)> {

    let enable_orderbook;
    if AmmStatus::from_u64(amm.status).orderbook_permission() {
        enable_orderbook = true;
    } else {
        enable_orderbook = false;
    }

    let (total_pc_without_take_pnl, total_coin_without_take_pnl) = if enable_orderbook {  
        Calculator::calc_total_without_take_pnl(
            *amm_pc_amount,
            *amm_coin_amount,
            &amm,
            pc_total_in_serum,
            coin_total_in_serum,
        )?
    } else {
        Calculator::calc_total_without_take_pnl_no_orderbook(
            *amm_pc_amount,
            *amm_coin_amount,
                &amm,
        )?
    };


    let (deduct_pc_amount, deduct_coin_amount, mint_lp) = deposit_exact_amount(
            total_pc_without_take_pnl,
        total_coin_without_take_pnl,
        amount_specified,
        base_side,
        amm
    )?;

   
   amm.lp_amount = mint_lp;
   

    match base_side {
        0 => {
            *amm_coin_amount += deduct_coin_amount;
            let max_coin_amout = amount_specified;
            let max_pc_amount =
                amount_with_slippage(deduct_pc_amount, slippage_bps, true)?;
            let min_pc_amount = if another_min_limit {
                Some(amount_with_slippage(
                    deduct_pc_amount,
                    slippage_bps,
                    false,
                )?)
            } else {
                None
            };
            return Ok((max_coin_amout, max_pc_amount, min_pc_amount));
        }
        _ => {
            *amm_pc_amount += deduct_pc_amount;
            let max_coin_amount =
                amount_with_slippage(deduct_coin_amount, slippage_bps, true)?;
            let min_coin_amount = if another_min_limit {
                Some(amount_with_slippage(
                    deduct_coin_amount,
                    slippage_bps,
                    false,
                )?)
            } else {
                None
            };
            let max_pc_amount = amount_specified;
            return Ok((max_coin_amount, max_pc_amount, min_coin_amount));
        }
    }

}

#[allow(dead_code)]
pub fn withdraw_amounts_with_slippage(
    amm: &AmmInfo,
    amm_pc_amount: u64,
    amm_coin_amount: u64,
    withdraw_lp_amount: u64,
    pc_total_in_serum: u64,    
    coin_total_in_serum: u64,
    slippage_bps_opt: Option<u64>,
) -> Result<(Option<u64>, Option<u64>)> {


    let enable_orderbook;
    if AmmStatus::from_u64(amm.status).orderbook_permission() {
        enable_orderbook = true;
    } else {
        enable_orderbook = false;
    }

    let (total_pc_without_take_pnl, total_coin_without_take_pnl) = if enable_orderbook {  
        Calculator::calc_total_without_take_pnl(
            amm_pc_amount,
            amm_coin_amount,
            &amm,
            pc_total_in_serum,
            coin_total_in_serum,
        )?
    } else {
        Calculator::calc_total_without_take_pnl_no_orderbook(
            amm_pc_amount,
            amm_coin_amount,
                &amm,
        )?
    };



    let (receive_min_coin_amount, receive_min_pc_amount) =
        if let Some(slippage_bps) = slippage_bps_opt {
            let (receive_pc_amount, receive_coin_amount) = withdraw_exact_amounts(
                total_pc_without_take_pnl,
                total_coin_without_take_pnl,
                amm.lp_amount,
                withdraw_lp_amount,
            )?;
            let receive_min_pc_amount =
                amount_with_slippage(receive_pc_amount, slippage_bps, false)?;
            let receive_min_coin_amount =
                amount_with_slippage(receive_coin_amount, slippage_bps, false)?;
            (Some(receive_min_coin_amount), Some(receive_min_pc_amount))
        } else {
            (None, None)
        };

    Ok((receive_min_coin_amount, receive_min_pc_amount))
}

pub fn swap_with_slippage(
    pc_vault_amount: u64,
    coin_vault_amount: u64,
    swap_direction: SwapDirection,
    amount_specified: u64,
    swap_base_in: bool,
    slippage_bps: u64,
    amm: &AmmInfo,
    coin_total_in_serum: u64,
    pc_total_in_serum: u64,    
) -> Result<u64> {

    let enable_orderbook;
    if AmmStatus::from_u64(amm.status).orderbook_permission() {
        enable_orderbook = true;
    } else {
        enable_orderbook = false;
    }

    let (total_pc_without_take_pnl, total_coin_without_take_pnl) = if enable_orderbook {  
        Calculator::calc_total_without_take_pnl(
            pc_vault_amount,
            coin_vault_amount,
            &amm,
            pc_total_in_serum,
            coin_total_in_serum,
        )?
    } else {
        Calculator::calc_total_without_take_pnl_no_orderbook(
            pc_vault_amount,
            coin_vault_amount,
                &amm,
        )?
    };


    let other_amount_threshold = swap_exact_amount(
        total_pc_without_take_pnl,
        total_coin_without_take_pnl,
        amm.fees.swap_fee_numerator,
        amm.fees.swap_fee_denominator,
        swap_direction,
        amount_specified,
        swap_base_in,
    )?;

    let other_amount_threshold = if swap_base_in {
        // min out
        amount_with_slippage(other_amount_threshold, slippage_bps, false)?
    } else {
        // max in
        amount_with_slippage(other_amount_threshold, slippage_bps, true)?
    };
    Ok(other_amount_threshold)
}