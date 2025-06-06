use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::{
    broadcast::error::RecvError,
    RwLock, 
};

use solana_sdk::signer::{keypair::Keypair, Signer};
use crate::utils::{Broadcaster, BuyInfo, LatestBlock, SellInfo, Snipes, TxComposeData, TradeType};
use crate::pumpfun_swap::{pumpswap_buy_ix, pumpswap_sell_ix};
use crate::pumpfun::{pumpfun_buy_ix, pumpfun_sell_ix};
use crate::launch_lab::{launchlab_buy_exact_in_ix, launchlab_sell_exact_in_ix};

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

                            match sell.trade_type {
                                TradeType::Raydium => {
                                    if let Some(raydium_token) = snipes_read.raydium.get(&sell.token) {
                                        let raydium_read = raydium_token.read().await;
        
                                        let is_pc = raydium_read.strategy.pool.is_pc;
        
                                        let amount_out = raydium_read.strategy.pool.swap(sell.sell_amount, !is_pc).unwrap();
        
                                        let swap_ix = raydium_read.strategy.pool.swap_ixes(
                                            &payer.pubkey(), 
                                            &raydium_read.token_ata, 
                                            &raydium_read.wsol_ata, 
                                            sell.sell_amount, 
                                            amount_out, 
                                            is_pc
                                            ).unwrap();
        
                                        swap_ixes.push(swap_ix);
                                    }
                                },
                                TradeType::Pumpfun => {
                                    if let Some(pumpfun_token) = snipes_read.pumpfun.get(&sell.token) {
                                        let pumpfun_read = pumpfun_token.read().await;

                                        let amount_out = pumpfun_read.strategy.pool.get_sell_price(sell.sell_amount).unwrap() as u64;  
                                        let amount_with_slippage = pumpfun_read.strategy.pool.amount_with_slippage(amount_out, false).unwrap(); 

                                        let sell_ix = pumpfun_sell_ix(
                                            sell.sell_amount, 
                                            amount_with_slippage, 
                                            pumpfun_read.mint,
                                            pumpfun_read.bonding_curve,
                                            pumpfun_read.associated_bonding_curve,
                                            pumpfun_read.token_ata,
                                            payer.as_ref(),
                                        ).unwrap();

                                        swap_ixes.push(sell_ix);

                                    }

                                },
                                TradeType::PumpSwap => {
                                    if let Some(pumpswap_token) = snipes_read.pumpswap.get(&sell.token) {
                                        let pumpswap_read = pumpswap_token.read().await;

                                        let amount_out = pumpswap_read.strategy.pool.swap(sell.sell_amount, !pumpswap_read.strategy.pool.is_base);
                                        let amount_with_slippage = pumpswap_read.strategy.pool.amount_with_slippage(amount_out, false).unwrap();

                                        let (base_token_account, quote_token_account) = if pumpswap_read.strategy.pool.is_base {
                                            (pumpswap_read.token_ata, pumpswap_read.wsol_ata)
                                        } else {
                                            (pumpswap_read.wsol_ata, pumpswap_read.token_ata)
                                        };

                                        let sell_ix = pumpswap_sell_ix(
                                            sell.sell_amount, 
                                            amount_with_slippage, 
                                            pumpswap_read.strategy.pool.pool_address,
                                            payer.pubkey(),
                                            pumpswap_read.strategy.pool.base_mint,
                                            pumpswap_read.strategy.pool.quote_mint,
                                            base_token_account, 
                                            quote_token_account,
                                            pumpswap_read.strategy.pool.pool_base_token_account,
                                            pumpswap_read.strategy.pool.pool_quote_token_account,
                                            pumpswap_read.base_token_program,
                                            pumpswap_read.quote_token_program,
                                        ).unwrap();

                                        swap_ixes.push(sell_ix);

                                    } 
                                }, 
                                TradeType::LaunchLab => {
                                    if let Some(launchlab_token) = snipes_read.launchlab.get(&sell.token) { 
                                        let launchlab_read = launchlab_token.read().await;

                                        let amount_out = launchlab_read.strategy.pool.swap(sell.sell_amount, launchlab_read.strategy.pool.is_base);
                                        let amount_with_slippage = launchlab_read.strategy.pool.swap(amount_out, false);

                                        let (base_token_account, quote_token_account) = if launchlab_read.strategy.pool.is_base {
                                            (launchlab_read.token_ata, launchlab_read.wsol_ata)
                                        } else {
                                            (launchlab_read.wsol_ata, launchlab_read.token_ata)
                                        };

                                        let sell_ix = launchlab_sell_exact_in_ix(
                                            sell.sell_amount, 
                                            amount_with_slippage,
                                            0, 
                                            payer.pubkey(),
                                            launchlab_read.strategy.pool.authority,
                                            launchlab_read.strategy.pool.platform_config,
                                            launchlab_read.strategy.pool.pool_address,
                                            launchlab_read.strategy.pool.base_mint,
                                            launchlab_read.strategy.pool.quote_mint,
                                            base_token_account, 
                                            quote_token_account,
                                            launchlab_read.strategy.pool.base_vault,
                                            launchlab_read.strategy.pool.quote_vault,
                                            launchlab_read.strategy.pool.base_token_program,
                                            launchlab_read.strategy.pool.quote_token_program,
                                        ).unwrap();

                                        swap_ixes.push(sell_ix);
                                    }

                                }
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
                                TradeType::Raydium =>  {
                                    if let Some(raydium_token) = snipes_read.raydium.get(&buy.token) {
                                        let raydium_read = raydium_token.read().await;
        
                                        let is_pc = raydium_read.strategy.pool.is_pc;
                                        let amount_out = raydium_read.strategy.pool.swap(buy.buy_amount, !is_pc).unwrap();
                                                
                                        let swap_ix = raydium_read.strategy.pool.swap_ixes(
                                            &payer.pubkey(), 
                                            &raydium_read.token_ata, 
                                            &raydium_read.wsol_ata, 
                                            buy.buy_amount,
                                            amount_out, 
                                            !is_pc
                                        ).unwrap();
        
                                        swap_ixes.push(swap_ix);
                                    }

                                },
                                TradeType::Pumpfun => {
                                    if let Some(pumpfun_token) = snipes_read.pumpfun.get(&buy.token) {
                                        let pumpfun_read = pumpfun_token.read().await;

                                        let amount_out = pumpfun_read.strategy.pool.get_buy_price(buy.buy_amount).unwrap();
                                        let amount_with_slippage = pumpfun_read.strategy.pool.amount_with_slippage(amount_out as u64, false).unwrap();

                                        let buy_ix = pumpfun_buy_ix(
                                            amount_with_slippage, 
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
                                TradeType::PumpSwap => {
                                    if let Some(pumpswap_token) = snipes_read.pumpswap.get(&buy.token) {
                                        let pumpswap_read = pumpswap_token.read().await;

                                        let amount_out = pumpswap_read.strategy.pool.swap(buy.buy_amount, pumpswap_read.strategy.pool.is_base);
                                        let amount_with_slippage = pumpswap_read.strategy.pool.amount_with_slippage(amount_out, false).unwrap();

                                        let (base_token_account, quote_token_account) = if pumpswap_read.strategy.pool.is_base {
                                            (pumpswap_read.token_ata, pumpswap_read.wsol_ata)
                                        } else {
                                            (pumpswap_read.wsol_ata, pumpswap_read.token_ata)
                                        };

                                        let buy_ix = pumpswap_buy_ix(
                                            amount_with_slippage, 
                                            buy.buy_amount, 
                                            pumpswap_read.strategy.pool.pool_address,
                                            payer.pubkey(),
                                            pumpswap_read.strategy.pool.base_mint,
                                            pumpswap_read.strategy.pool.quote_mint,
                                            base_token_account, 
                                            quote_token_account,
                                            pumpswap_read.strategy.pool.pool_base_token_account,
                                            pumpswap_read.strategy.pool.pool_quote_token_account,
                                            pumpswap_read.base_token_program,
                                            pumpswap_read.quote_token_program,
                                        ).unwrap();

                                        swap_ixes.push(buy_ix);

                                    }                                    
                                    
                                }, 
                                TradeType::LaunchLab => {
                                     if let Some(launchlab_token) = snipes_read.launchlab.get(&buy.token) { 
                                        let launchlab_read = launchlab_token.read().await;

                                        let amount_out = launchlab_read.strategy.pool.swap(buy.buy_amount, launchlab_read.strategy.pool.is_base);
                                        let amount_with_slippage = launchlab_read.strategy.pool.amount_with_slippage(amount_out, false).unwrap();

                                        let (base_token_account, quote_token_account) = if launchlab_read.strategy.pool.is_base {
                                            (launchlab_read.token_ata, launchlab_read.wsol_ata)
                                        } else {
                                            (launchlab_read.wsol_ata, launchlab_read.token_ata)
                                        };

                                        let buy_ix = launchlab_buy_exact_in_ix(
                                            buy.buy_amount, 
                                            amount_with_slippage,
                                            0, 
                                            payer.pubkey(),
                                            launchlab_read.strategy.pool.authority,
                                            launchlab_read.strategy.pool.platform_config,
                                            launchlab_read.strategy.pool.pool_address,
                                            launchlab_read.strategy.pool.base_mint,
                                            launchlab_read.strategy.pool.quote_mint,
                                            base_token_account, 
                                            quote_token_account,
                                            launchlab_read.strategy.pool.base_vault,
                                            launchlab_read.strategy.pool.quote_vault,
                                            launchlab_read.strategy.pool.base_token_program,
                                            launchlab_read.strategy.pool.quote_token_program,
                                        ).unwrap();

                                        swap_ixes.push(buy_ix);
                                     }
                                }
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