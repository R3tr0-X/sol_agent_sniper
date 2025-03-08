use anyhow::Result;
use crate::{
    account::AmmInfo,
	instruction::{swap_base_in, swap_base_out},
};

use super::{MarketPubkeys, AMM_PROGRAM, MARKET_PROGRAM};
use solana_sdk::{instruction::Instruction, pubkey::Pubkey};

use super::{amm_utils::authority_id, math::swap_with_slippage, math::SwapDirection};

#[derive(Clone, Default)]
pub struct RaydiumV4Pool{
	pub pool_addr: Pubkey,
	pub pc_mint_amount: u64,
	pub coin_mint_amount: u64,
	pub is_pc: bool,
	pub pool_state: AmmInfo,
	pub market_keys: MarketPubkeys,
}


impl RaydiumV4Pool {

	pub fn update(&mut self, pool_state: AmmInfo, 
		market_keys: MarketPubkeys,
	) {
		self.pool_state = pool_state;
		self.market_keys = market_keys;
	}

	pub fn get_token(&self) -> &Pubkey {
		if self.is_pc {
			return &self.pool_state.pc_vault_mint;
		} else {
			return &self.pool_state.coin_vault_mint;
		}
	}

	
    pub fn get_price(&self, zero_for_one: bool) -> Result<f64, &'static str> {
		if zero_for_one {
			return Ok((self.pc_mint_amount / self.coin_mint_amount) as f64)
		} else {
			return Ok((self.coin_mint_amount / self.pc_mint_amount)as f64)
		}
       
    }

	pub fn swap(&self, amount_in: u64, zero_for_one: bool) -> Result<u64> {

		
		let swap_direction;
		if zero_for_one {
			swap_direction = SwapDirection::PC2Coin;
		} else {
			swap_direction = SwapDirection::Coin2PC;
		}

		Ok(swap_with_slippage(
			self.pc_mint_amount, 
			self.coin_mint_amount, 
			swap_direction,
			amount_in, 
			zero_for_one, 
			2, 
			&self.pool_state,
			self.market_keys.native_coin_total,
			self.market_keys.native_pc_total
		).unwrap())
	}




	pub fn swap_ixes(
		&self,
		user_owner: &Pubkey,
		user_source: &Pubkey,
		user_destination: &Pubkey,
		amount_specified: u64,
		other_amount_threshold: u64,
		swap_in: bool,
	) -> Result<Instruction> {
	
		let authority = authority_id(
			&AMM_PROGRAM,
			self.pool_state.nonce as u8,
		).unwrap();
	
		
		let swap_instruction = if swap_in{
			swap_base_in(
				&self.pool_addr,
				&authority,
				&self.pool_state.open_orders,
				&self.pool_state.target_orders,
				&self.pool_state.coin_vault,
				&self.pool_state.pc_vault,
				&MARKET_PROGRAM,
				&self.pool_state.market,
				&self.market_keys.bids,
				&self.market_keys.asks,
				&self.market_keys.event_q,
				&self.market_keys.coin_vault,
				&self.market_keys.pc_vault,
				&self.market_keys.vault_signer_key,
				user_source,
				user_destination,
				user_owner,
	
				amount_specified,
				other_amount_threshold,
			)?
		} else {
			swap_base_out(
					&self.pool_addr,
				&authority,
				&self.pool_state.open_orders,
				&self.pool_state.coin_vault,
				&self.pool_state.pc_vault,
				&self.pool_state.market_program,
				&self.pool_state.market,
				&self.market_keys.bids,
				&self.market_keys.asks,
				&self.market_keys.event_q,
				&self.market_keys.coin_vault,
				&self.market_keys.pc_vault,
				&self.market_keys.vault_signer_key,
				user_source,
				user_destination,
				user_owner,
				other_amount_threshold,
				amount_specified,
			)?
		};
	
		Ok(swap_instruction)
	}
}
