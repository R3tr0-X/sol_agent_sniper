use anyhow::Ok;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::program_pack::Pack;
use solana_sdk::{account::Account, pubkey::Pubkey};
use tokio::sync::{broadcast::error::RecvError, RwLock};
use log::error;
use std::{collections::BTreeMap, sync::Arc};
use raydium::{decode_raydiumv4_account, RaydiumAmmV4Account, get_keys_for_market, get_queue_data, SOLC_MINT};
use crate::pumpfun::{TRADE_EVENT_SIZE, TradeEvent, LAMPORTS_PER_SOL, decode_pumpfun_account};
use crate::utils::{
    BlockAccountUpdate, BlockLogs, Broadcaster, BuyInfo, EventStackFrame, PoolUpdate, SellInfo, Snipes, TradeType
};

use super::SniperConfig;


#[allow(unused_assignments)]
pub async fn update_worker(
    rpc_client: Arc<RpcClient>,
    config: Arc<SniperConfig>,
    snipes: Arc<RwLock<Snipes>>,
    account_channel: Broadcaster<BlockAccountUpdate>,
    log_channel: Broadcaster<BlockLogs>,
    sell_channel: Broadcaster<Vec<SellInfo>>,
    buy_channel: Broadcaster<Vec<BuyInfo>>
) -> anyhow::Result<()> {
    


    let mut log_rx = log_channel.subscribe().await;
    let mut account_rx = account_channel.subscribe().await;

   
    loop { 

        let mut buys = Vec::new();
        let mut sells = Vec::new();
    
        tokio::select! {
            msg = log_rx.recv() => {                
                let logs: anyhow::Result<BlockLogs, RecvError> = msg;                

                // Update Pumpfun Through Logs            
                if logs.is_ok() {
                    let logs = logs.unwrap().logs;
                    let mut stack_frame = EventStackFrame::new();

                    for log in logs.into_iter() {
                        stack_frame.in_frame(log);
                    }


                    let accounts_msg: Result<BlockAccountUpdate, RecvError> = account_rx.recv().await;

                    if accounts_msg.is_ok() {
                        let accounts = accounts_msg.unwrap().accounts_update;


                        pumpfun_update_task(
                            accounts.clone(),
                            &stack_frame.return_data, 
                            &mut buys,
                            &config,                            
                            &snipes
                        ).await.unwrap();

                        stack_frame.clear();
    
                        if let Err(e) = buy_channel.send(buys).await {
                            error!("Sniper sell Tx Broadcast error: {}", e);
                        }
                
                        raydiumv4_update_task(
                            &rpc_client,
                            accounts, 
                            &mut sells, 
                            &snipes
                        ).await.unwrap();
            
                        if let Err(e) = sell_channel.send(sells).await {
                            error!("Sniper sell Tx Broadcast error: {}", e);
                        }



                    } else {
                        let e = accounts_msg.unwrap();
                        log::error!("Account Broadcast Error: {:?}", e);
                    } 
                 
                } else {
                    let e = logs.unwrap();
                    log::error!("Error BlockLogs Update worker: {:?}", e);
                }
                    
                
            }

         }            

    }
}




pub async fn pumpfun_update_task(
    mut accounts: BTreeMap<Pubkey, Account>,
    logs: &Vec<String>,
    buys: &mut Vec<BuyInfo>,
    config: &Arc<SniperConfig>,
    snipes: &Arc<RwLock<Snipes>>,
) -> anyhow::Result<()>{


    
    let snipes_read = snipes.read().await;
    logs.iter()
     .for_each(|log| {
        let log_decoded = bs58::decode(&log).into_vec().unwrap();

        match log_decoded.len() == TRADE_EVENT_SIZE {
            true => {
                let trade_event = TradeEvent::decode_trade_event(&log_decoded).unwrap();
                if let Some(pump_token) = snipes_read.pumpfun.get(&trade_event.mint) {
                        
                    let mut pump_lock = pump_token.write().unwrap();
                    pump_lock.pool.virtual_sol_reserve = trade_event.virtual_sol_reserves;
                    pump_lock.pool.virtual_token_reserve = trade_event.virtual_token_reserves;

                    if let Some(account) = accounts.remove(&pump_lock.mint) {
                        if let Some(decoded_account) = decode_pumpfun_account(&account) {
                            match decoded_account {
                                crate::PumpfunAccount::BondingCurve(bonding_curve) => {
                                    pump_lock.pool.sol_reserve = bonding_curve.real_sol_reserves;
                                    pump_lock.pool.token_reserve = bonding_curve.real_token_reserves
                                },
                            }
                        }
                    }

                    if pump_lock.pool.get_bonding_curve_progress() >= 90 {

                        let buy_info = BuyInfo{
                            token: trade_event.mint,
                            buy_amount: config.buy_amount,
                            trade_type: TradeType::Pumpfun,
                        };

                        buys.push(buy_info);
                    } 
                        

                }                                  

            },
            false => {}
        }

     });

     Ok(())
}


pub async fn raydiumv4_update_task(
    rpc_client: &Arc<RpcClient>,
    accounts: BTreeMap<Pubkey, Account>,
    sells: &mut Vec<SellInfo>,
    snipes: &Arc<RwLock<Snipes>>,
) -> anyhow::Result<()> {

    let snipes_read = snipes.read().await;
    for(_addr, account) in accounts.iter(){ 
        if let Some(decoded_account) = decode_raydiumv4_account(&account) {
            match decoded_account {
                RaydiumAmmV4Account::AmmInfo(pool_state) => {
                    let open_order_account = accounts.get(&pool_state.open_orders);
                    let market_account = accounts.get(&pool_state.market);
                    let token_1 = &pool_state.pc_vault_mint;
                    let token_2 = &pool_state.coin_vault_mint;

                    let (mut market_pubkeys, open_orders, event_queue_addr) = get_keys_for_market(
                        rpc_client.as_ref(),
                        &pool_state.market,
                        &pool_state.open_orders,
                        open_order_account,
                        market_account
                    ).await.unwrap();

                    let event_queue_account = accounts.get(&market_pubkeys.event_q);

                    get_queue_data(rpc_client.as_ref(), 
                        &mut market_pubkeys, 
                        event_queue_addr, 
                        open_orders, 
                        &pool_state.open_orders,
                        event_queue_account
                    ).await.unwrap();  


                   
                    let mut is_pc = false;

                    let pc_data = rpc_client.get_account(&pool_state.pc_vault).await?;
                    let coin_data  = rpc_client.get_account(&pool_state.coin_vault).await?;
                    let pc_mint_amount = spl_token::state::Account::unpack(&pc_data.data)?.amount;
                    let coin_mint_amount = spl_token::state::Account::unpack(&coin_data.data)?.amount;

                    let mint = if token_1 == &SOLC_MINT  {
                        *token_2
                    } else {
                        is_pc = true;
                        *token_1
                    };


                    if let Some(snipe) = snipes_read.raydium.get(&mint) {
                        let mut snipe_lock = snipe.write().unwrap();
                        snipe_lock.strategy.pool.update(pool_state, market_pubkeys);
                        snipe_lock.strategy.pool.coin_mint_amount = coin_mint_amount;
                        snipe_lock.strategy.pool.pc_mint_amount = pc_mint_amount;

                        // updating trade events
                        snipe_lock.strategy.update_trade_events(PoolUpdate{timestamp: 0});


                        let actions = snipe_lock.strategy.check_positions();

                        match actions {
                            crate::utils::PositionAction::ReducePosition(_) => {},
                            crate::utils::PositionAction::EmergencyExit => {
                                let mut sol_out = snipe_lock.strategy.pool.get_price(is_pc).unwrap();
                                
                                sol_out = sol_out / LAMPORTS_PER_SOL as f64;
                                log::info!("Token {:?} Emergency Exit: {}", snipe_lock.mint, sol_out);
        
                                let sell_info = SellInfo{                             
                                    sell_amount: snipe_lock.strategy.position.token_held as u64,
                                    token: snipe_lock.mint,
                                    trade_type: TradeType::Raydium
                                };

                                sells.push(sell_info);
        
                            },
                            _=> {}
                        }

                    }

                },
                RaydiumAmmV4Account::Fees(_) => {}
            }
        }
    }

    Ok(())
   
}