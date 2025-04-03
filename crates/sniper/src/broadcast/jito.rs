use anyhow::Result;
use jito_protos::searcher::searcher_service_client::SearcherServiceClient;
use rand::{rngs::OsRng, Rng};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    instruction::Instruction, pubkey::Pubkey, pubkey, signature::{Keypair, Signer}, system_instruction::transfer, transaction::{Transaction, VersionedTransaction}
};

use std::sync::Arc;
use std::collections::HashMap;
use tokio::time::Duration;
use tokio::sync::{broadcast::error::RecvError, Mutex};
use tonic::{service::interceptor::InterceptedService, transport::Channel};
use log::{error, info};
use tokio::time::Instant;
use jito::{send_bundle_with_confirmation, token_authenticator::ClientInterceptor};
use arraydeque::ArrayDeque;

use crate::utils::{Broadcaster, TxComposeData};


pub fn auth_keypair() -> Keypair {
    let bytes_auth_vec = vec![
        170, 102, 199, 216, 226, 201, 23, 43, 26, 120, 207, 73, 110, 164, 116, 178, 255, 140, 255,
        218, 189, 56, 60, 156, 217, 54, 187, 126, 163, 9, 162, 105, 7, 82, 19, 78, 31, 45, 211, 21,
        169, 244, 1, 88, 110, 145, 211, 13, 133, 99, 16, 32, 105, 253, 55, 213, 94, 124, 237, 195,
        235, 255, 7, 72
    ];
    let bytes_auth = bytes_auth_vec.as_slice();
    let auth_keypair = Keypair::from_bytes(bytes_auth).unwrap();
    auth_keypair
}

pub const TIP_PROGRAM_PUBKEY: Pubkey = pubkey!("T1pyyaTNZsKv2WcRAB8oVnk93mLJw2XzjtVYqCsaHqt");

fn generate_tip_accounts() -> Vec<Pubkey> {
    let tip_pda_0 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_0"], &TIP_PROGRAM_PUBKEY).0;
    let tip_pda_1 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_1"], &TIP_PROGRAM_PUBKEY).0;
    let tip_pda_2 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_2"], &TIP_PROGRAM_PUBKEY).0;
    let tip_pda_3 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_3"], &TIP_PROGRAM_PUBKEY).0;
    let tip_pda_4 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_4"], &TIP_PROGRAM_PUBKEY).0;
    let tip_pda_5 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_5"], &TIP_PROGRAM_PUBKEY).0;
    let tip_pda_6 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_6"], &TIP_PROGRAM_PUBKEY).0;
    let tip_pda_7 = Pubkey::find_program_address(&[b"TIP_ACCOUNT_7"], &TIP_PROGRAM_PUBKEY).0;

    vec![
        tip_pda_0, tip_pda_1, tip_pda_2, tip_pda_3, tip_pda_4, tip_pda_5, tip_pda_6, tip_pda_7,
    ]
}



async fn broadcast_task(
    rpc_client: Arc<RpcClient>,
    txns: Arc<Vec<VersionedTransaction>>,   
    client: Arc<Mutex<SearcherServiceClient<InterceptedService<Channel, ClientInterceptor>>>>,
) -> Result<()>
{

    let searcher_client = client.lock().await;

   
    // -------------------Sending Bundle---------------------------------------
    match send_bundle_with_confirmation(
        txns.as_ref(),
        &rpc_client,
        searcher_client,
        )
        .await
        {
            Ok(bundle_results) => {
              info!("Bundle Hashes: {:?}", &bundle_results);
            }
            _ => {            
            }
        } 
        
        Ok(())

}



pub async fn jito_broadcaster_worker(
    rpc_client: Arc<RpcClient>,
    clients: HashMap<String, Arc<Mutex<SearcherServiceClient<InterceptedService<Channel, ClientInterceptor>>>>>,
    bundle_channel: Broadcaster<TxComposeData>,
) -> anyhow::Result<()>
{
    let mut bundle_rx = bundle_channel.subscribe().await;

    let mut cache_ixes: ArrayDeque<Instruction, 30, arraydeque::Saturating> = ArrayDeque::new();
    let mut tip_ix_cache: ArrayDeque<Instruction, 15, arraydeque::Saturating> = ArrayDeque::new();
    let mut txns = Vec::with_capacity(10);

    let mut now = Instant::now();
    
    loop {
        tokio::select! {
            msg = bundle_rx.recv() => {
                let broadcast_msg : Result<TxComposeData, RecvError> = msg;
                match broadcast_msg {
                    Ok(broadcast_request) => {

                        let signer = broadcast_request.signer; 
                        let ixes = broadcast_request.tx_bundle.unwrap();   

                       
                        let two_hundred_mili = Duration::from_millis(100);                    
                        let blockhash = broadcast_request.recent_blockhash;                      


                        if now.elapsed() <= two_hundred_mili || txns.len() <= 6 {                                          

                            #[allow(unused_assignments)]
                            let mut txns_clone = Vec::with_capacity(5);
                            txns_clone = txns.drain(..).collect();
                            let txn_ref = Arc::new(txns_clone);
                             
                            for (_region, client) in clients.iter() {
                                let client = client.clone();
                                tokio::task::spawn(
                                    broadcast_task(rpc_client.clone(), txn_ref.clone(),  client.clone())
                                );
                            }  
                            info!(" ✅ bundle broadcasted to All Jito Regions");  

                            now = Instant::now();      
                        
                        } else {

                            // Instructions Caching 
                            let tip_accounts = generate_tip_accounts();
                            let tip_account = tip_accounts[OsRng.gen_range(0..tip_accounts.len())];
                            cache_ixes.extend_back(ixes.into_iter());
                            let _ = tip_ix_cache.push_back(transfer(&signer.pubkey(), &tip_account, broadcast_request.tips.ok_or(0).unwrap()));


                            // Txn Caching
                            let mut new_ixes = Vec::with_capacity(5);
                            for _i in 0..5 {
                                new_ixes.push(cache_ixes.pop_front().unwrap());
                                new_ixes.push(tip_ix_cache.pop_front().unwrap());
                            }
    
                            let txn = VersionedTransaction::from(Transaction::new_signed_with_payer(
                                new_ixes.as_slice(),
                                Some(&signer.pubkey()),
                                &[signer.as_ref()],
                                blockhash
                            ));
    
                            txns.push(txn);                            

                        }
               
                    }
                    Err(e)=>{
                        error!("Jito_broadcaster_worker {}", e)
                    }   
                }
            }
        }
    }

    #[allow(unreachable_code)]
    Ok(())
}
