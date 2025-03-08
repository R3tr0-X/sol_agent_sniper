use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::{
    broadcast::error::RecvError,
    RwLock, 
};

use solana_sdk::signer::{keypair::Keypair, Signer};
use crate::get_buy_ix;
use crate::utils::{Broadcaster, BuyInfo, LatestBlock, SellInfo, Snipes, TxComposeData};

use super::SniperConfig;


pub async fn sell_worker(
    config: Arc<SniperConfig>,
    payer: Arc<Keypair>,
    snipes: Arc<RwLock<Snipes>>,
    latest_block: Arc<RwLock<LatestBlock>>,
    sell_channel: Broadcaster<Vec<SellInfo>>,
    tx_compose_channel: Broadcaster<TxComposeData>,
) -> anyhow::Result<()> {

    let mut sell_rx = sell_channel.subscribe().await;
    loop {
        tokio::select! {
            msg = sell_rx.recv() => {
                let sells: Result<Vec<SellInfo>, RecvError> = msg;

                match sells {
                    Ok(sells) => {
                        
                        let snipes_read = snipes.read().await;
                        let mut swap_ixes = Vec::new();
                        for sell in sells.into_iter() {
                            if let Some(raydium_token) = snipes_read.raydium.get(&sell.token) {
                                let raydium_read = raydium_token.read().unwrap();

                                let is_pc = raydium_read.strategy.pool.is_pc;

                                let amount_out = raydium_read.strategy.pool.swap(sell.sell_amount, is_pc).unwrap();

                                let swap_ix = raydium_read.strategy.pool.swap_ixes(
                                    &payer.pubkey(), 
                                    &raydium_read.token_ata, 
                                    &raydium_read.wsol_ata, 
                                    sell.sell_amount, 
                                    amount_out / 2, 
                                    is_pc
                                    ).unwrap();

                                swap_ixes.push(swap_ix);
                            }


                        }

                        let latest_block_lock = latest_block.read().await;
                        let mut tx_compose_data = TxComposeData::default();
                        tx_compose_data.tx_bundle = Some(swap_ixes);
                        tx_compose_data.signer = payer.clone();
                        tx_compose_data.eoa = payer.pubkey();
                        tx_compose_data.origin = Some(String::from_str("Sniper Buy actor").unwrap());
                        tx_compose_data.recent_blockhash = latest_block_lock.block_hash;
                        tx_compose_data.tips = Some(config.tip);

                        if let Err(e) = tx_compose_channel.send(tx_compose_data).await {
                            log::error!("Error Sell Worker => Tx Compose Chanel: {:?}", e);
                        }
                    },
                    Err(e) => {
                        log::error!("Error Sell Woker Starvation: {:?}", e);
                    },
                }

            }            
        }
    }

    #[allow(unreachable_code)]
    Ok(())
}


pub async fn buy_worker(
    config: Arc<SniperConfig>,
    payer: Arc<Keypair>,
    snipes: Arc<RwLock<Snipes>>,
    latest_block: Arc<RwLock<LatestBlock>>,
    buy_channel: Broadcaster<Vec<BuyInfo>>,
    tx_compose_channel: Broadcaster<TxComposeData>,
) -> anyhow::Result<()> {

    let mut buy_rx = buy_channel.subscribe().await;
    loop {
        tokio::select! {
            msg = buy_rx.recv() => {
                let buys: Result<Vec<BuyInfo>, RecvError> = msg;

                match buys {
                    Ok(buys) => {
                        
                        let snipes_read = snipes.read().await;
                        let mut swap_ixes = Vec::new();
                        for buy in buys.into_iter() {

                            match buy.trade_type {
                                crate::utils::TradeType::Raydium =>  {
                                    if let Some(raydium_token) = snipes_read.raydium.get(&buy.token) {
                                        let raydium_read = raydium_token.read().unwrap();
        
                                        let is_pc = raydium_read.strategy.pool.is_pc;
                                        let amount_out = raydium_read.strategy.pool.swap(buy.buy_amount, !is_pc).unwrap();
        
                                        let swap_ix = raydium_read.strategy.pool.swap_ixes(
                                            &payer.pubkey(), 
                                            &raydium_read.token_ata, 
                                            &raydium_read.wsol_ata, 
                                            buy.buy_amount,
                                            amount_out / 2, 
                                            !is_pc
                                        ).unwrap();
        
                                        swap_ixes.push(swap_ix);
                                    }

                                },
                                crate::utils::TradeType::Pumpfun => {
                                    if let Some(pumpfun_token) = snipes_read.pumpfun.get(&buy.token) {
                                        let pumpfun_read = pumpfun_token.read().unwrap();

                                        let amount_out = pumpfun_read.pool.get_buy_price(buy.buy_amount).unwrap();

                                        let buy_ix = get_buy_ix(
                                            amount_out as u64, 
                                            buy.buy_amount,
                                            pumpfun_read.mint,
                                            pumpfun_read.bonding_curve,
                                            pumpfun_read.associated_bonding_curve,
                                            pumpfun_read.token_ata,
                                            payer.pubkey(),
                                        ).unwrap();

                                        swap_ixes.push(buy_ix);

                                    }
                                },
                            }                        


                        }

                        let latest_block_lock = latest_block.read().await;
                        let mut tx_compose_data = TxComposeData::default();
                        tx_compose_data.tx_bundle = Some(swap_ixes);
                        tx_compose_data.signer = payer.clone();
                        tx_compose_data.eoa = payer.pubkey();
                        tx_compose_data.origin = Some(String::from_str("Sniper Buy actor").unwrap());
                        tx_compose_data.recent_blockhash = latest_block_lock.block_hash;
                        tx_compose_data.tips = Some(config.tip);

                        if let Err(e) = tx_compose_channel.send(tx_compose_data).await {
                            log::error!("Error Buy Worker => Tx Compose Chanel: {:?}", e);
                        }
                    },
                    Err(e) => {
                        log::error!("Error Sell Woker Starvation: {:?}", e);
                    },
                }

            }            
        }
    }

    #[allow(unreachable_code)]
    Ok(())
}