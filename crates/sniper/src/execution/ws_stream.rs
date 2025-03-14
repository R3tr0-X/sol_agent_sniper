use futures::stream::StreamExt;
use solana_pubsub_client::nonblocking::pubsub_client::PubsubClient;
use solana_client::rpc_config::RpcBlockSubscribeFilter;
use solana_sdk::{account::Account, hash::Hash, instruction::Instruction, pubkey::Pubkey};
use crate::utils::{BlockAccountUpdate, BlockLogs, Broadcaster, LatestBlock};
use carbon_core::transformers::extract_instructions_with_ui_metadata;
use tokio::sync::{RwLock, Mutex};
use std::{collections::BTreeMap, str::FromStr, sync::Arc};
use raydium::{AMM_PROGRAM, MARKET_PROGRAM};
use crate::pumpfun::PUMPFUN_PROGRAM;
use spl_token;

pub async fn ws_block_stream(
    sub_client: Arc<PubsubClient>,
    latest_block: Arc<RwLock<LatestBlock>>,
    log_broadcaster: Broadcaster<BlockLogs>,
    instruction_broadcaster: Broadcaster<Vec<Instruction>>,
)-> anyhow::Result<()> {

    log::info!("Starting Websocket Block Stream");   
  
    let (mut block_stream, _) = sub_client.block_subscribe(RpcBlockSubscribeFilter::All, None).await?;


        loop {
            tokio::select! {
                block_res = block_stream.next() => {
                    match block_res {
                        Some(block_res) => {
                            let block_value = block_res.value;

                            if let Some(ui_block) = block_value.block {
                                let txs_meta = ui_block.transactions.unwrap();

                                let mut latest_lock = latest_block.write().await;
    
                                latest_lock.block_hash = Hash::from_str(ui_block.blockhash.as_str()).unwrap();
                                latest_lock.block_number = ui_block.block_height.unwrap();
                                latest_lock.blocktime = ui_block.block_time.unwrap();
                                latest_lock.slot = ui_block.parent_slot as i64;

                                let block_hash = latest_lock.block_hash;
                                drop(latest_lock);
                                

                                let mut ixes = Vec::new();
                                let mut logs = Vec::new();
                                for tx_meta in txs_meta {
                                   let tx = tx_meta.transaction;
                                   let meta = tx_meta.meta.unwrap();

                                   logs.extend(meta.log_messages.clone().unwrap());
                                   
                                   
                                   if let Some(tx) = tx.decode() {
                                      if let Ok(tx_ixes) = extract_instructions_with_ui_metadata(meta, &tx.message) {
                                            ixes.extend(tx_ixes);
                                      } 

                                   }
                                }

                                if let Err(e) = instruction_broadcaster.send(ixes).await {
                                    log::error!("Error Instruction Channel || Ws Block Stream: {:?}", e);
                                }

                                if let Err(e) = log_broadcaster.send(BlockLogs{block_hash, logs}).await {
                                    log::error!("Error Instruction Channel || Ws Block Stream: {:?}", e);
                                }

                            }
                        },
                        None => {
                            log::error!("Error Getting Block WebSocket Stream");
                        },
                    }

                }

            }
        }

    #[allow(unreachable_code)]
    Ok(())
}




pub async fn raydium_account_worker(
    latest_block: Arc<RwLock<LatestBlock>>,
    sub_client: Arc<PubsubClient>,
    accounts_set: Arc<Mutex<BTreeMap<Pubkey, Account>>>
) -> anyhow::Result<()> {
    let (mut raydium_stream, _) = sub_client.program_subscribe(&AMM_PROGRAM, None).await?;


    loop {
        tokio::select! { 
            raydium_res = raydium_stream.next() => {
                match raydium_res {
                    Some(raydium_res) => {
                        let block_read = latest_block.read().await;
                        let slot = raydium_res.context.slot;
                        if slot == block_read.slot as u64 {
                            let raydium_account = raydium_res.value;

                            let account = raydium_account.account;
                            let account = Account { 
                                lamports: account.lamports, 
                                data: account.data.decode().unwrap(), 
                                owner: Pubkey::from_str(&account.owner).unwrap(), 
                                executable: account.executable, 
                                rent_epoch: account.rent_epoch 
                            };

                            let addr: Pubkey = Pubkey::from_str(&raydium_account.pubkey).unwrap();

                            let mut account_lock = accounts_set.lock().await;
                            account_lock.insert(addr, account);
                            drop(account_lock);                       

                        }

                    },
                    None => {
                        log::error!("Error Getting Raydium Account Stream");
                    },
                }
            }
        }
    }

    #[allow(unreachable_code)]
    Ok(())
}


pub async fn pumpfun_account_worker(
    latest_block: Arc<RwLock<LatestBlock>>,
    sub_client: Arc<PubsubClient>,
    accounts_set: Arc<Mutex<BTreeMap<Pubkey, Account>>>
) -> anyhow::Result<()> {
    
    let (mut pumpfun_stream, _) = sub_client.program_subscribe(&PUMPFUN_PROGRAM, None).await?;


    loop {
        tokio::select! { 
            pumpfun_res = pumpfun_stream.next() => {
                match pumpfun_res {
                    Some(pumpfun_res) => {
                        let block_read = latest_block.read().await;
                        let pumpfun_account = pumpfun_res.value;
                        let slot = pumpfun_res.context.slot;
                        if slot == block_read.slot as u64  {
                            let account = pumpfun_account.account;
                            let account = Account { 
                                lamports: account.lamports, 
                                data: account.data.decode().unwrap(), 
                                owner: Pubkey::from_str(&account.owner).unwrap(), 
                                executable: account.executable, 
                                rent_epoch: account.rent_epoch 
                            };

                            let addr: Pubkey = Pubkey::from_str(&pumpfun_account.pubkey).unwrap();

                            let mut account_lock = accounts_set.lock().await;
                            account_lock.insert(addr, account);
                            drop(account_lock);
                        }
                        
                    },
                    None => {
                        log::error!("Error Getting Raydium Account Stream");
                    },
                }
            }
        }
    }

    #[allow(unreachable_code)]
    Ok(())
}



pub async fn openbook_account_worker(
    latest_block: Arc<RwLock<LatestBlock>>,
    sub_client: Arc<PubsubClient>,
    accounts_set: Arc<Mutex<BTreeMap<Pubkey, Account>>>
) -> anyhow::Result<()> {
    
    let (mut openbook_stream, _) = sub_client.program_subscribe(&MARKET_PROGRAM, None).await?;


    loop {
        tokio::select! { 
            open_res = openbook_stream.next() => {
                match open_res {
                    Some(open_res) => {
                        let block_read = latest_block.read().await;
                        let open_account = open_res.value;
                        let slot = open_res.context.slot;
                        if slot == block_read.slot as u64  {
                            let account = open_account.account;
                            let account = Account { 
                                lamports: account.lamports, 
                                data: account.data.decode().unwrap(), 
                                owner: Pubkey::from_str(&account.owner).unwrap(), 
                                executable: account.executable, 
                                rent_epoch: account.rent_epoch 
                            };

                            let addr: Pubkey = Pubkey::from_str(&open_account.pubkey).unwrap();

                            let mut account_lock = accounts_set.lock().await;
                            account_lock.insert(addr, account);
                            drop(account_lock);
                        }
                        
                    },
                    None => {
                        log::error!("Error Getting Raydium Account Stream");
                    },
                }
            }
        }
    }
 
    #[allow(unreachable_code)]
    Ok(())
}


pub async fn token_account_worker(
    latest_block: Arc<RwLock<LatestBlock>>,
    sub_client: Arc<PubsubClient>,
    accounts_set: Arc<Mutex<BTreeMap<Pubkey, Account>>>,
    account_broadcaster: Broadcaster<BlockAccountUpdate>,
) -> anyhow::Result<()> {
    
    let (mut token_stream, _) = sub_client.program_subscribe(&spl_token::id(), None).await?;


    loop {
        tokio::select! { 
            token_res = token_stream.next() => {
                match token_res {
                    Some(token_res) => {
                        let block_read = latest_block.read().await;
                        let token_account = token_res.value;
                        let slot = token_res.context.slot;
                        if slot == block_read.slot as u64 {
                            let account = token_account.account;
                            let account = Account { 
                                lamports: account.lamports, 
                                data: account.data.decode().unwrap(), 
                                owner: Pubkey::from_str(&account.owner).unwrap(), 
                                executable: account.executable, 
                                rent_epoch: account.rent_epoch 
                            };

                            let addr: Pubkey = Pubkey::from_str(&token_account.pubkey).unwrap();

                            let mut account_lock = accounts_set.lock().await;
                            account_lock.insert(addr, account);
                            drop(account_lock);
                        } else {
                            let mut account_lock = accounts_set.lock().await;
                            if let Err(e) = account_broadcaster.send(BlockAccountUpdate{ block_header: block_read.block_hash, accounts_update: account_lock.clone() }).await {
                                log::error!("Error Account Channel || Ws Block Stream: {:}", e);
                            }
                            account_lock.clear();
                        }
                        
                    },
                    None => {
                        log::error!("Error Getting Raydium Account Stream");
                    },
                }
            }
        }
    }

    #[allow(unreachable_code)]
    Ok(())
}