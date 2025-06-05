use solana_sdk::pubkey::Pubkey;
use std::collections::HashMap;
use super::RaydiumV4PositionProtector;
use super::PumpfunPositionProtector;
use super::PumpSwapPositionProtector;
use super::LaunchLabPositionProtector;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub enum TradeType {
    Raydium, 
    Pumpfun,
    PumpSwap,
    LaunchLab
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
pub struct PumpFunSnipe {
    pub strategy: PumpfunPositionProtector,
    pub mint: Pubkey,
    pub token_ata: Pubkey,
    pub bonding_curve: Pubkey,
    pub associated_bonding_curve: Pubkey,
    pub token_bought: u64,
    pub amount_in_sol: u64,
}

#[derive(Default, Clone)]
pub struct PumpSwapSnipe {
    pub strategy: PumpSwapPositionProtector,
    pub mint: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub associated_token_program: Pubkey,
    pub token_ata: Pubkey,
    pub wsol_ata: Pubkey,
}


#[derive(Default, Clone)]
pub struct RaydiumNewToken {
	pub strategy: RaydiumV4PositionProtector,
	pub mint: Pubkey,
	pub token_ata: Pubkey,
	pub wsol_ata: Pubkey,	
}


#[derive(Default, Clone)]
pub struct LaunchLabToken {
	pub strategy: LaunchLabPositionProtector,
	pub mint: Pubkey,
	pub token_ata: Pubkey,
	pub wsol_ata: Pubkey,	
}



#[derive(Default)]
pub struct Snipes {
    pub pumpfun: HashMap<Pubkey, RwLock<PumpFunSnipe>>,
    pub pumpswap: HashMap<Pubkey, RwLock<PumpSwapSnipe>>,
    pub pumpswap_mint_token: HashMap<Pubkey, Pubkey>,
    pub launchlab_mint_pool: HashMap<Pubkey, Pubkey>,
    pub raydium: HashMap<Pubkey, RwLock<RaydiumNewToken>>,
    pub launchlab: HashMap<Pubkey, RwLock<LaunchLabToken>>
}
