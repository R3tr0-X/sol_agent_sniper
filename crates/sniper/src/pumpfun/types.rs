use borsh::{BorshDeserialize, BorshSerialize};
use solana_sdk::pubkey::Pubkey;
use anyhow::Result;



pub const TRADE_EVENT_SIZE: usize = 32 + 8 + 8 + 1 + 32 + 8 + 8 + 8;

#[derive(BorshSerialize, BorshDeserialize, Clone, Debug)]
pub struct TradeEvent {
    pub mint: Pubkey,
    pub sol_amount: u64,
    pub token_amount: u64,
    pub is_buy: bool,
    pub user: Pubkey,
    pub timestamp: i64,
    pub virtual_sol_reserves: u64,
    pub virtual_token_reserves: u64,
}

impl TradeEvent {
    /// Returns `is_buy` as a boolean.
    pub fn is_buy_bool(&self) -> bool {
        self.is_buy
    }

    pub fn get_sol_amount(&self) -> u64 {
        self.sol_amount
    }

    pub fn get_token_amount(&self) -> u64 {
        self.token_amount
    }

    pub fn get_timestamp(&self) -> i64 {
        self.timestamp
    }

    pub fn get_virtual_sol_reserves(&self) -> u64 {
        self.virtual_sol_reserves
    }

    pub fn get_virtual_token_reserves(&self) -> u64 {
        self.virtual_token_reserves
    }

    /// Decodes from bytes, ensuring proper type management.
    #[inline(never)]
    pub fn decode_trade_event(mut trade_event_data: &[u8]) -> Result<Self> {
        let deserialized = Self::deserialize(&mut trade_event_data).unwrap();
        Ok(deserialized)
    }
}
