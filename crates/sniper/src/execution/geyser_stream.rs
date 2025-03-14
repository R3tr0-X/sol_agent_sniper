use geyser_client::GeyserGrpcClient;
use geyser_protos::{
    geyser::{SubscribeRequest, SubscribeRequestPing}, 
    prelude::{subscribe_update::UpdateOneof, SubscribeUpdateAccountInfo}, tonic
};
use geyser_protos::convert_from::create_tx_with_meta;
use futures::{stream::StreamExt, SinkExt};
use tonic::transport::channel::ClientTlsConfig;
use log::{error, warn};
use solana_sdk::{account::Account, hash::Hash, instruction::Instruction, pubkey::Pubkey};
use crate::utils::{BlockAccountUpdate, BlockLogs, Broadcaster, LatestBlock};
use carbon_core::transformers::extract_instructions_with_metadata;
use tokio::sync::RwLock;
use std::{collections::BTreeMap, str::FromStr, sync::Arc, time::{Duration, Instant}};


pub async fn block_stream(
    geyser_endpoint: String,
    x_token: Option<String>,
    latest_block: Arc<RwLock<LatestBlock>>,
    log_broadcaster: Broadcaster<BlockLogs>,
    instruction_broadcaster: Broadcaster<Vec<Instruction>>,
    account_broadcaster: Broadcaster<BlockAccountUpdate>,
    request: Option<SubscribeRequest>
)-> anyhow::Result<()> {

    log::info!("Starting Block Stream");
    let mut geyser_client = GeyserGrpcClient::build_from_shared(geyser_endpoint)?
        .x_token(x_token)?
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(15))
        .tls_config(ClientTlsConfig::new().with_native_roots().with_enabled_roots())?
        .max_decoding_message_size(1024 * 1024 * 1024)
        .connect().await
        .expect("geyser client error");

    let block = geyser_client.get_latest_blockhash(None).await?;
    log::info!("[ Start Block Number: {} || Start Block Hash: {:?} ]", &block.last_valid_block_height, &block.blockhash);

    let mut now = Instant::now();
    let mut slot = 0;
    let mut accounts_update = BTreeMap::new();

        loop {
            tokio::select! {
                result = geyser_client.subscribe_with_request(request.clone()) => {
                    if let  Ok((mut subscribe_tx, mut stream)) = result {
                        while let Some(message) = stream.next().await {
                            match message {
                                Ok(msg) => {
                                    match msg.update_oneof{
                                        Some(UpdateOneof::BlockMeta(msg)) => {

                                            let blockhash = Hash::from_str(msg.blockhash.as_str()).unwrap();
                                            let blocktime = msg.block_time.unwrap().timestamp as u64;
    
                                            let mut latest_lock = latest_block.write().await;
    
                                            latest_lock.block_hash = blockhash;
                                            latest_lock.block_number = msg.block_height.unwrap().block_height;
                                            latest_lock.block_number = blocktime;
                                            latest_lock.slot = msg.slot as i64;

                                            log::info!("[ Block Number: {} || Block Hash: {:?} ]", &latest_lock.block_number, &latest_lock.block_hash);
                                            drop(latest_lock);                                       


                                        }
                                        Some(UpdateOneof::Transaction(msg)) => {
                                            let msg_txn_meta = msg.transaction.unwrap();
                                            let latest_read = latest_block.read().await;
                    
                                            let mut instructions = Vec::new();
                                            let mut logs = Vec::new();
                                           
                                           
                                            match create_tx_with_meta(msg_txn_meta).unwrap() {
                                                solana_transaction_status::TransactionWithStatusMeta::Complete(versioned_transaction_with_status_meta) => {
                                                    let tx_instructions = extract_instructions_with_metadata(
                                                        &versioned_transaction_with_status_meta.meta,
                                                        &versioned_transaction_with_status_meta.transaction.message
                                                    ).unwrap();   

                                                    logs.extend(versioned_transaction_with_status_meta.meta.log_messages.unwrap());
                                                    instructions.extend(tx_instructions);
                                                },
                                                _=> {}
                                            }             


                                            log::info!("[ Instructions Num {} || Logs Num {} ]", &instructions.len(), &logs.len());                                               

                                            if let Err(e) = instruction_broadcaster.send(instructions).await {
                                                log::error!("Insruction BroadCaster Error | Geyser Stream: {:?}", e);
                                            } else {
                                                log::info!("Ix Broadcast");
                                            }
                        

                                            if let Err(e) = log_broadcaster.send(BlockLogs{block_hash: latest_read.block_hash, logs }).await {
                                                log::error!("Log BroadCaster Error | Geyser Stream: {:?}", e);
                                            } else {
                                                log::info!("Log Broadcast");
                                            }                                         

                                        }
                                        Some(UpdateOneof::Account(msg))=> {                                           
                                            let msg_account = msg.account.unwrap();
                                            let latest_read = latest_block.read().await;

                                            
                                            let arr: [u8; 32] = msg_account.pubkey.clone().try_into().expect("Vec needs to be of length 32");
                                            let addr = Pubkey::new_from_array(arr);
                                            let account = convert_account_update(msg_account).unwrap();

                                            if slot < msg.slot {
                                                accounts_update.insert(addr, account);
                                            } else {
                                                slot = msg.slot;

                                                log::info!("[ Accounts Num {} ]", &accounts_update.len());
                                                if let Err(e) = account_broadcaster.send(BlockAccountUpdate{block_header: latest_read.block_hash, accounts_update: accounts_update.clone() }).await {
                                                    log::error!("Account BroadCaster Error | Geyser Stream: {:?}", e);
                                                } else {
                                                    log::info!("Account Broadcast");
                                                }    
                                                accounts_update.clear();                                        
                                            }

                                        }
                                        Some(UpdateOneof::Block(msg)) => {
                                            log::info!("time elapsed: {:?}", now.elapsed());
                                            now = Instant::now();
                                            let blockhash = Hash::from_str(msg.blockhash.as_str()).unwrap();
                                            let blocktime = msg.block_time.unwrap().timestamp as u64;
    
                                            let mut latest_lock = latest_block.write().await;
    
                                            latest_lock.block_hash = blockhash;
                                            latest_lock.block_number = msg.block_height.unwrap().block_height;
                                            latest_lock.block_number = blocktime;
                                            latest_lock.slot = msg.slot as i64;

                                            let mut instructions = Vec::new();
                                            let mut logs = Vec::new();
                                           for tx in msg.transactions.into_iter() {
                                                   match create_tx_with_meta(tx).unwrap() {
                                                       solana_transaction_status::TransactionWithStatusMeta::Complete(versioned_transaction_with_status_meta) => {
                                                           let tx_instructions = extract_instructions_with_metadata(
                                                               &versioned_transaction_with_status_meta.meta,
                                                               &versioned_transaction_with_status_meta.transaction.message
                                                           ).unwrap();   

                                                           logs.extend(versioned_transaction_with_status_meta.meta.log_messages.unwrap());
                                                           instructions.extend(tx_instructions);
                                                       },
                                                       _=> {}
                                                   };
                                               }

                                               log::info!("[ Slot: {} || Block Number: {} || Block Hash: {:?} ]", &latest_lock.slot, &latest_lock.block_number, &latest_lock.block_hash);

                                            let accounts_update: BTreeMap<Pubkey, Account> = msg.accounts.clone().into_iter().map(|account|{
                                                let arr: [u8; 32] = account.pubkey.clone().try_into().expect("Vec needs to be of length 32");
                                                let addr = Pubkey::new_from_array(arr);
                                                let account = convert_account_update(account).unwrap();
                                                (addr, account)
                                            }).collect::<BTreeMap<_, _>>();

                                            for (pubkey, _account) in accounts_update.iter() {
                                                log::info!("accounts : {:?}", pubkey);
                                            }

                                            log::info!("[ Insrustions Num {} ||  Logs Num {} || Accounts Num {}  ]", &instructions.len(), &logs.len(), accounts_update.len());
                                                                                        
                                            if let Err(e) = instruction_broadcaster.send(instructions).await {
                                                log::error!("Insruction BroadCaster Error | Geyser Stream: {:?}", e);
                                            }                                              

                                            if let Err(e) = log_broadcaster.send(BlockLogs{block_hash: latest_lock.block_hash, logs }).await {
                                                   log::error!("Log BroadCaster Error | Geyser Stream: {:?}", e);
                                            }

                                         
                                            if let Err(e) = account_broadcaster.send(BlockAccountUpdate{block_header: latest_lock.block_hash, accounts_update }).await {
                                                log::error!("Account BroadCaster Error | Geyser Stream: {:?}", e);
                                            }
                                               
                                        }
                                        Some(UpdateOneof::Ping(_)) => {
                                            let _ = subscribe_tx.send(SubscribeRequest {
                                                ping: Some(SubscribeRequestPing { id: 1 }),
                                                ..Default::default()
                                            })
                                            .await;  
                                        }
                                        _=> {
                                            warn!("Skip All Updates");
                                        },
                                        #[allow(unreachable_patterns)]
                                        None => {
                                            error!("update not found in the message");
                                        },
                                    }
    
   
                                },
                                Err(e) => {
                                    error!("Stream error: {:?}", e);
                                    if matches!(e.code(), tonic::Code::Internal) && e.message().contains("Unexpected EOF") {
                                        warn!("Stream closed by the server. Attempting to reconnect...");
                                        continue;
                                        // Reconnect logic here
                                    }
                                    break;
                                }
                            }
                        }
                    } else {
                        log::error!("Failed to subscribe");
                    }
                }
            }
        }

    #[allow(unreachable_code)]
    Ok(())
}





pub fn convert_account_update(update: SubscribeUpdateAccountInfo) -> Option<Account> {

    let owner: [u8;32] = update.owner.try_into().unwrap();

    Some(Account {
        lamports: update.lamports,
        data: update.data,
        owner: Pubkey::new_from_array(owner),
        executable: update.executable,
        rent_epoch: update.rent_epoch,
    })
}