use geyser_client::GeyserGrpcClient;
use geyser_protos::{
    geyser::{SubscribeRequest, SubscribeRequestPing}, 
    prelude::subscribe_update::UpdateOneof, tonic
};
use geyser_protos::convert_from::create_tx_with_meta;
use futures::{stream::StreamExt, SinkExt};
use tonic::transport::channel::ClientTlsConfig;
use log::{error, warn};
use solana_sdk::instruction::Instruction;
use crate::utils::{BlockLogs, Broadcaster};
use carbon_core::transformers::extract_instructions_with_metadata;
use std::time::Duration;

pub async fn transanction_stream(
    geyser_endpoint: String,
    x_token: Option<String>,
    log_broadcaster: Broadcaster<BlockLogs>,
    instruction_broadcaster: Broadcaster<Vec<Instruction>>,
    request: Option<SubscribeRequest>
)-> anyhow::Result<()> {

    log::info!("Starting Transanction Stream");
    let mut geyser_client = GeyserGrpcClient::build_from_shared(geyser_endpoint)?
        .x_token(x_token)?
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(15))
        .tls_config(ClientTlsConfig::new().with_native_roots().with_enabled_roots())?
        .max_decoding_message_size(1024 * 1024 * 1024)
        .connect().await
        .expect("geyser client error");

    loop {
        tokio::select! {
            result = geyser_client.subscribe_with_request(request.clone()) => {
                if let  Ok((mut subscribe_tx, mut stream)) = result {
                    while let Some(message) = stream.next().await {
                        match message {
                            Ok(msg) => {
                                match msg.update_oneof{
                                    Some(UpdateOneof::Transaction(msg)) => {
                                        let msg_txn_meta = msg.transaction.unwrap();
                                    
                                          
                                           
                                        match create_tx_with_meta(msg_txn_meta).unwrap() {
                                            solana_transaction_status::TransactionWithStatusMeta::Complete(versioned_transaction_with_status_meta) => {
                                                let tx_instructions = extract_instructions_with_metadata(
                                                    &versioned_transaction_with_status_meta.meta,
                                                    &versioned_transaction_with_status_meta.transaction.message
                                                ).unwrap();   

                                                let logs = versioned_transaction_with_status_meta.meta.log_messages.unwrap();

                                                log::info!("[  Tx Instructions {} || Tx Logs {} ]", &tx_instructions.len(), &logs.len());

                                                if let Err(e) = instruction_broadcaster.send(tx_instructions).await {
                                                    log::error!("Insruction BroadCaster Error | Geyser Stream: {:?}", e);
                                                }                             
    
                                                if let Err(e) = log_broadcaster.send(BlockLogs{ logs }).await {
                                                    log::error!("Log BroadCaster Error | Geyser Stream: {:?}", e);
                                                } 
                                                
                                                },
                                                _=> {}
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








#[cfg(test)]
mod test {


    use crate::utils::RequestWithFilters;
    use carbon_core::transformers::extract_instructions_with_metadata;
    use solana_client::rpc_client::SerializableTransaction;
    use solana_sdk::pubkey::Pubkey;
    use futures::{SinkExt, StreamExt};
    use geyser_client::GeyserGrpcClient;
    use geyser_protos::geyser::{subscribe_update::UpdateOneof, SubscribeRequest, SubscribeRequestPing};
    use tonic::transport::ClientTlsConfig;
    use tokio::time::{Duration, Instant};
    use raydium::{AMM_PROGRAM, MARKET_PROGRAM};
    use crate::PUMPFUN_PROGRAM;
    use geyser_protos::convert_from::create_tx_with_meta;



    #[tokio::test]
    async fn call() -> anyhow::Result<()>  {


        let _ = rustls::crypto::ring::default_provider().install_default().expect("Failed to install rustls crypto provider"); 



        let mut geyser_client = GeyserGrpcClient::build_from_shared("https://cockfights-inchworm-hhoiorlful-dedicated-lb.helius-rpc.com:2053".to_string())?
        .x_token(Some("b458b216-b7b5-4d30-b92e-8d3d7004d79b".to_string()))?
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(15))
        .tls_config(ClientTlsConfig::new().with_native_roots().with_enabled_roots())?
        .max_decoding_message_size(1024 * 1024 * 1024)
        .connect().await
        .expect("geyser client error");

        let request = RequestWithFilters::new()
            .set_filter_name(String::from("Progam_Stream"))        
            .add_account_owner(PUMPFUN_PROGRAM.to_string()) 
            .add_account_owner(AMM_PROGRAM.to_string())
            .add_account_owner(MARKET_PROGRAM.to_string())
            //.add_account_owner(spl_token::id().to_string())
            .transaction_subscribe_request().unwrap();

        let mut now = Instant::now();
        let mut count = 0;

        loop {
            tokio::select! {
                result = geyser_client.subscribe_with_request(Some(request.clone())) => {
                    if let  Ok((mut subscribe_tx, mut stream)) = result {
                        while let Some(message) = stream.next().await {
                            match message {
                                Ok(msg) => {
                                    match msg.update_oneof{
                                        Some(UpdateOneof::Transaction(msg))=> {                                           
                                            let msg_txn_meta = msg.transaction.unwrap();     
                                            let msg_slot = msg.slot;     



                                              match create_tx_with_meta(msg_txn_meta).unwrap() {
                                                solana_transaction_status::TransactionWithStatusMeta::Complete(versioned_transaction_with_status_meta) => {
                                                    let tx_instructions = extract_instructions_with_metadata(
                                                        &versioned_transaction_with_status_meta.meta,
                                                        &versioned_transaction_with_status_meta.transaction.message
                                                    ).unwrap();  
                                                    
                                                    let logs = versioned_transaction_with_status_meta.meta.log_messages.unwrap();
                                                    println!("[ Txs Len: {:?} || Logs Len: {:?} || slot: {}] \n", tx_instructions.len(), logs.len(), msg_slot);
                                                    let first_tx = versioned_transaction_with_status_meta.transaction.get_signature();
                                                    println!("[ Tx Hash: {:?} ]", first_tx);
                                                }    
                                                _=> {}                                     

                                            }            
                                        
                                            count += 1;
                                            let elapsed = now.elapsed();                                               
                                            println!("time elapse: {:?} ||  Count: {}", elapsed, count);
                                            now = Instant::now();
                                        }
                                        Some(UpdateOneof::Ping(_)) => {
                                            let _ = subscribe_tx.send(SubscribeRequest {
                                                ping: Some(SubscribeRequestPing { id: 1 }),
                                                ..Default::default()
                                            })
                                            .await;  
                                        }
                                        _=> {
                                            println!("Skip All Updates");
                                        },
                                        #[allow(unreachable_patterns)]
                                        None => {
                                            println!("update not found in the message");
                                        },
                                    }
                                }
                                Err(e) => {
                                    println!("Stream error: {:?}", e);
                                    if matches!(e.code(), tonic::Code::Internal) && e.message().contains("Unexpected EOF") {
                                        println!("Stream closed by the server. Attempting to reconnect...");
                                        continue;
                                        // Reconnect logic here
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }


        Ok(())
    }

}

