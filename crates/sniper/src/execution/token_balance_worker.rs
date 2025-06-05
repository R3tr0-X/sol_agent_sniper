use carbon_core::deserialize::ArrangeAccounts;
use dashmap::DashMap;
use tokio::sync::RwLock;
use std::sync::Arc;
use solana_sdk::pubkey::Pubkey;

use crate::decode_token_instruction;
use crate::{TokenProgramInstruction, 
    token::{Transfer, TransferChecked}
};





use crate::utils::{BlockTxLogs, Broadcaster, Snipes};




pub async fn token_balance_worker(
    retry_map: Arc<DashMap<Pubkey, (Pubkey, u64)>>,
    instruction_channel: Broadcaster<BlockTxLogs>,
    snipes: Arc<RwLock<Snipes>>    
) -> anyhow::Result<()> {


    let mut instruction_rx = instruction_channel.subscribe().await;

    loop {
        tokio::select! {
            msg = instruction_rx.recv() => {
            let instructions = msg;               
        
            match instructions {
                Ok(instructions) => {
                    let instructions = instructions.txns;
        
                    for instruction in instructions.into_iter() { 
                        if let Some(token_ix) = decode_token_instruction(instruction) {
                            match token_ix.data {
                                TokenProgramInstruction::TransferChecked(transfer_checked) => {
                                    let addrs = TransferChecked::arrange_accounts(&token_ix.accounts).unwrap();
                                    update_remove(retry_map.clone(), snipes.clone(), addrs.destination, transfer_checked.amount).await;  

                                    let mut snipe_write = snipes.write().await;
                                    retry_map.iter_mut()
                                    .for_each(|mut token| {
                                       token.value_mut().1 += 1;

                                       if token.value().1 >= 12_u64 {
                                        if let Some(_pumpfun_token) = snipe_write.pumpfun.remove(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);        
                                        }  else if let Some(_pumpswap_token) = snipe_write.pumpswap.get(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);
                                        } else if let Some(_raydium_token) = snipe_write.raydium.get(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);
                                        } else if let Some(_launchlab_token) = snipe_write.launchlab.get(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);
                                        }

                                       }
                                    });     
                                },
                                TokenProgramInstruction::Transfer(transfer) => {
                                    let addrs = Transfer::arrange_accounts(&token_ix.accounts).unwrap();
                                    update_remove(retry_map.clone(), snipes.clone(), addrs.destination, transfer.amount).await;

                                    let mut snipe_write = snipes.write().await;
                                    retry_map.iter_mut()
                                    .for_each(|mut token| {
                                       token.value_mut().1 += 1;

                                       if token.value().1 >= 12_u64 {
                                        if let Some(_pumpfun_token) = snipe_write.pumpfun.remove(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);        
                                        }  else if let Some(_pumpswap_token) = snipe_write.pumpswap.get(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);
                                        } else if let Some(_raydium_token) = snipe_write.raydium.get(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);
                                        } else if let Some(_launchlab_token) = snipe_write.launchlab.get(&token.value().0) {
                                            log::info!("Mev Auction Failed: {:?}", token.value().0);
                                        }

                                       }
                                    });
                                },
                                _ => {}
                            }
                        }
        
                    }
                },
                Err(_) => {}
            }
        }
      }
    }

    #[allow(unreachable_code)]
    Ok(())

}


pub async fn update_remove(
    retry_map: Arc<DashMap<Pubkey, (Pubkey, u64)>>,
    snipes: Arc<RwLock<Snipes>>,
    token_ata: Pubkey,
    token_amount: u64,
) {

    let snipe_read = snipes.read().await;

    if let Some((_token, (mint, _retry))) = retry_map.remove(&token_ata) {
        if let Some(pumpfun_token) = snipe_read.pumpfun.get(&mint) {
            let mut pumpfun_write =  pumpfun_token.write().await;
            pumpfun_write.strategy.position.token_held = token_amount as f64;                          
        }  else if let Some(pumpswap_token) = snipe_read.pumpswap.get(&mint) {
            let mut pumpswap_write =  pumpswap_token.write().await;
            pumpswap_write.strategy.position.token_held = token_amount as f64;
        } else if let Some(raydium_token) = snipe_read.raydium.get(&mint) {
            let mut raydium_write =  raydium_token.write().await;
            raydium_write.strategy.position.token_held = token_amount as f64;
        } else if let Some(launchlab_token) = snipe_read.launchlab.get(&mint) {
            let mut launchlab_write = launchlab_token.write().await;
            launchlab_write.strategy.position.token_held = token_amount as f64;
        }
    }
}



// pub async fn sol_token_index_worker(
//     account_map: Arc<AccountMap>,
//     snipes: Arc<RwLock<Snipes>>,
//     instruction_channel: Broadcaster<BlockTxLogs>,
// ) -> anyhow::Result<()>
// {


//     let mut instruction_rx = instruction_channel.subscribe().await;   

//     loop {
//         tokio::select! {
//             msg = instruction_rx.recv() => {
//                 let instructions = msg;               

                
//                 match instructions {
//                     Ok(instructions) => {
//                         let instructions = instructions.txns;

//                         for instruction in instructions.into_iter() { 
//                             if let Some(token_ix) = decode_token_instruction(instruction) {
//                                 match token_ix.data {
//                                     crate::TokenProgramInstruction::TransferChecked(transfer_checked) => {



//                                     },
//                                     crate::TokenProgramInstruction::Transfer(transfer) => {

//                                     },
//                                     crate::TokenProgramInstruction::TransferSol(transfer_sol) => {

//                                     },
//                                 }
//                             }

//                         }
//                     },
//                     Err(e) => {}
//                 }
//             }
//         }
//     }

//     Ok(())
// }