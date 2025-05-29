use std::{sync::Arc, 
    time::Duration
};
use jito_protos::{
    auth::{auth_service_client::AuthServiceClient, Role},
    bundle::Bundle,
    convert::proto_packet_from_versioned_tx,
    searcher::{
        searcher_service_client::SearcherServiceClient, SendBundleRequest, SendBundleResponse,
    },
};
use log::error;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    signature::{Keypair, Signature},
    transaction::VersionedTransaction,
};
use thiserror::Error;
use tonic::{
    codegen::InterceptedService,
    transport,
    transport::{Channel, Endpoint},
    Response, Status,
};
pub use tokio::sync::MutexGuard;

use crate::token_authenticator::ClientInterceptor;
pub use crate::jito_auth::auth_keypair;

pub mod token_authenticator;
pub mod jito_auth;
pub mod heartbeat;
// pub mod deshred;

#[derive(Debug, Error)]
pub enum BlockEngineConnectionError {
    #[error("transport error {0}")]
    TransportError(#[from] transport::Error),
    #[error("client error {0}")]
    ClientError(#[from] Status),
}

#[derive(Debug, Error)]
pub enum BundleRejectionError {
    #[error("bundle lost state auction, auction: {0}, tip {1} lamports")]
    StateAuctionBidRejected(String, u64),
    #[error("bundle won state auction but failed global auction, auction {0}, tip {1} lamports")]
    WinningBatchBidRejected(String, u64),
    #[error("bundle simulation failure on tx {0}, message: {1:?}")]
    SimulationFailure(String, Option<String>),
    #[error("internal error {0}")]
    InternalError(String),
}

pub type BlockEngineConnectionResult<T> = Result<T, BlockEngineConnectionError>;

pub async fn get_searcher_client(
    block_engine_url: &str,
    auth_keypair: &Arc<Keypair>,
) -> BlockEngineConnectionResult<
    SearcherServiceClient<InterceptedService<Channel, ClientInterceptor>>,
> {
    let auth_channel = create_grpc_channel(block_engine_url).await?;
    let client_interceptor = ClientInterceptor::new(
        AuthServiceClient::new(auth_channel),
        auth_keypair,
        Role::Searcher,
    )
    .await?;

    let searcher_channel = create_grpc_channel(block_engine_url).await?;
    let searcher_client =
        SearcherServiceClient::with_interceptor(searcher_channel, client_interceptor);
    Ok(searcher_client)
}

pub async fn create_grpc_channel(url: &str) -> BlockEngineConnectionResult<Channel> {
    let mut endpoint = Endpoint::from_shared(url.to_string()).expect("invalid url");
    if url.starts_with("https") {
        let url_string = String::from(url);
        let domain_name = url_string.replace("https://", "");


        let tls = tonic::transport::ClientTlsConfig::new()
            .with_enabled_roots()
            .domain_name(domain_name);

        endpoint = endpoint.tls_config(tls)?;
    }
    Ok(endpoint.connect().await?)
}

pub async fn send_bundle_with_confirmation(
    transactions: &[VersionedTransaction],
    rpc_client: &Arc<RpcClient>,
    mut searcher_client: MutexGuard<'_, SearcherServiceClient<InterceptedService<Channel, ClientInterceptor>>>,
) -> Result<Vec<Signature>, Box<dyn std::error::Error>> {
    let bundle_signatures: Vec<Signature> =
        transactions.iter().map(|tx| tx.signatures[0]).collect();
    
    if let Ok(_result) = send_bundle_no_wait(transactions, &mut searcher_client).await{
        let time_left = Duration::from_millis(600);
        let _ = tokio::time::sleep(time_left);    
  
        let futs: Vec<_> = bundle_signatures
            .iter()
            .map(|sig| {
                rpc_client.get_signature_status_with_commitment(sig, CommitmentConfig::processed())
            })
            .collect();
        let results = futures_util::future::join_all(futs).await;
        if results.iter().all(|r| matches!(r, Ok(Some(Ok(()))))) {       
            return Ok(bundle_signatures);
        } else {
            error!("Transactions in bundle did not land");
            return Err(Box::new(BundleRejectionError::InternalError(String::from("Bundle not included"))));     
        }
    } else {
        return Err(Box::new(BundleRejectionError::InternalError(String::from("Bundle not included"))));
    }
        
}

pub async fn send_bundle_no_wait(
    transactions: &[VersionedTransaction],
    searcher_client: &mut MutexGuard<'_, SearcherServiceClient<InterceptedService<Channel, ClientInterceptor>>>,
) -> Result<Response<SendBundleResponse>, Status> {
    // convert them to packets + send over
    let packets: Vec<_> = transactions
        .iter()
        .map(proto_packet_from_versioned_tx)
        .collect();

    searcher_client
        .send_bundle(SendBundleRequest {
            bundle: Some(Bundle {
                header: None,
                packets,
            }),
        })
        .await
}
