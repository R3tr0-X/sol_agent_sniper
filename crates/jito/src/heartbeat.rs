use std::{
    net::SocketAddr,
    sync::Arc,
    thread::sleep,
    time::{Duration, Instant},
};

use tokio::sync::mpsc::Receiver;
use jito_protos::{
    auth::{auth_service_client::AuthServiceClient, Role},
    shredstream::{shredstream_client::ShredstreamClient, Heartbeat},
};
use log::{info, warn, debug, error};
use solana_sdk::signature::Keypair;
use tonic::{codegen::InterceptedService, transport::Channel, Code};
use crate::token_authenticator::ClientInterceptor;
use super::{create_grpc_channel, BlockEngineConnectionResult};
use std::sync::atomic::AtomicU64;


#[derive(Default)]
pub struct ShredStreamMetric {
    pub entry_count: AtomicU64,
    pub txn_count: AtomicU64,
    pub recovered_count: AtomicU64,
    pub bincode_deserialize_error_count: AtomicU64,
    pub fec_recovery_error_count: AtomicU64,
    pub client_restart_count: u64,
    pub successful_heartbeat_count: u64,
    pub failed_heartbeat_count: u64,
    pub client_restart_count_cumulative: u64,
    pub successful_heartbeat_count_cumulative: u64,
    pub failed_heartbeat_count_cumulative: u64,
} 

impl ShredStreamMetric {
    pub fn new() -> Self {
        Self { 
            client_restart_count: 0, 
            successful_heartbeat_count: 0, 
            failed_heartbeat_count: 0, 
            client_restart_count_cumulative: 0, 
            successful_heartbeat_count_cumulative: 0, 
            failed_heartbeat_count_cumulative: 0,
            entry_count: AtomicU64::new(0),
            txn_count: AtomicU64::new(0),
            recovered_count: AtomicU64::new(0),
            bincode_deserialize_error_count: AtomicU64::new(0),
            fec_recovery_error_count: AtomicU64::new(0), 
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn heartbeat_loop_thread(
    block_engine_url: String,
    auth_url: String,
    auth_keypair: Arc<Keypair>,
    desired_regions: Vec<String>,
    recv_socket: SocketAddr,
    mut grpc_restart_signal: Receiver<()>,
) -> anyhow::Result<()> {
    
    
    let heartbeat_socket = jito_protos::shared::Socket {
        ip: recv_socket.ip().to_string(),
        port: recv_socket.port() as i64,
    };


    let mut heartbeat_interval = Duration::from_millis(500); //start with 1s, change based on server suggestion
    // use tick() since we want to avoid thread::sleep(), as it's not interruptable. want to be interruptable for exiting quickly

    let mut metric = ShredStreamMetric::new();

    loop {   

        info!("Starting heartbeat client");
        let shredstream_client_res = get_grpc_client(
            block_engine_url.clone(),
            auth_url.clone(),
            &auth_keypair,
        ).await;
    
        let mut shredstream_client  = match shredstream_client_res {
            Ok(c) => c,
            Err(e) => {
                warn!("Failed to connect to block engine, retrying. Error: {e}");
                    metric.client_restart_count += 1;
                    println!(
                    "shredstream_proxy-heartbeat_client_error \n
                    block_engine_url: {} \n
                    error_str: {}",
                    &block_engine_url,
                    &e.to_string(),
                );
                sleep(Duration::from_secs(2));
                // avoid sending heartbeat, try acquiring grpc client again
                break;
            }
        };

        let mut tick = Instant::now();
        let mut count = 0;

        loop {
            if tick.elapsed() >= heartbeat_interval {
                let heartbeat_result = shredstream_client
                    .send_heartbeat(Heartbeat {
                        socket: Some(heartbeat_socket.clone()),
                        regions: desired_regions.clone(),
                    }).await;

                    match heartbeat_result {
                        Ok(hb) => {
                            // retry sooner in case a heartbeat fails
                            let new_interval = Duration::from_millis((hb.get_ref().ttl_ms / 3) as u64);
                            if heartbeat_interval != new_interval {

                                info!("Sending heartbeat every {new_interval:?}.");
                                heartbeat_interval = new_interval;
                            }
                            metric.successful_heartbeat_count += 1;
                        }
                        Err(err) => {
                            if err.code() == Code::InvalidArgument {
                                panic!("Invalid arguments: {err}.");
                            };
                            error!(
                                "shredstream heartbeat_send_error \n
                                block_engine_url: {} \n
                                error msg: {}", 
                                &block_engine_url,
                                err.to_string(),
                            );
                            metric.failed_heartbeat_count += 1;
                        }
                    } 

                tick = Instant::now();
                count += 1;

            } else if count >= 30 {
                debug!(
                    "shredstream heartbeat_stats \n
                    block_engine_url: {} \n
                    successful_heartbeat_count: {} \n
                    failed_heartbeat_count: {} \n
                    client_restart_count: {}",
                    &block_engine_url,
                    &metric.successful_heartbeat_count, 
                    &metric.failed_heartbeat_count, 
                    &metric.client_restart_count,
                );
                metric.successful_heartbeat_count_cumulative += metric.successful_heartbeat_count;
                metric.failed_heartbeat_count_cumulative += metric.failed_heartbeat_count;
                metric.client_restart_count_cumulative += metric.client_restart_count;
                metric.successful_heartbeat_count = 0;
                metric.failed_heartbeat_count = 0;
                metric.client_restart_count = 0;

                count = 0;

            } 

            // restart grpc client if no shreds received
            if let Some(_) = grpc_restart_signal.recv().await {
                // refresh_thread_hdl.abort();
                warn!(
                    "No shreds received recently, restarting heartbeat client \n
                    shredstream heartbeat_restart_signal \n
                    block_engine_url: {}  \n 
                    desired_regions: {} \n
                    client_restart_count: {}",
                    &block_engine_url,
                    format!("{desired_regions:?}"),
                    metric.client_restart_count
                );
            }
        }    
                               
    }
            
    
    info!("Exiting heartbeat thread, sent {} successful, {} failed heartbeats. Client restarted {} times.", 
        metric.successful_heartbeat_count_cumulative, 
        metric.failed_heartbeat_count_cumulative, 
        metric.client_restart_count_cumulative
    );

    Ok(())
    
}



pub async fn get_grpc_client(
    block_engine_url: String,
    auth_url: String,
    auth_keypair: &Arc<Keypair>,
) -> anyhow::Result<
        ShredstreamClient<Channel>,
        // tokio::task::JoinHandle<BlockEngineConnectionResult<()>>,
    > {
    //let auth_channel = create_grpc_channel(auth_url).await?;
    let searcher_channel = create_grpc_channel(&block_engine_url).await?;
    // let (_client_interceptor, thread_handle) = ClientInterceptor::new(
    //        AuthServiceClient::new(auth_channel),
    //        auth_keypair,
    //        Role::ShredstreamSubscriber  
    //     )
    //     .await?;
    let searcher_client = ShredstreamClient::new(searcher_channel); //::with_interceptor(searcher_channel, client_interceptor);
    Ok(searcher_client)
}