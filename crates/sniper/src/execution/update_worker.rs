use anyhow::Ok;
use carbon_core::deserialize::ArrangeAccounts;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::program_pack::Pack;
use tokio::sync::{broadcast::error::RecvError, RwLock};
use log::error;
use std::sync::Arc;
use raydium::{decode_raydiumv4_account, RaydiumAmmV4Account, get_keys_for_market, get_queue_data};
use crate::launch_lab::initialize::Initialize;
use crate::pumpfun::{PumpfunInstruction, LAMPORTS_PER_SOL, decode_pumpfun_instruction};
use crate::pumpfun_swap::{PumpSwapInstruction, decode_pumpswap_instruction};
use crate::launch_lab::{RaydiumLaunchpadInstruction, decode_launchlab_instructions};
use crate::utils::{
    get_current_time, AccountMap, BlockTxLogs, Broadcaster, LatestBlock, LaunchLabTradeEvent, PoolUpdate, PositionAction, PumpfunTradeEvent, PumpswapTradeEvent, SellInfo, Snipes, TradeType
};



#[allow(unused_assignments)]
pub async fn update_worker(
    rpc_client: Arc<RpcClient>,
    snipes: Arc<RwLock<Snipes>>,
    latest_block: Arc<RwLock<LatestBlock>>,
    account_map: Arc<AccountMap>,
    tx_log_channel: Broadcaster<BlockTxLogs>,
    sell_channel: Broadcaster<Vec<SellInfo>>,
) -> anyhow::Result<()> {
    

    let mut tx_log_rx = tx_log_channel.subscribe().await;
   
    loop { 
        tokio::select! {
            msg = tx_log_rx.recv() => {                
                let tx_logs: anyhow::Result<BlockTxLogs, RecvError> = msg;     

                let latest_read = latest_block.read().await; 
                let mut sells = Vec::new();

                if tx_logs.is_ok() {
                    let txn_logs = tx_logs.unwrap();
                    let ixes = txn_logs.txns;
                     
                    for ix in ixes {
                       if let Some(pumpfun_ix) = decode_pumpfun_instruction(&ix) {
                            pumpfun_update_task(
                                pumpfun_ix.data,
                                &mut sells,                        
                                &snipes,
                            ).await.unwrap();                              
                    
                       }
                       if let Some(pumpswap_ix) = decode_pumpswap_instruction(&ix) {
                            pumpswap_update_task(
                                pumpswap_ix.data, 
                                &mut sells, 
                                &snipes
                            ).await.unwrap()
                       }
                       if let Some(launchlab_ix) = decode_launchlab_instructions(&ix) {
                            launchlab_update_task(
                                launchlab_ix.data, 
                                &mut sells, 
                                &snipes,
                                launchlab_ix.accounts
                            ).await.unwrap()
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
    ix: PumpfunInstruction,
    sells: &mut Vec<SellInfo>,
    snipes: &Arc<RwLock<Snipes>>,
) -> anyhow::Result<()>{

    
    let snipes_read = snipes.read().await;

    match ix {
        PumpfunInstruction::TradeEvent(trade_event) => {
            if let Some(pump_token) = snipes_read.pumpfun.get(&trade_event.mint) {
            
                let mint = trade_event.mint;
                let mut pump_lock = pump_token.write().await;
    
                let trade_event = PumpfunTradeEvent {
                    timestamp: trade_event.timestamp as u128,
                    virtual_sol_reserve: trade_event.virtual_sol_reserves,
                    virtual_token_reserve: trade_event.virtual_token_reserves,
                    real_sol_reserve: trade_event.real_sol_reserves,
                    real_token_reserve: trade_event.real_token_reserves,
                };

                pump_lock.strategy.update_trade_events(trade_event);

                match pump_lock.strategy.check_positions(){
                    PositionAction::ReducePosition(sell_amount) => {
                        let sell_info = SellInfo {
                            token: mint,
                            sell_amount,
                            trade_type: TradeType::Pumpfun,
                        };

                       sells.push(sell_info);

                     },
                    PositionAction::EmergencyExit => {
                        let sell_info = SellInfo {
                            token: mint,
                            sell_amount: pump_lock.strategy.position.token_held as u64,
                            trade_type: TradeType::Pumpfun,
                        };

                       sells.push(sell_info);

                    },
                    _=> {}
                }             

            }
        },
        _=> {}
    }

    Ok(())
}


pub async fn pumpswap_update_task(
    ix: PumpSwapInstruction,
    sells: &mut Vec<SellInfo>,
    snipes: &Arc<RwLock<Snipes>>,
) -> anyhow::Result<()>{

    
    let snipes_read = snipes.read().await;

    match ix {
        PumpSwapInstruction::BuyEvent(buy_event) => {
            if let Some(mint) = snipes_read.pumpswap_mint_token.get(&buy_event.pool) { 
                if let Some(pump_swap_token) = snipes_read.pumpswap.get(mint) { 
                    let mut pump_lock = pump_swap_token.write().await;

                    let pump_swap_event = PumpswapTradeEvent {
                        timestamp: buy_event.timestamp as u128,
                        base_reserve: buy_event.pool_base_token_reserves,
                        quote_reserves: buy_event.pool_quote_token_reserves,
                    };

                    pump_lock.strategy.update_trade_events(pump_swap_event);

                    match pump_lock.strategy.check_positions() {
                        PositionAction::ReducePosition(sell_amount) => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                         },
                        PositionAction::EmergencyExit => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount: pump_lock.strategy.position.token_held as u64,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                        },
                        _=> {}
                    }             
    



                }
            }
        },
        PumpSwapInstruction::DepositEvent(deposit_event) => {
            if let Some(mint) = snipes_read.pumpswap_mint_token.get(&deposit_event.pool) { 
                if let Some(pump_swap_token) = snipes_read.pumpswap.get(mint) { 
                    let mut pump_lock = pump_swap_token.write().await;

                    let pump_swap_event = PumpswapTradeEvent {
                        timestamp: deposit_event.timestamp as u128,
                        base_reserve: deposit_event.pool_base_token_reserves,
                        quote_reserves: deposit_event.pool_quote_token_reserves,
                    };

                    pump_lock.strategy.update_trade_events(pump_swap_event);

                    match pump_lock.strategy.check_positions() {
                        PositionAction::ReducePosition(sell_amount) => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                         },
                        PositionAction::EmergencyExit => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount: pump_lock.strategy.position.token_held as u64,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                        },
                        _=> {}
                    }          
    
                }
            }
        },
        PumpSwapInstruction::SellEvent(sell_event) => {
            if let Some(mint) = snipes_read.pumpswap_mint_token.get(&sell_event.pool) { 
                if let Some(pump_swap_token) = snipes_read.pumpswap.get(mint) { 
                    let mut pump_lock = pump_swap_token.write().await;

                    let pump_swap_event = PumpswapTradeEvent {
                        timestamp: sell_event.timestamp as u128,
                        base_reserve: sell_event.pool_base_token_reserves,
                        quote_reserves: sell_event.pool_quote_token_reserves,
                    };

                    pump_lock.strategy.update_trade_events(pump_swap_event);

                    match pump_lock.strategy.check_positions() {
                        PositionAction::ReducePosition(sell_amount) => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                         },
                        PositionAction::EmergencyExit => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount: pump_lock.strategy.position.token_held as u64,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                        },
                        _=> {}
                    }             
    



                }
            }
        },
        PumpSwapInstruction::WithdrawEvent(withdraw_event) => {
            if let Some(mint) = snipes_read.pumpswap_mint_token.get(&withdraw_event.pool) { 
                if let Some(pump_swap_token) = snipes_read.pumpswap.get(mint) { 
                    let mut pump_lock = pump_swap_token.write().await;

                    let pump_swap_event = PumpswapTradeEvent {
                        timestamp: withdraw_event.timestamp as u128,
                        base_reserve: withdraw_event.pool_base_token_reserves,
                        quote_reserves: withdraw_event.pool_quote_token_reserves,
                    };

                    pump_lock.strategy.update_trade_events(pump_swap_event);

                    match pump_lock.strategy.check_positions() {
                        PositionAction::ReducePosition(sell_amount) => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                         },
                        PositionAction::EmergencyExit => {
                            let sell_info = SellInfo {
                                token: *mint,
                                sell_amount: pump_lock.strategy.position.token_held as u64,
                                trade_type: TradeType::PumpSwap,
                            };
    
                           sells.push(sell_info);
    
                        },
                        _=> {}
                    }           
                }
            }
        },
        _=> {}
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


pub async fn launchlab_update_task(
    ix: RaydiumLaunchpadInstruction,
    sells: &mut Vec<SellInfo>,
    snipes: &Arc<RwLock<Snipes>>,
    accounts_meta: Vec<AccountMeta>,
) -> anyhow::Result<()>{

    
    let snipes_read = snipes.read().await;

    match ix {
        RaydiumLaunchpadInstruction::TradeEvent(trade_event) => {
            if let Some(&mint) = snipes_read.launchlab_mint_pool.get(&trade_event.pool_state) {
                 if let Some(launchlab_token) = snipes_read.launchlab.get(&mint) {
                    let mint = mint;
                    let mut launchlab_lock = launchlab_token.write().await;
    
                    let trade_event = LaunchLabTradeEvent {
                        timestamp: get_current_time(),
                        virtual_base: trade_event.virtual_base,
                        virtual_quote: trade_event.virtual_quote,
                        real_base: trade_event.real_base_after, 
                        real_quote: trade_event.real_quote_after
                    };

                    launchlab_lock.strategy.update_trade_events(trade_event);

                    match launchlab_lock.strategy.check_positions(){
                        PositionAction::ReducePosition(sell_amount) => {
                            let sell_info = SellInfo {
                                token: mint,
                                sell_amount,
                                trade_type: TradeType::LaunchLab,
                            };

                        sells.push(sell_info);

                        },
                        PositionAction::EmergencyExit => {
                            let sell_info = SellInfo {
                                token: mint,
                                sell_amount: launchlab_lock.strategy.position.token_held as u64,
                                trade_type: TradeType::LaunchLab,
                            };

                        sells.push(sell_info);

                        },
                        _=> {}
                    }          

                 }                   

            }
        },
        RaydiumLaunchpadInstruction::MigrateToAmm(migrate_to_amm) => {
            let addrs = Initialize::arrange_accounts(&accounts_meta).unwrap();
        }
        _=> {}
    }

    Ok(())
}
