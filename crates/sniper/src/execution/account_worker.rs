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
                                                
                                                account_map.cache_clear();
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





// #[cfg(test)]
// mod test {


//     use crate::{execution::account_worker::convert_account_update, utils::{RequestWithFilters}};
//     use solana_sdk::pubkey::Pubkey;
//     use futures::{SinkExt, StreamExt};
//     use geyser_client::GeyserGrpcClient;
//     use geyser_protos::geyser::{subscribe_update::UpdateOneof, SubscribeRequest, SubscribeRequestPing};
//     use tonic::transport::ClientTlsConfig;
//     use tokio::time::{Duration, Instant};
//     use raydium::{AMM_PROGRAM, MARKET_PROGRAM};
//     use crate::PUMPFUN_PROGRAM;
//     use geyser_protos::convert_from::create_tx_with_meta;



//     #[tokio::test]
//     async fn account_test_worker() -> anyhow::Result<()>  {

//         let _ = rustls::crypto::ring::default_provider().install_default().expect("Failed to install rustls crypto provider");

//         let mut geyser_client = GeyserGrpcClient::build_from_shared("https://solana-yellowstone-grpc.publicnode.com:443".to_string())?
//         .connect_timeout(Duration::from_secs(15))
//         .timeout(Duration::from_secs(15))
//         .tls_config(ClientTlsConfig::new().with_native_roots().with_enabled_roots())?
//         .max_decoding_message_size(1024 * 1024 * 1024)
//         .connect().await
//         .expect("geyser client error");

//         let request = RequestWithFilters::new()
//             .set_filter_name(String::from("Progam_Stream"))        
//             .add_account_owner(PUMPFUN_PROGRAM.to_string()) 
//             .add_account_owner(AMM_PROGRAM.to_string())
//             .add_account_owner(MARKET_PROGRAM.to_string())
//             .add_account_owner(spl_token::id().to_string())
//             //.add_account_owner(spl_token::id().to_string())
//             .account_subscribe_request().unwrap();

//         let mut now = Instant::now();
//         let mut count = 0;

//         loop {
//             tokio::select! {
//                 result = geyser_client.subscribe_with_request(Some(request.clone())) => {
//                     if let  Ok((mut subscribe_tx, mut stream)) = result {
//                         while let Some(message) = stream.next().await {
//                             match message {
//                                 Ok(msg) => {
//                                     match msg.update_oneof{
//                                         Some(UpdateOneof::Account(msg))=> {   
//                                             let msg_account = msg.account.unwrap();
                                            
//                                             let arr: [u8; 32] = msg_account.pubkey.clone().try_into().expect("Vec needs to be of length 32");
//                                             let addr = Pubkey::new_from_array(arr);
//                                             let account = convert_account_update(msg_account).unwrap();                                           
                                           
//                                             println!("[ Slot: {:?} || Time Elapsed: {:?}  \n 
//                                             Account: {:?} || Owner: {:?} ]", &msg.slot, now.elapsed(), 
//                                             addr, account.owner);  
//                                             now = Instant::now();                                                                          
                                                                                
                                            
//                                         }
//                                         Some(UpdateOneof::Ping(_)) => {
//                                             let _ = subscribe_tx.send(SubscribeRequest {
//                                                 ping: Some(SubscribeRequestPing { id: 1 }),
//                                                 ..Default::default()
//                                             })
//                                             .await;  
//                                         }
//                                         _=> {
//                                             println!("Skip All Updates");
//                                         },
//                                         #[allow(unreachable_patterns)]
//                                         None => {
//                                             println!("update not found in the message");
//                                         },
//                                     }
//                                 }
//                                 Err(e) => {
//                                     println!("Stream error: {:?}", e);
//                                     if matches!(e.code(), tonic::Code::Internal) && e.message().contains("Unexpected EOF") {
//                                         println!("Stream closed by the server. Attempting to reconnect...");
//                                         continue;
//                                         // Reconnect logic here
//                                     }
//                                     break;
//                                 }
//                             }
//                         }
//                     }
//                 }
//             }
//         }


//         Ok(())
//     }

// }

