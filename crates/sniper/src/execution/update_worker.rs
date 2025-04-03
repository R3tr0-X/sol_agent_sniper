use anyhow::Ok;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::program_pack::Pack;
use tokio::sync::{broadcast::error::RecvError, RwLock};
use log::error;
use std::sync::Arc;
use raydium::{decode_raydiumv4_account, RaydiumAmmV4Account, get_keys_for_market, get_queue_data};
use crate::pumpfun::{TRADE_EVENT_SIZE, TradeEvent, LAMPORTS_PER_SOL, decode_pumpfun_account};
use crate::utils::{
    AccountMap, BlockTxLogs, Broadcaster, BuyInfo, EventStackFrame, LatestBlock, PoolUpdate, SellInfo, Snipes, TradeType
};

use super::SniperConfig;


#[allow(unused_assignments)]
pub async fn update_worker(
    rpc_client: Arc<RpcClient>,
    config: Arc<SniperConfig>,
    snipes: Arc<RwLock<Snipes>>,
    latest_block: Arc<RwLock<LatestBlock>>,
    account_map: Arc<AccountMap>,
    tx_log_channel: Broadcaster<BlockTxLogs>,
    sell_channel: Broadcaster<Vec<SellInfo>>,
    buy_channel: Broadcaster<Vec<BuyInfo>>
) -> anyhow::Result<()> {
    


    let mut tx_log_rx = tx_log_channel.subscribe().await;

   
    loop { 

        let mut buys = Vec::new();
        let mut sells = Vec::new();
    
        tokio::select! {
            msg = tx_log_rx.recv() => {                
                let tx_logs: anyhow::Result<BlockTxLogs, RecvError> = msg;     

                let latest_read = latest_block.read().await;  

                // Update Pumpfun Through Logs            
                if tx_logs.is_ok() {
                    let logs = tx_logs.unwrap().logs;
                    let mut stack_frame = EventStackFrame::new();

                    for log in logs.into_iter() {
                        stack_frame.in_frame(log);
                    }

                    pumpfun_update_task(
                        &account_map,
                        latest_read.slot,
                        &stack_frame.return_data, 
                        &mut buys,
                        &config,                            
                        &snipes
                    ).await.unwrap();

                    stack_frame.clear();
    
                    if !buys.is_empty(){
                        if let Err(e) = buy_channel.send(buys).await {
                            error!("Sniper sell Tx Broadcast error: {}", e);
                        }
                    }
                       
                
                    raydiumv4_update_task(
                        &account_map, 
                        latest_read.slot,
                        &rpc_client,
                        &mut sells, 
                        &snipes
                    ).await.unwrap();
            

                    if !sells.is_empty() {
                        if let Err(e) = sell_channel.send(sells).await {
                            error!("Sniper sell Tx Broadcast error: {}", e);
                        }
                    }
                     
                 
                } else {
                    let e = tx_logs.unwrap();
                    log::error!("Error BlockLogs Update worker: {:?}", e);
                }
                    
                
            }

         }            

    }
}




pub async fn pumpfun_update_task(
    account_map: &Arc<AccountMap>,
    slot: u64,
    logs: &Vec<String>,
    buys: &mut Vec<BuyInfo>,
    config: &Arc<SniperConfig>,
    snipes: &Arc<RwLock<Snipes>>,
) -> anyhow::Result<()>{


    
    let snipes_read = snipes.read().await;
    for log in logs.iter() {
        let log_decoded = bs58::decode(&log).into_vec().unwrap();

        match log_decoded.len() == TRADE_EVENT_SIZE {
            true => {
                let trade_event = TradeEvent::decode_trade_event(&log_decoded).unwrap();
                if let Some(pump_token) = snipes_read.pumpfun.get(&trade_event.mint) {
                        
                    let mut pump_lock = pump_token.write().await;
                    pump_lock.pool.virtual_sol_reserve = trade_event.virtual_sol_reserves;
                    pump_lock.pool.virtual_token_reserve = trade_event.virtual_token_reserves;

                    if let Some(account) = account_map.get(&pump_lock.mint, slot) {
                        if let Some(decoded_account) = decode_pumpfun_account(&account) {
                            match decoded_account {
                                crate::PumpfunAccount::BondingCurve(bonding_curve) => {
                                    pump_lock.pool.sol_reserve = bonding_curve.real_sol_reserves;
                                    pump_lock.pool.token_reserve = bonding_curve.real_token_reserves
                                },
                            }
                        }
                    }

                    if pump_lock.pool.get_bonding_curve_progress() >= 80 {
                        let buy_info = BuyInfo{
                            token: trade_event.mint,
                            buy_amount: config.buy_amount,
                            trade_type: TradeType::Pumpfun,
                        };

                        pump_lock.token_bought = pump_lock.pool.get_buy_price(config.buy_amount).expect("error pumpfun buy token out") as u64;
                        pump_lock.amount_in_sol = config.buy_amount;
                        buys.push(buy_info);
                    } 
                        

                }                                  

            },
            false => {}
        }

     }

     Ok(())
}


pub async fn raydiumv4_update_task(
    account_map: &Arc<AccountMap>,
    slot: u64,
    rpc_client: &Arc<RpcClient>,
    sells: &mut Vec<SellInfo>,
    snipes: &Arc<RwLock<Snipes>>,
) -> anyhow::Result<()> {

    let snipes_read = snipes.read().await;

    for (_token,  raydium_snipe) in &snipes_read.raydium {

        let mut raydium_token = raydium_snipe.write().await;
        let pool_account = rpc_client.get_account(&raydium_token.strategy.pool.pool_addr).await.expect("error pool account");


        if let Some(decoded_account) = decode_raydiumv4_account(&pool_account) {
            match decoded_account {
                RaydiumAmmV4Account::AmmInfo(pool_state) => {  
                                
                    let open_order_account = account_map.get(&pool_state.open_orders, slot).unwrap();
                    let market_account = account_map.get(&pool_state.market, slot).unwrap();

                    let (mut market_pubkeys, open_orders, event_queue_addr) = get_keys_for_market(
                        rpc_client.as_ref(),
                        &pool_state.market,
                        &pool_state.open_orders,
                        Some(&open_order_account),
                        Some(&market_account),
                    ).await.unwrap();

                    let event_queue_account = account_map.get(&market_pubkeys.event_q, slot).unwrap();

                    get_queue_data(rpc_client.as_ref(), 
                        &mut market_pubkeys, 
                        event_queue_addr, 
                        open_orders, 
                        &pool_state.open_orders,
                        Some(&event_queue_account),
                    ).await.unwrap();  
                        

                    let pc_data = account_map.get(&pool_state.pc_vault, slot).expect("error pd data");
                    let coin_data  = account_map.get(&pool_state.coin_vault, slot).expect("error coin data");
                    let pc_mint_amount = spl_token::state::Account::unpack(&pc_data.data).unwrap().amount;
                    let coin_mint_amount = spl_token::state::Account::unpack(&coin_data.data).unwrap().amount;

                    raydium_token.strategy.pool.update(pool_state, market_pubkeys);
                    raydium_token.strategy.pool.coin_mint_amount = coin_mint_amount;
                    raydium_token.strategy.pool.pc_mint_amount = pc_mint_amount;

                    // updating trade events
                    raydium_token.strategy.update_trade_events(PoolUpdate{timestamp: 0});


                    let actions = raydium_token.strategy.check_positions();

                    match actions {
                        crate::utils::PositionAction::EmergencyExit => {
                            let mut sol_out = raydium_token.strategy.pool.get_price(raydium_token.strategy.pool.is_pc).unwrap();
                                            
                            sol_out = sol_out / LAMPORTS_PER_SOL as f64;
                            log::info!("Emergency Exit: {} -> Token {:?}", raydium_token.mint, sol_out);
                    
                            let sell_info = SellInfo{                             
                                sell_amount: raydium_token.strategy.position.token_held as u64,
                                token: raydium_token.mint,
                                trade_type: TradeType::Raydium
                            };

                            sells.push(sell_info);  
                        } 
                        _=> {}
                    }   

                }
                _ => {},
            }

        }
    }    
    
    Ok(())
   
}