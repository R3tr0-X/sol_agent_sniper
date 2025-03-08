use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::signer::Signer;
use solana_sdk::system_instruction::transfer;
use solana_sdk::transaction::{Transaction, VersionedTransaction};
use solana_sdk::{pubkey, pubkey::Pubkey};
use rand::{rngs::OsRng, Rng};
use tokio::sync::broadcast::error::RecvError;
use std::{collections::HashMap, sync::Arc};
use log::{error, info, debug};
use crate::utils::{Broadcaster, TxComposeData};



fn temporal_tip_accounts() -> Vec<Pubkey> {
    const TIP_PDA_0: Pubkey = pubkey!("TEMPaMeCRFAS9EKF53Jd6KpHxgL47uWLcpFArU1Fanq");
    const TIP_PDA_1: Pubkey = pubkey!("noz3jAjPiHuBPqiSPkkugaJDkJscPuRhYnSpbi8UvC4");
    const TIP_PDA_2: Pubkey = pubkey!("noz3str9KXfpKknefHji8L1mPgimezaiUyCHYMDv1GE");
    const TIP_PDA_3: Pubkey = pubkey!("noznbgwYnBLDHu8wcQVCEw6kDrXkPdKkydGJGNXGvL7");
    const TIP_PDA_4: Pubkey = pubkey!("nozc5yT15LazbLTFVZzoNZCwjh3yUtW86LoUyqsBu4L");
    const TIP_PDA_5: Pubkey = pubkey!("nozWCyTPppJjRuw2fpzDhhWbW355fzosWSzrrMYB1Qk");
    const TIP_PDA_6: Pubkey = pubkey!("nozNVWs5N8mgzuD3qigrCG2UoKxZttxzZ85pvAQVrbP");
    const TIP_PDA_7: Pubkey = pubkey!("nozxNBgWohjR75vdspfxR5H9ceC7XXH99xpxhVGt3Bb");

    vec![
        TIP_PDA_0, TIP_PDA_1, TIP_PDA_2, TIP_PDA_3, TIP_PDA_4, TIP_PDA_5, TIP_PDA_6, TIP_PDA_7,
    ]
}


async fn broadcast_task(
    client_name: String,
    tx: Arc<VersionedTransaction>,
    client: Arc<RpcClient>,
) -> anyhow::Result<()>
{

    match client.send_transaction(tx.as_ref()).await {
        Ok(result) => {
            info!("bundle broadcasted on {} network: {}", client_name, result);
        },
        Err(e) => {
            debug!("bundle error: {}", e);
        },
    }

    Ok(())
        
}



pub async fn temporal_broadcaster_worker(
    clients: Arc<HashMap<String, Arc<RpcClient>>>,
    bundle_channel: Broadcaster<TxComposeData>,
) -> anyhow::Result<()>
{
    let mut bundle_rx = bundle_channel.subscribe().await;

    loop {
        tokio::select! {
            msg = bundle_rx.recv() => {
                let broadcast_msg : Result<TxComposeData, RecvError> = msg;
                match broadcast_msg {
                    Ok(broadcast_request) => {
                        
                        let signer = broadcast_request.signer;
                        let mut tx_bundles = broadcast_request.tx_bundle.unwrap();
                        let blockhash = broadcast_request.recent_blockhash;

                        let tip_accounts = temporal_tip_accounts();
                        let tip_account = tip_accounts[OsRng.gen_range(0..tip_accounts.len())];
                        tx_bundles.push(transfer(&signer.pubkey(), &tip_account, broadcast_request.tips.ok_or(0).unwrap()));


                        let tx = VersionedTransaction::from(Transaction::new_signed_with_payer(
                            tx_bundles.as_slice(),
                                Some(&signer.pubkey()),
                                &[signer.as_ref()],
                                blockhash
                        ));


                        let txn = Arc::new(tx);

                    


                        for (service, client) in clients.iter() {
                            let client = Arc::clone(&client);
                            let client_name = service.clone();                                  
        
                            tokio::task::spawn(
                                broadcast_task(client_name, txn.clone(), client)
                            );
                                             
                        }

                               
                                                     
                            
                        
                    }
                    Err(e)=>{
                        error!("rpc broadcaster_worker {}", e)
                    }
                }
            }
        }
    }
}
