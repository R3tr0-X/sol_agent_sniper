use geyser_client::GeyserGrpcClient;
use geyser_protos::{
    geyser::{SubscribeRequest, SubscribeRequestPing}, 
    prelude::{subscribe_update::UpdateOneof, SubscribeUpdateAccountInfo}, tonic
};
use futures::{stream::StreamExt, SinkExt};
use tonic::transport::channel::ClientTlsConfig;
use log::{error, warn};
use solana_sdk::{account::Account, pubkey::Pubkey};
use crate::utils::{AccountMap, LatestBlock};
use tokio::sync::RwLock;
use std::{sync::Arc, time::{Duration, Instant}};


pub async fn account_stream(
    geyser_endpoint: String,
    x_token: Option<String>,
    latest_block: Arc<RwLock<LatestBlock>>,
    account_map: Arc<AccountMap>,
    request: Option<SubscribeRequest>
)-> anyhow::Result<()> {

    log::info!("Starting Account Stream");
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

    loop {
        tokio::select! {
            result = geyser_client.subscribe_with_request(request.clone()) => {
                if let  Ok((mut subscribe_tx, mut stream)) = result {
                    while let Some(message) = stream.next().await {
                        match message {
                                Ok(msg) => {
                                    match msg.update_oneof{
                                        Some(UpdateOneof::Account(msg))=> {                                           
                                            let msg_account = msg.account.unwrap();
                                            
                                            let arr: [u8; 32] = msg_account.pubkey.clone().try_into().expect("Vec needs to be of length 32");
                                            let addr = Pubkey::new_from_array(arr);
                                            let account = convert_account_update(msg_account).unwrap();

                                            if account_map.contains(&addr) {
                                                account_map.insert_or_update(&addr, account, msg.slot);
                                            } else {
                                                account_map.cache_insert(&addr, account, msg.slot);
                                            }
                                           
                                            if msg.slot > slot {                                            
                                                let mut latest_write = latest_block.write().await;
                                                latest_write.slot = msg.slot;
                                                drop(latest_write);
                                                slot = msg.slot;
                                                
                                                let _ = tokio::time::sleep(Duration::from_micros(10));
                                                account_map.cache.clear();
                                                log::info!("[ New Slot: {:?} || Time Elapsed: {:?} ]", &slot, now.elapsed());  
                                                now = Instant::now()                                                                                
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