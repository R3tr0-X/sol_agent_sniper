use solana_sdk::signature::Keypair;
use solana_sdk::{instruction::Instruction, signature::Signature, signer::Signer, 
    system_instruction::transfer, 
    transaction::{Transaction, VersionedTransaction},
    pubkey, pubkey::Pubkey,
    hash::Hash
};
use tokio::{sync::{broadcast::error::RecvError, Mutex, RwLock}, time::Instant};
use arraydeque::ArrayDeque;
use base64::{engine::general_purpose, Engine};

use solana_trader_client_rust::common::signing::SubmitParams;
use solana_trader_proto::api::TransactionMessage;
use solana_trader_client_rust::provider::grpc::GrpcClient;
use std::{sync::Arc, time::Duration};
use crate::utils::{Broadcaster, TxComposeData};


#[allow(dead_code)]
pub const TIP_ACCOUNT: Pubkey = pubkey!("95cfoy472fcQHaw4tPGBTKpn6ZQnfEPfBgDQx6gcRmRg");

#[allow(dead_code)]
async fn broadcast_task(
    auth_signer: Arc<Keypair>,
    client: Arc<Mutex<GrpcClient>>,
    ixes: Arc<RwLock<Vec<Instruction>>>, 
    blockhash: Hash
) -> anyhow::Result<()>
{
   
    let mut client_lock = client.lock().await;
    //let pubkey = client_lock.public_key.unwrap();
    let keypair = client_lock.get_keypair().unwrap();
    let ixs = ixes.read().await;

    let mut txn = VersionedTransaction::from(Transaction::new_signed_with_payer(
        ixs.as_slice(),
        Some(&auth_signer.pubkey()),
        &[auth_signer.as_ref()],
        blockhash
    ));
  
    
    let message_data = txn.message.serialize();
    txn.signatures = vec![Signature::default()];
    txn.signatures[0] = keypair.sign_message(&message_data);
    let serialized_tx = bincode::serialize(&txn)?;
     let messages = vec![TransactionMessage {
        content: general_purpose::STANDARD.encode(serialized_tx),
        is_cleanup: false,
    }];

    let submit_opts = SubmitParams::default();        
    let signature = client_lock.sign_and_submit(messages, submit_opts, false).await.unwrap();
        
    log::info!("{:?} bundle broadcasted to blox_route network", signature);
          
    Ok(())

}



#[allow(dead_code)]
pub async fn bloxroute_broadcaster_worker(
    client: Arc<Mutex<GrpcClient>>,
     bundle_channel: Broadcaster<TxComposeData>,
) -> anyhow::Result<()>
{
    let mut bundle_rx = bundle_channel.subscribe().await;

    let mut cache_ixes: ArrayDeque<Instruction, 30, arraydeque::Saturating> = ArrayDeque::new();
    let new_ixes = Arc::new(RwLock::new(Vec::new()));

    loop {
        tokio::select! {
            msg = bundle_rx.recv() => {
                let broadcast_msg : Result<TxComposeData, RecvError> = msg;
                match broadcast_msg {
                    Ok(broadcast_request) => {                        
 
                    let ixes = broadcast_request.tx_bundle.unwrap();   
                    let signer = broadcast_request.signer;
                    let now = Instant::now();
                    let two_hundred_mili = Duration::from_millis(100);

                           
                            
                    let auth_signer = signer.clone();
                    let blockhash = broadcast_request.recent_blockhash;                        
                    while now.elapsed() <= two_hundred_mili || cache_ixes.len() <= 20 {                                      
                        cache_ixes.extend_back(ixes.clone().into_iter());                                    
                                   
                        for _i in 0..10 {
                            let mut lock = new_ixes.write().await; 
                            lock.push(cache_ixes.pop_front().unwrap());
                        }       
                        new_ixes.write().await.push(transfer(&auth_signer.pubkey(), &TIP_ACCOUNT, broadcast_request.tips.ok_or(0).unwrap()));                            
                    }                                          


                    tokio::task::spawn(
                        broadcast_task(auth_signer.clone(), client.clone(), new_ixes.clone(), blockhash)
                    );                       
                        
                    },
                    Err(e)=>{
                        log::error!("bloxroute_broadcaster_worker {}", e)
                    }
                }
            }
        }
    }
}