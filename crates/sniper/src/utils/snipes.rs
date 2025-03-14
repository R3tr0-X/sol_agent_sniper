use solana_sdk::pubkey::Pubkey;
use std::collections::HashMap;
use super::RaydiumV4PositionProtector;
use crate::pumpfun::LiquidityPool;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub enum TradeType {
    Raydium, 
    Pumpfun,
}


#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SellInfo {
	pub token: Pubkey,  
    pub sell_amount: u64, 
    pub trade_type: TradeType 
}


#[derive(Debug, Clone)]
pub struct BuyInfo {
	pub token: Pubkey,  
    pub buy_amount: u64, 
    pub trade_type: TradeType 
}

#[derive(Default, Clone)]
pub struct PumpFunLateSnipe {
    pub pool: LiquidityPool,
    pub mint: Pubkey,
    pub token_ata: Pubkey,
    pub bonding_curve: Pubkey,
    pub associated_bonding_curve: Pubkey,
    pub entry_price: f64,
    pub token_bought: u64,
    pub amount_in_sol: u64,
}


#[derive(Default, Clone)]
pub struct RaydiumNewToken {
	pub strategy: RaydiumV4PositionProtector,
	pub mint: Pubkey,
	pub token_ata: Pubkey,
	pub wsol_ata: Pubkey,	
}



#[derive(Default)]
pub struct Snipes {
    pub pumpfun: HashMap<Pubkey, RwLock<PumpFunLateSnipe>>,
    pub raydium: HashMap<Pubkey, RwLock<RaydiumNewToken>>
}
