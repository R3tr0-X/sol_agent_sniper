use carbon_core::deserialize::ArrangeAccounts;
use solana_client::nonblocking::rpc_client::RpcClient;
use tokio::{sync::{RwLock, RwLockWriteGuard}, task::JoinHandle};
use std::sync::Arc;

use solana_sdk::program_pack::Pack;
use crate::utils::{
    AccountMap, LatestBlock, Broadcaster, BuyInfo,
    PumpFunLateSnipe, RaydiumNewToken, RaydiumV4Position, RaydiumV4PositionProtector, Snipes, TradeType

};
use arraydeque::ArrayDeque;
use raydium::{decode_raydiumv4_account, decode_raydiumv4_instruction, get_keys_for_market, get_queue_data, Initialize2, Initialize2InstructionAccounts, RaydiumAmmV4Account, RaydiumAmmV4Instruction, RaydiumV4Pool, SOLC_MINT};
use crate::pumpfun::{decode_pumpfun_instruction, PumpfunInstruction, LAMPORTS_PER_SOL, Create};
use solana_sdk::instruction::Instruction;

use super::SniperConfig;




pub async fn new_mints_worker(
    rpc_client: Arc<RpcClient>,
    config: Arc<SniperConfig>,
    snipes: Arc<RwLock<Snipes>>,
    instruction_channel: Broadcaster<Vec<Instruction>>,
    buy_info: Broadcaster<Vec<BuyInfo>>,   

) -> anyhow::Result<()>
{

    let mut instruction_rx = instruction_channel.subscribe().await;


    let mut raydium_handles: ArrayDeque<JoinHandle<anyhow::Result<()>>, 20, arraydeque::Saturating>  = ArrayDeque::new();

    loop {
        tokio::select! {
            msg = instruction_rx.recv() => {
                let instructions = msg;               

                
                match instructions {
                    Ok(instructions) => {

                        let mut buys = Vec::new();
                        let mut count = 0;
                        for instruction in instructions.into_iter() {
                            if let Some(raydium_ix) = decode_raydiumv4_instruction(&instruction) {
                                match raydium_ix.data {
                                    RaydiumAmmV4Instruction::Initialize2(_initialize2) => {
                                        log::info!("Initialize2");
                                        let accounts_meta = raydium_ix.accounts;
                                        let addrs = Initialize2::arrange_accounts(&accounts_meta).unwrap();

                                        let mut raydium_token = RaydiumNewToken::default();
                                        let is_pc;


                                        if &addrs.pc_mint == &SOLC_MINT {
                                            raydium_token.mint = addrs.coin_mint;

                                            raydium_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.coin_mint);
                                            raydium_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.pc_mint);
                                            is_pc = false;
                                        } else {
                                            raydium_token.mint = addrs.pc_mint;

                                            raydium_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.pc_mint);
                                            raydium_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.coin_mint);
                                            is_pc = true;
                                        }


                                        let buy_info = BuyInfo {
                                            buy_amount: config.buy_amount,
                                            trade_type: TradeType::Raydium,
                                            token: raydium_token.mint
                                        };

                                        log::info!("New Raydium Migration: {:?}", &raydium_token.mint);
                                        buys.push(buy_info);

                                        let _ = raydium_handles.push_back(
                                            tokio::spawn(handle_raydium(
                                                rpc_client.clone(), 
                                                snipes.clone(), 
                                                raydium_token, 
                                                addrs, 
                                                is_pc, 
                                                config.buy_amount
                                            ))
                                        );
                              
                                    },
                                    _=> {}
                                }


                            } 

                           if let Some(pumpfun_ix) = decode_pumpfun_instruction(&instruction)  {
                                match pumpfun_ix.data {
                                    PumpfunInstruction::Create(_create) => {
                                        log::info!("Pumpfun Create");
                                        let accounts_meta = pumpfun_ix.accounts;

                                        let mut snipe_write = snipes.write().await;

                                        let addrs = Create::arrange_accounts(&accounts_meta).unwrap();

                                        let mut pumpfun_token = PumpFunLateSnipe::default();
                                        pumpfun_token.mint = addrs.mint;
                                        pumpfun_token.bonding_curve = addrs.bonding_curve;
                                        pumpfun_token.associated_bonding_curve = addrs.associated_bonding_curve;


                                        log::info!("New Pumpfun Token: {:?}", &pumpfun_token.mint);                                        
                                        snipe_write.pumpfun.insert(pumpfun_token.mint, pumpfun_token.into());                                    

                                    },
                                    _=> { 
                                    }
                                }

                            }
                            
                          count += 1;
                        }

                        log::info!("Instruction Processed: {:?}", &count);

                        if !buys.is_empty(){
                            if let Err(e) = buy_info.send(buys).await {
                                log::error!("Error Buy Info Broacaster => Buy Worker: {:?}", e);
                            }

                        }                       

                    },
                    Err(e) => {
                        log::error!("Error Instruction Starvation New Mint Worker: {:?}", e);
                    },
                }

                if raydium_handles.len() >= 5 {
                    for _x in 0..raydium_handles.len() {
                        while let Some(handle) = raydium_handles.pop_front() {
                            let _ = handle.await;
                        }
                    }
                }

            }
        }
    }

    #[allow(unreachable_code)]
    Ok(())

}



pub async fn handle_raydium(
    rpc_client: Arc<RpcClient>,
    snipes: Arc<RwLock<Snipes>>,
    mut raydium_token: RaydiumNewToken,
    addrs: Initialize2InstructionAccounts,
    is_pc: bool,
    buy_amount: u64,

) -> anyhow::Result<()> {

    let pool_account = rpc_client.get_account(&addrs.amm).await.expect("error getting pool state");

    let mut snipe_write = snipes.write().await;

    if snipe_write.pumpfun.contains_key(&raydium_token.mint) {
        let pump_token = snipe_write.pumpfun.remove(&raydium_token.mint).unwrap();
        let pump_lock = pump_token.write().await;

        
        raydium_token.token_ata = pump_lock.token_ata;
            
        let mut pool = RaydiumV4Pool::default();   
        pool.pool_addr = addrs.amm;
        pool.is_pc = is_pc;   


        if let Some(decoded_account) = decode_raydiumv4_account(&pool_account) {
            match decoded_account {
                RaydiumAmmV4Account::AmmInfo(pool_state) => {
                    let open_order_account = rpc_client.get_account(&pool_state.open_orders).await.expect("error geting open order state");
                    let market_account = rpc_client.get_account(&pool_state.market).await.expect("eror getting market state");

                    let (mut market_pubkeys, open_orders, event_queue_addr) = get_keys_for_market(
                        rpc_client.as_ref(),
                        &pool_state.market,
                        &pool_state.open_orders,
                        Some(&open_order_account),
                        Some(&market_account)
                    ).await.unwrap();

                    let event_queue_account = rpc_client.get_account(&market_pubkeys.event_q).await.expect("error geting queue states");

                    get_queue_data(
                        rpc_client.as_ref(), 
                        &mut market_pubkeys, 
                        event_queue_addr, 
                        open_orders, 
                        &pool_state.open_orders,
                        Some(&event_queue_account)
                    ).await.unwrap();  


                    let pc_data = rpc_client.get_account(&pool_state.pc_vault).await?;
                    let coin_data  = rpc_client.get_account(&pool_state.coin_vault).await?;
                    pool.pc_mint_amount = spl_token::state::Account::unpack(&pc_data.data)?.amount;
                    pool.coin_mint_amount = spl_token::state::Account::unpack(&coin_data.data)?.amount;
                    


                    pool.update(pool_state, market_pubkeys);

                    let token_out = pool.swap(buy_amount, pool.is_pc).unwrap();
                    let entry_price = pool.get_price(pool.is_pc).unwrap();

                    let mut position = RaydiumV4Position::default();
                    position.size =   buy_amount as f64 / LAMPORTS_PER_SOL as f64;
                    position.token_held = token_out as f64;
                    position.entry_price = entry_price as f64;


                   let strategy = RaydiumV4PositionProtector::new(
                        pool, 
                        position, 
                        0.4, 
                        0.3, 
                        0.1
                    );

                    raydium_token.strategy = strategy;

                    log::info!("New Raydium Migration: {:?}", &raydium_token.mint);
                    snipe_write.raydium.insert(raydium_token.mint, raydium_token.into());
                    drop(snipe_write);
                   
                }
                _=> {}
            }
        }         

    } else {
        
        let mut pool = RaydiumV4Pool::default();
        pool.pool_addr = addrs.amm;
        pool.is_pc = is_pc;

        if let Some(decoded_account) = decode_raydiumv4_account(&pool_account) {
            match decoded_account {
                RaydiumAmmV4Account::AmmInfo(pool_state) => {
                    let open_order_account = rpc_client.get_account(&pool_state.open_orders).await.expect("error geting open order state");
                    let market_account = rpc_client.get_account(&pool_state.market).await.expect("eror getting market state");

                    let (mut market_pubkeys, open_orders, event_queue_addr) = get_keys_for_market(
                        rpc_client.as_ref(),
                        &pool_state.market,
                        &pool_state.open_orders,
                        Some(&open_order_account),
                        Some(&market_account)
                    ).await.unwrap();

                    let event_queue_account = rpc_client.get_account(&market_pubkeys.event_q).await.expect("error geting queue states");

                    get_queue_data(
                        rpc_client.as_ref(), 
                        &mut market_pubkeys, 
                        event_queue_addr, 
                        open_orders, 
                        &pool_state.open_orders,
                        Some(&event_queue_account)
                    ).await.unwrap();  


                    let pc_data = rpc_client.get_account(&pool_state.pc_vault).await?;
                    let coin_data  = rpc_client.get_account(&pool_state.coin_vault).await?;
                    pool.pc_mint_amount = spl_token::state::Account::unpack(&pc_data.data)?.amount;
                    pool.coin_mint_amount = spl_token::state::Account::unpack(&coin_data.data)?.amount;


                    pool.update(pool_state, market_pubkeys);

                    let token_out = pool.swap(buy_amount, pool.is_pc).unwrap();
                    let entry_price = pool.get_price(pool.is_pc).unwrap();                                                        

                    let mut position = RaydiumV4Position::default();
                    position.size =   buy_amount as f64 / LAMPORTS_PER_SOL as f64;
                    position.token_held = token_out as f64;
                    position.entry_price = entry_price as f64;


                   let strategy = RaydiumV4PositionProtector::new(
                        pool, 
                        position, 
                        0.4, 
                        0.3, 
                        0.1
                    );

                    raydium_token.strategy = strategy;


                    snipe_write.raydium.insert(raydium_token.mint, raydium_token.into());
                    drop(snipe_write);

                   
                }
                _=> {}
            }
        }

    }

    Ok(())
}