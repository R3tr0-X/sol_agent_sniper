use geyser_client::GeyserGrpcClient;
use geyser_protos::{
    geyser::{SubscribeRequest, SubscribeRequestPing}, 
    prelude::subscribe_update::UpdateOneof, tonic
};

use futures::{stream::StreamExt, SinkExt};
use tonic::transport::channel::ClientTlsConfig;
use log::{error, warn};
use solana_sdk::hash::Hash;
use crate::utils::LatestBlock;
use tokio::sync::RwLock;
use std::{str::FromStr, sync::Arc, time::Duration};


pub async fn block_stream(
    geyser_endpoint: String,
    x_token: Option<String>,
    latest_block: Arc<RwLock<LatestBlock>>,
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

                                            log::info!("[ Block Hash: {:?} || Slot: {:?} ]", &latest_lock.block_hash, latest_lock.slot);
                                               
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

