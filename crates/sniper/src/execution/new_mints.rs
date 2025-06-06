use carbon_core::deserialize::ArrangeAccounts;
use solana_client::nonblocking::rpc_client::RpcClient;
use tokio::sync::RwLock;
use tokio::task::JoinHandle;
use std::sync::Arc;
use dashmap::DashMap;

use solana_sdk::{program_pack::Pack, pubkey::Pubkey};
use crate::{
    decode_pumpfun_account, launch_lab::{
        decode_launchlab_account, decode_launchlab_instructions, 
        initialize::Initialize, 
        InitializeInstructionAccounts, 
        LaunchLabPool, RaydiumLaunchpadAccount, RaydiumLaunchpadInstruction
    }, pumpfun_swap::{
        create_pool::{CreatePool, CreatePoolInstructionAccounts}, create_pool_event::CreatePoolEvent, decode_pumpswap_account, decode_pumpswap_instruction, PumpSwapAccount, PumpSwapInstruction, PumpSwapPool
    }, utils::{
        AccountMap, BlockTxLogs, Broadcaster, BuyInfo, LaunchLabPosition, LaunchLabPositionProtector, LaunchLabToken, PumpFunSnipe, PumpSwapPosition, PumpSwapPositionProtector, PumpSwapSnipe, PumpfunPosition, PumpfunPositionProtector, RaydiumNewToken, RaydiumV4Position, RaydiumV4PositionProtector, Snipes, TradeType
    }, CreateInstructionAccounts, WSOL
};
use arraydeque::ArrayDeque;

use raydium::{decode_raydiumv4_account, decode_raydiumv4_instruction, get_keys_for_market, get_queue_data, 
    Initialize2, Initialize2InstructionAccounts, 
    RaydiumAmmV4Account, RaydiumAmmV4Instruction, RaydiumV4Pool, SOLC_MINT};
use crate::pumpfun::{decode_pumpfun_instruction, PumpfunInstruction, LAMPORTS_PER_SOL, Create, LiquidityPool};
use super::SniperConfig;

pub async fn new_mints_worker(
    rpc_client: Arc<RpcClient>,
    config: Arc<SniperConfig>,
    account_map: Arc<AccountMap>,
    snipes: Arc<RwLock<Snipes>>,
    instruction_channel: Broadcaster<BlockTxLogs>,
    buy_info: Broadcaster<Vec<BuyInfo>>,   
    token_map: Arc<DashMap<Pubkey, (Pubkey, u64)>>
) -> anyhow::Result<()>
{

    let mut instruction_rx = instruction_channel.subscribe().await;


    let mut handler: ArrayDeque<JoinHandle<anyhow::Result<()>>, 20, arraydeque::Saturating>  = ArrayDeque::new();
    
    let pumpswap_event_cache = Arc::new(DashMap::with_capacity(4));  

    loop {
        tokio::select! {
            msg = instruction_rx.recv() => {
                let instructions = msg;               

                
                match instructions {
                    Ok(instructions) => {
                        
                        let instructions = instructions.txns;

                        let mut buys = Vec::new();
                        let mut count = 0;
                        for instruction in instructions.into_iter() {
                            if let Some(launchlab_ix) = decode_launchlab_instructions(&instruction) {
                                match launchlab_ix.data {
                                    RaydiumLaunchpadInstruction::Initialize(initialize) => {
                                        let accounts_meta = launchlab_ix.accounts;
                                        let addrs = Initialize::arrange_accounts(&accounts_meta).unwrap();

                                        log::info!("New LaunchLab Initialize 🔥 --> Pool: {:?} ", &addrs.pool_state);
                                        

                                        let mut launchlab_token = LaunchLabToken::default();

                                        if &addrs.base_mint == &WSOL {
                                            launchlab_token.mint = addrs.base_mint;

                                            launchlab_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.base_mint);
                                            launchlab_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.quote_mint);

                                        } else {
                                            launchlab_token.mint = addrs.base_mint;

                                            launchlab_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.quote_mint);
                                            launchlab_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.base_mint);
                                        }

                                        token_map.insert(launchlab_token.token_ata, (launchlab_token.mint, 0));

                                        let buy_info = BuyInfo {
                                            buy_amount: config.buy_amount,
                                            trade_type: TradeType::LaunchLab,
                                            token: launchlab_token.mint
                                        };
                                                                    
                                        log::info!("🔥 New LaunchLab Token: {}", launchlab_token.mint);
                                        buys.push(buy_info);


                                        let _ = handler.push_back(
                                            tokio::spawn(handle_launchlab(
                                                account_map.clone(),
                                                snipes.clone(), 
                                                launchlab_token, 
                                                addrs,
                                                initialize,
                                                config.buy_amount
                                            ))
                                        );
                                    }
                                    // RaydiumLaunchpadInstruction::PoolCreateEvent(create_event) => {
                                    //     launchlab_event_cache.insert(create_event.pool_state, create_event);
                                    // }
                                    _=> {}
                                }
                            }


                            if let Some(raydium_ix) = decode_raydiumv4_instruction(&instruction) {
                                match raydium_ix.data {
                                    RaydiumAmmV4Instruction::Initialize2(_initialize2) => {

                                        let accounts_meta = raydium_ix.accounts;
                                        let addrs = Initialize2::arrange_accounts(&accounts_meta).unwrap();
                                        log::info!("RaydiumV4 Initialize2 🔥 --> Pool: {:?}" , &addrs.amm);
                                        

                                        let mut raydium_token = RaydiumNewToken::default();
                                        let is_pc;

                                        if &addrs.pc_mint == &SOLC_MINT {
                                            raydium_token.mint = addrs.coin_mint;

                                            raydium_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.coin_mint);
                                            raydium_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.pc_mint);
                                            is_pc = false;
                                        } else {
                                            raydium_token.mint = addrs.pc_mint;

                                            raydium_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.pc_mint);
                                            raydium_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.coin_mint);
                                            is_pc = true;
                                        }


                                        let buy_info = BuyInfo {
                                            buy_amount: config.buy_amount,
                                            trade_type: TradeType::Raydium,
                                            token: raydium_token.mint
                                        };
                                        log::info!("🔥 New Raydium Token: {}", raydium_token.mint);
                                        buys.push(buy_info);

                                      
                                        let _ = handler.push_back(
                                            tokio::spawn(handle_raydium(
                                                rpc_client.clone(), 
                                                account_map.clone(),
                                                snipes.clone(), 
                                                raydium_token, 
                                                addrs, 
                                                is_pc, 
                                                config.buy_amount
                                            ))
                                        );
                              
                                    },
                                    _=> {}
                                }


                            } 

                            if let Some(pumpfun_swap_ix) = decode_pumpswap_instruction(&instruction) {
                              match pumpfun_swap_ix.data {
                                 PumpSwapInstruction::CreatePool(_create_pool) => {

                                    let accounts_meta = pumpfun_swap_ix.accounts;
                                    let addrs = CreatePool::arrange_accounts(&accounts_meta).unwrap();
                                    log::info!("New PumpSwap Create 🔥 --> Pool: {:?}", addrs.pool);                                  
                                  
                                    let mut pumpswap_token = PumpSwapSnipe::default();                                   

                                    if addrs.base_mint == SOLC_MINT {
                                        pumpswap_token.strategy.pool.is_base = true;
                                        pumpswap_token.mint = addrs.quote_mint;                
                                        pumpswap_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.quote_mint);
                                        pumpswap_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.base_mint);
                                    } else {
                                        pumpswap_token.mint = addrs.quote_mint;                
                                        pumpswap_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.base_mint);
                                        pumpswap_token.wsol_ata = spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.quote_mint);
                                    }

                                    token_map.insert(pumpswap_token.token_ata, (pumpswap_token.mint, 0));

                                    let buy_info = BuyInfo {
                                        buy_amount: config.buy_amount,
                                        trade_type: TradeType::PumpSwap,
                                        token: pumpswap_token.mint
                                    };
                                    log::info!("🔥 New PumpSwapToken: {}", pumpswap_token.mint);
                                    buys.push(buy_info);


                                    let _ = handler.push_back(
                                        tokio::spawn(handle_pumpswap(
                                            account_map.clone(),
                                            snipes.clone(), 
                                            pumpswap_token, 
                                            addrs, 
                                            config.buy_amount,
                                            pumpswap_event_cache.clone()
                                        ))
                                    );    

                                 },
                                 PumpSwapInstruction::CreatePoolEvent(event) => {
                                    pumpswap_event_cache.insert(event.pool, event);
                                 },
                                 _=> {}
                                
                              }
                           }

                           if let Some(pumpfun_ix) = decode_pumpfun_instruction(&instruction)  {
                                match pumpfun_ix.data {
                                    PumpfunInstruction::Create(_create) => {
                                        
                                        let accounts_meta = pumpfun_ix.accounts;
                                        let addrs = Create::arrange_accounts(&accounts_meta).unwrap();

                                        log::info!("New Pumpfun Create 🔥 --> Bonding Curve: {:?} \n
                                        🔥 New Pumpfun Token: {}", &addrs.bonding_curve, &addrs.mint);

                                        let mut pumpfun_token = PumpFunSnipe::default();
                                        pumpfun_token.mint = addrs.mint;
                                        pumpfun_token.token_ata =  spl_associated_token_account::get_associated_token_address(&config.ape_address, &addrs.mint);
                                        pumpfun_token.bonding_curve = addrs.bonding_curve;
                                        pumpfun_token.associated_bonding_curve = addrs.associated_bonding_curve;

                                        token_map.insert(pumpfun_token.token_ata, (addrs.mint, 0));
 
                                        let buy_info = BuyInfo {
                                            buy_amount: config.buy_amount,
                                            trade_type: TradeType::Pumpfun,
                                            token: pumpfun_token.mint
                                        };
                                        buys.push(buy_info);

                                        let _ = handler.push_back(
                                            tokio::spawn(handle_pumpfun(
                                                account_map.clone(),
                                                snipes.clone(), 
                                                pumpfun_token, 
                                                addrs, 
                                                config.buy_amount
                                            ))
                                        );      
                        
                                    },
                                    _=> { 
                                    }
                                }

                            }                           
                            
                          count += 1;
                        }

                        log::debug!("Instruction Processed: {:?}", &count);

                        if !buys.is_empty(){
                            if let Err(e) = buy_info.send(buys).await {
                                log::error!("Error Buy Info Broacaster => Buy Worker: {:?}", e);
                            }

                        }                       

                    },
                    Err(e) => {
                        log::debug!("Error Instruction Starvation New Mint Worker: {:?}", e);
                    },
                }

                if handler.len() >= 5 {
                    for _x in 0..handler.len() {
                        while let Some(handle) = handler.pop_front() {
                            let _ = handle.await;
                        }
                    }
                }

            }
        }
    }

    #[allow(unreachable_code)]
    Ok(())

}



pub async fn handle_raydium(
    rpc_client: Arc<RpcClient>,
    account_map: Arc<AccountMap>,
    snipes: Arc<RwLock<Snipes>>,
    mut raydium_token: RaydiumNewToken,
    addrs: Initialize2InstructionAccounts,
    is_pc: bool,
    buy_amount: u64,

) -> anyhow::Result<()> {

    let pool_account = account_map.cache_get(&addrs.amm).expect("error getting pool state");
    let open_order_account = account_map.cache_get(&addrs.amm_open_orders).expect("error geting open order state");
    let market_account = account_map.cache_get(&addrs.serum_market).expect("eror getting market state");
    
    let mut snipe_write = snipes.write().await;

          
    let mut pool = RaydiumV4Pool::default();
    pool.pool_addr = addrs.amm;
    pool.is_pc = is_pc;

    if let Some(launchlab_token) = snipe_write.launchlab.remove(&raydium_token.mint) {
        if let Some(decoded_account) = decode_raydiumv4_account(&pool_account) {
            match decoded_account {
                RaydiumAmmV4Account::AmmInfo(pool_state) => {    

                    let launchlab_lock = launchlab_token.write().await;

                    let pc_data = account_map.cache_get(&pool_state.pc_vault).expect("error pd data");
                    let coin_data  = account_map.cache_get(&pool_state.coin_vault).expect("error coin data");

                    let (mut market_pubkeys, open_orders, event_queue_addr) = get_keys_for_market(
                        rpc_client.as_ref(),
                        &pool_state.market,
                        &pool_state.open_orders,
                        Some(&open_order_account),
                        Some(&market_account)
                    ).await.unwrap();

                    let event_queue_account = account_map.cache_get(&market_pubkeys.event_q).expect("error geting queue states");

                    get_queue_data(
                        rpc_client.as_ref(), 
                        &mut market_pubkeys, 
                        event_queue_addr, 
                        open_orders, 
                        &pool_state.open_orders,
                        Some(&event_queue_account)
                    ).await.unwrap();  

                    pool.pc_mint_amount = spl_token::state::Account::unpack(&pc_data.data)?.amount;
                    pool.coin_mint_amount = spl_token::state::Account::unpack(&coin_data.data)?.amount;
                    pool.update(pool_state, market_pubkeys);

                    let entry_price = pool.get_price(pool.is_pc).unwrap();                                                       

                    let mut position = RaydiumV4Position::default();
                    position.size =   launchlab_lock.strategy.position.size;
                    position.token_held = launchlab_lock.strategy.position.token_held;
                    position.entry_price = entry_price as f64;

                    let strategy = RaydiumV4PositionProtector::new(
                        pool, 
                        position, 
                        0.6, 
                        0.2, 
                        0.8
                    );

                    raydium_token.strategy = strategy;
                    raydium_token.token_ata = launchlab_lock.token_ata;
                    raydium_token.wsol_ata = launchlab_lock.wsol_ata;


                    snipe_write.raydium.insert(raydium_token.mint, raydium_token.into());
                    log::info!("Added Raydium Pool ✅ : {}", addrs.amm);
                    drop(snipe_write);

                    
                }
                _=> {}
            }
        }
        
    } else {
        if let Some(decoded_account) = decode_raydiumv4_account(&pool_account) {
            match decoded_account {
                RaydiumAmmV4Account::AmmInfo(pool_state) => {                
                    let pc_data = account_map.cache_get(&pool_state.pc_vault).expect("error pd data");
                    let coin_data  = account_map.cache_get(&pool_state.coin_vault).expect("error coin data");

                    let (mut market_pubkeys, open_orders, event_queue_addr) = get_keys_for_market(
                        rpc_client.as_ref(),
                        &pool_state.market,
                        &pool_state.open_orders,
                        Some(&open_order_account),
                        Some(&market_account)
                    ).await.unwrap();

                    let event_queue_account = account_map.cache_get(&market_pubkeys.event_q).expect("error geting queue states");

                    get_queue_data(
                        rpc_client.as_ref(), 
                        &mut market_pubkeys, 
                        event_queue_addr, 
                        open_orders, 
                        &pool_state.open_orders,
                        Some(&event_queue_account)
                    ).await.unwrap();  

                    pool.pc_mint_amount = spl_token::state::Account::unpack(&pc_data.data)?.amount;
                    pool.coin_mint_amount = spl_token::state::Account::unpack(&coin_data.data)?.amount;
                    pool.update(pool_state, market_pubkeys);

                    let token_out = pool.swap(buy_amount, pool.is_pc).unwrap();
                    let entry_price = pool.get_price(pool.is_pc).unwrap();                                                       

                    let mut position = RaydiumV4Position::default();
                    position.size =   buy_amount as f64 / LAMPORTS_PER_SOL as f64;
                    position.token_held = token_out as f64;
                    position.entry_price = entry_price as f64;

                    let strategy = RaydiumV4PositionProtector::new(
                        pool, 
                        position, 
                        0.6, 
                        0.2, 
                        0.8
                    );

                    raydium_token.strategy = strategy;


                    snipe_write.raydium.insert(raydium_token.mint, raydium_token.into());
                    log::info!("Added Raydium Pool ✅ : {}", addrs.amm);
                    drop(snipe_write);

                    
                }
                _=> {}
            }
        }
    }
        

    Ok(())
}



pub async fn handle_pumpfun(
    account_map: Arc<AccountMap>,
    snipes: Arc<RwLock<Snipes>>,
    mut pumpfun_token: PumpFunSnipe,
    addrs: CreateInstructionAccounts,
    buy_amount: u64
) -> anyhow::Result<()> {

    let bonding_curve_account = account_map.cache_get(&addrs.bonding_curve).expect("error getting pool state");
    let mut snipe_write = snipes.write().await;
    if !snipe_write.pumpfun.contains_key(&pumpfun_token.mint) {        
        if let Some(decoded_account) = decode_pumpfun_account(&bonding_curve_account) { 
            match decoded_account {
                crate::PumpfunAccount::BondingCurve(bonding_curve) => {

                    let mut pool = LiquidityPool::new();
                    pool.virtual_sol_reserve = bonding_curve.virtual_sol_reserves;
                    pool.virtual_token_reserve = bonding_curve.virtual_token_reserves;
                    pool.sol_reserve = bonding_curve.real_sol_reserves;
                    pool.token_reserve = bonding_curve.real_token_reserves;

                    let token_out = pool.get_buy_price(buy_amount).unwrap();
                    let entry_price = pool.get_sell_price(1).unwrap(); 
    
                    let mut position = PumpfunPosition::default();
                    position.size =   buy_amount as f64 / LAMPORTS_PER_SOL as f64;
                    position.token_held = token_out as f64;
                    position.entry_price = entry_price as f64;
                    
                    let strategy = PumpfunPositionProtector::new(
                        pool,
                        position,
                        0.6, 
                    0.2, 
                    0.8
                    );                
                    
                    pumpfun_token.strategy = strategy;

                    // Insert New Pumpfun Token //
                    snipe_write.pumpfun.insert(pumpfun_token.mint, pumpfun_token.into()).unwrap();
                    log::info!("Added Pumpfun Bonding Curve ✅ : {}", addrs.bonding_curve);
                },
            }
        }
        
    }

    Ok(())

}



pub async fn handle_pumpswap(
    account_map: Arc<AccountMap>,
    snipes: Arc<RwLock<Snipes>>,
    mut pumpswap_token: PumpSwapSnipe,
    addrs: CreatePoolInstructionAccounts,
    buy_amount: u64,
    event_cache: Arc<DashMap<Pubkey, CreatePoolEvent>>,
) -> anyhow::Result<()> {

    let pool_account = account_map.cache_get(&addrs.pool).expect("error getting pool state");

    let mut snipe_write = snipes.write().await;
    if let Some(pump_token) = snipe_write.pumpfun.remove(&pumpswap_token.mint) {        
        if let Some(decoded_account) = decode_pumpswap_account(&pool_account) { 
            match decoded_account {
                PumpSwapAccount::Pool(new_pool) => {
                    
                    let pump_lock = pump_token.write().await;

                    let mut pool = PumpSwapPool::default();
                    pool.pool_address = addrs.pool;
                    pool.base_mint = new_pool.base_mint;
                    pool.quote_mint = new_pool.quote_mint;
                    pool.lp_supply = new_pool.lp_supply;
                    pool.lp_mint = new_pool.lp_mint;
                    pool.lp_fee_basis_points = 25;
                    pool.pool_base_token_account = new_pool.pool_base_token_account;
                    pool.pool_quote_token_account = new_pool.pool_quote_token_account;


                  
                    // Todo Entry price and the rest
                    let mut position = PumpSwapPosition::default();
                    position.size =  pump_lock.strategy.position.size;
                    position.token_held =  pump_lock.strategy.position.token_held;
                    position.entry_price = pool.swap(1, !pumpswap_token.strategy.pool.is_base) as f64;

                    let strategy = PumpSwapPositionProtector::new(
                        pool, 
                        position, 
                        0.6, 
                        0.2, 
                        0.8
                    );
                
                    pumpswap_token.strategy = strategy;    
    
                    // Insert New Pumpfun Token //
                    snipe_write.pumpswap_mint_token.insert(addrs.pool, pumpswap_token.mint).unwrap();
                    snipe_write.pumpswap.insert(pumpswap_token.mint, pumpswap_token.into()).unwrap();
                    log::info!("Added PumpSwap Pool ✅ : {}", addrs.pool);
                },
            }
        }
    } else {
        if let Some(decoded_account) = decode_pumpswap_account(&pool_account) { 
            match decoded_account {
                PumpSwapAccount::Pool(new_pool) => {

                    let mut pool = PumpSwapPool::default();
                    pool.pool_address = addrs.pool;
                    pool.base_mint = new_pool.base_mint;
                    pool.quote_mint = new_pool.quote_mint;
                    pool.lp_supply = new_pool.lp_supply;
                    pool.lp_mint = new_pool.lp_mint;
                    pool.lp_fee_basis_points = 2;
                    pool.pool_base_token_account = new_pool.pool_base_token_account;
                    pool.pool_quote_token_account = new_pool.pool_quote_token_account;

                    let mut count  = 0;
                    loop {
                        if let Some((_pool_addr, create_event)) = event_cache.remove(&addrs.pool) {
                           pool.pool_base_reserves = create_event.pool_base_amount;
                           pool.pool_quote_reserves = create_event.pool_quote_amount;

                           break;
                        }

                        count += 1;
                        if count <= 2000 {
                            break
                        }
                    }
                
                    // Todo Entry price and the rest7
                    let mut position = PumpSwapPosition::default();
                    position.size =   buy_amount as f64 / LAMPORTS_PER_SOL as f64;
                    position.entry_price = pool.swap(1, !pumpswap_token.strategy.pool.is_base) as f64;
                    position.token_held = pool.swap(buy_amount, pumpswap_token.strategy.pool.is_base) as f64;

                    let strategy = PumpSwapPositionProtector::new(
                        pool, 
                        position, 
                        0.6, 
                        0.2, 
                        0.8
                    );
                
                    pumpswap_token.strategy = strategy;  
                    pumpswap_token.base_token_program = addrs.base_token_program;
                    pumpswap_token.base_token_program = addrs.quote_token_program;
                      
    
                    // Insert New Pumpfun Token //
                    snipe_write.pumpswap_mint_token.insert(addrs.pool, pumpswap_token.mint).unwrap();
                    snipe_write.pumpswap.insert(pumpswap_token.mint, pumpswap_token.into()).unwrap();
                    log::info!("Added PumpSwap Pool ✅ : {}", addrs.pool);
                },
            }
        }               
    }

    drop(snipe_write);

    Ok(())

}




pub async fn handle_launchlab(
    account_map: Arc<AccountMap>,
    snipes: Arc<RwLock<Snipes>>,
    mut launchlab_token: LaunchLabToken,
    addrs: InitializeInstructionAccounts,
    initialize: Initialize,
    buy_amount: u64,
) -> anyhow::Result<()> {

    let pool_account = account_map.cache_get(&addrs.pool_state).expect("error getting pool state");    
    let mut snipe_write = snipes.write().await;

    if let Some(decoded_account) = decode_launchlab_account(&pool_account) {
        match decoded_account {
            RaydiumLaunchpadAccount::PoolState(pool_state) => {                
                
                let mut pool = LaunchLabPool::default();

                 if pool_state.quote_mint == WSOL {
                    launchlab_token.mint = pool_state.base_mint;
                    pool.is_base = true
                } else {
                    launchlab_token.mint = pool_state.base_mint;
                    pool.is_base = false
                }

                pool.pool_address = addrs.pool_state;
                pool.base_mint = addrs.base_mint;
                pool.quote_mint = addrs.quote_mint;
                pool.base_vault = addrs.base_vault;
                pool.quote_vault = addrs.quote_vault;
                pool.base_token_program = addrs.base_token_program;
                pool.quote_token_program = addrs.quote_token_program;
                pool.authority = addrs.authority;
                pool.platform_config = addrs.platform_config;


                pool.base_decimals = pool.base_decimals;
                pool.quote_decimals = pool.quote_decimals;
                pool.virtual_base = pool_state.virtual_base;
                pool.virtual_quote = pool_state.virtual_quote;
                pool.real_base = pool_state.real_base;
                pool.real_quote = pool_state.real_quote;               
                pool.curve_params = initialize.curve_param;

                let token_out = pool.swap(buy_amount, pool.is_base) as f64;
                //let entry_price = pool.get_price(pool.is_pc).unwrap();                                                       

                let mut position = LaunchLabPosition::default();
                position.size =   buy_amount as f64 / LAMPORTS_PER_SOL as f64;
                position.token_held = token_out as f64;
                position.entry_price = pool.swap(1, !pool.is_base) as f64;

                let strategy = LaunchLabPositionProtector::new(
                    pool, 
                    position, 
                    0.6, 
                    0.2, 
                    0.8
                );

                launchlab_token.strategy = strategy;

                snipe_write.launchlab_mint_pool.insert(launchlab_token.strategy.pool.pool_address, launchlab_token.mint);
                snipe_write.launchlab.insert(launchlab_token.mint, launchlab_token.into());
                log::info!("Added LaunchLab Pool 🔥: {}", addrs.pool_state);
                drop(snipe_write);

                   
                }
                #[allow(unreachable_patterns)]
                _=> {}
            }
        

    }

    Ok(())
}