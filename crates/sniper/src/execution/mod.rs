use std::{collections::HashMap, sync::Arc};

use dashmap::DashMap;
use geyser_protos::geyser::SubscribeRequest;
use jito::token_authenticator::ClientInterceptor;
use jito_protos::searcher::searcher_service_client::SearcherServiceClient;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use tonic::service::interceptor::InterceptedService;
use tonic::transport::Channel;

use crate::broadcast::{jito_broadcaster_worker, oslot_broadcaster_worker, temporal_broadcaster_worker};

mod geyser_stream;
mod update_worker;
mod buy_sell;
mod new_mints;
mod account_worker;
mod tx_worker;
mod token_balance_worker;


use solana_sdk::signature::Keypair;
use tokio::sync::{Mutex, RwLock};
use tokio::task::JoinHandle;
use crate::utils::{AccountMap, BlockTxLogs, Broadcaster, BuyInfo, LatestBlock, SellInfo, Snipes, TxComposeData};
use log::info;


pub use geyser_stream::block_stream;
pub use account_worker::account_stream;
pub use tx_worker::transanction_stream;
pub use new_mints::new_mints_worker;
pub use buy_sell::{buy_worker, sell_worker};
pub use update_worker::update_worker;
pub use token_balance_worker::token_balance_worker;

pub struct SniperConfig {
    pub buy_amount: u64, 
    pub ape_address: Pubkey,
    pub tip: u64,
}



pub struct Executor {
    payer: Arc<Keypair>,
    config: Arc<SniperConfig>,
    rpc_client: Arc<RpcClient>,
    snipes: Arc<RwLock<Snipes>>,
    account_map: Arc<AccountMap>,
    latest_block: Arc<RwLock<LatestBlock>>,
    tx_log_broadcaster: Broadcaster<BlockTxLogs>,
    sell_broadcaster: Broadcaster<Vec<SellInfo>>,
    buy_broadcaster: Broadcaster<Vec<BuyInfo>>,
    tx_compose_broadcaster: Broadcaster<TxComposeData>,
    token_balance_retry_map: Arc<DashMap<Pubkey, (Pubkey, u64)>>
    
}


impl Executor {
    pub fn new(payer: Arc<Keypair>, rpc_client: Arc<RpcClient>, config: Arc<SniperConfig>) -> Self {
        Self {
            payer,
            rpc_client,
            config,
            snipes: Arc::default(),
            latest_block: Arc::default(),
            tx_log_broadcaster: Broadcaster::new(5),
            account_map: Arc::default(),
            sell_broadcaster: Broadcaster::new(5),
            buy_broadcaster: Broadcaster::new(5),
            tx_compose_broadcaster: Broadcaster::new(5),
            token_balance_retry_map: Arc::default()
        }
    }


    pub fn connect_geyser_block_stream(&mut self, geyser_endpoint: String, x_token: Option<String>, request: Option<SubscribeRequest>, 
        worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>
    ) ->  &mut Self {

        info!("Starting Geyser Block Streams");

        let geyser_handle = tokio::spawn(block_stream(
            geyser_endpoint, 
            x_token, 
            self.latest_block.clone(), 
            request)
        );

        worker_handles.push(geyser_handle);

        self
    }

    pub fn start_geyser_tx_stream(&mut self, geyser_endpoint: String, x_token: Option<String>, 
        request: Option<SubscribeRequest>,
        worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>
    ) -> &mut Self {

        info!("Starting Geyser Transaction Stream");

        let tx_stream_handler = tokio::spawn(
            transanction_stream(
                geyser_endpoint, 
                x_token, 
                self.tx_log_broadcaster.clone(), 
                request
            )
        );

        worker_handles.push(tx_stream_handler);

        self
    }

    pub fn start_geyser_account_stream(&mut self, geyser_endpoint: String, x_token: Option<String>, 
        request: Option<SubscribeRequest>,
        worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>
    ) -> &mut Self {

        info!("Starting Geyser Account Stream");
        let account_stream_handler = tokio::spawn(
            account_stream(
                geyser_endpoint, 
                x_token, 
                self.latest_block.clone(), 
                self.account_map.clone(), 
                request
            )
        );

        worker_handles.push(account_stream_handler);

        self

    }

    pub fn start_new_mint_worker(&mut self, worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>) -> &mut Self {
        
        info!("Starting New Mints Worker");
        let new_mint_handle = tokio::spawn(new_mints_worker(
            self.rpc_client.clone(), 
            self.config.clone(), 
            self.account_map.clone(),
            self.snipes.clone(), 
            self.tx_log_broadcaster.clone(),
            self.buy_broadcaster.clone(),
            self.token_balance_retry_map.clone()
        ));

        worker_handles.push(new_mint_handle);
        self
    }

    pub fn start_buy_sell_workers(&mut self, worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>) -> &mut Self {

        info!("Starting Buy and Sell Workers");         
        let buy_handle = tokio::spawn(buy_worker(
            self.config.clone(),
            self.payer.clone(), 
            self.snipes.clone(), 
            self.latest_block.clone(), 
            self.buy_broadcaster.clone(), 
            self.tx_compose_broadcaster.clone()
        ));

        let sell_handle = tokio::spawn(sell_worker(
            self.config.clone(),
                self.payer.clone(), 
                self.snipes.clone(), 
                self.latest_block.clone(), 
                self.sell_broadcaster.clone(), 
                self.tx_compose_broadcaster.clone()
            )
        );

        worker_handles.push(sell_handle);
        worker_handles.push(buy_handle);

        self
    }

    pub fn start_update_worker(&mut self, worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>) -> &mut Self {

        info!("Starting Update Workers");
        let update_worker_handle = tokio::spawn(update_worker(
            self.rpc_client.clone(),
            self.snipes.clone(), 
            self.latest_block.clone(),
            self.account_map.clone(), 
            self.tx_log_broadcaster.clone(), 
            self.sell_broadcaster.clone(),
        ));

        worker_handles.push(update_worker_handle);
        self

    }

    pub fn start_token_balance_worker(&mut self, worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>) -> &mut Self {

        info!("Starting Token Balance Worker");
        let token_worker_handle = tokio::spawn(token_balance_worker(
            self.token_balance_retry_map.clone(),
            self.tx_log_broadcaster.clone(),
            self.snipes.clone(),
        ));

        worker_handles.push(token_worker_handle);
        self
    }


    pub fn start_jito_broadcast_worker(&mut self, 
        clients: HashMap<String, Arc<Mutex<SearcherServiceClient<InterceptedService<Channel, ClientInterceptor>>>>>,
        worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>
    ) -> &mut Self {

        info!("Starting Jito Broadcaster Worker");
        let jito_handler = tokio::spawn(
            jito_broadcaster_worker(
                self.rpc_client.clone(), 
                clients, 
                self.tx_compose_broadcaster.clone())
        );

        worker_handles.push(jito_handler);
        self
    }


    pub fn start_temporal_broadcast_worker(&mut self, 
        clients: HashMap<String, Arc<RpcClient>>,
        worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>
    ) -> &mut Self {

        info!("Starting Temporal Broadcaster Worker");
        let temporal_handler = tokio::spawn(
            temporal_broadcaster_worker(
                Arc::new(clients), 
                self.tx_compose_broadcaster.clone())
        );

        worker_handles.push(temporal_handler);
        self
    }

    pub fn start_oslot_broadcast_worker(&mut self, 
        clients: HashMap<String, Arc<RpcClient>>,
        worker_handles: &mut Vec<JoinHandle<anyhow::Result<()>>>
    ) -> &mut Self {

        info!("Starting Temporal Broadcaster Worker");
        let oslot_handler = tokio::spawn(
            oslot_broadcaster_worker(
                Arc::new(clients), 
                self.tx_compose_broadcaster.clone())
        );

        worker_handles.push(oslot_handler);
        self
    }
        
}
