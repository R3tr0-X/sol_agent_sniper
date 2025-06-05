use jito::get_searcher_client;
use sol_agent_sniper::{
  embed, Config,
  SniperConfig, Executor, 
  RequestWithFilters,
  auth_keypair,
  LAUNCHLAB_PROGRAM_ID,
  LAMPORTS_PER_SOL,
  PUMPFUN_PROGRAM
};
use tokio::sync::Mutex;
use raydium::{AMM_PROGRAM, MARKET_PROGRAM};
use log::{LevelFilter, info, error};
use fern::colors::{Color, ColoredLevelConfig};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{signature::Keypair, signer::Signer};
use std::{collections::HashMap, sync::Arc};
use spl_token;



#[tokio::main]
async fn main() -> eyre::Result<()> {

   

    let colors = ColoredLevelConfig {
        trace: Color::Cyan,
        debug: Color::Magenta,
        info: Color::Green,
        warn: Color::Red,
        error: Color::BrightRed,
        ..ColoredLevelConfig::new()
    };

    fern::Dispatch::new()
        .format(move |out, message, record| {
            out.finish(format_args!(
                "[{}][{}][{}] {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                colors.color(record.level()),
                record.target(),
                message
            ))
        })
    .chain(std::io::stdout())
    .level(log::LevelFilter::Info)
    .level_for("sol-agent-sniper::execution::geyser_stream::block_stream", LevelFilter::Info)
    .level_for("sol-agent-sniper::execution::new_mints::new_mints_worker", LevelFilter::Info)
    .level_for("sol-agent-sniper::broadcast::jito", LevelFilter::Info)
    .level_for("sol-agent-sniper::broadcast::temporal", LevelFilter::Info)
    .apply()?;


    embed();

    let _ = rustls::crypto::ring::default_provider().install_default().expect("Failed to install rustls crypto provider");

    let config = Config::load_from_file("./config.toml".to_string())
        .expect("error parsing config file");

    
    let signer = Arc::new(Keypair::from_base58_string(&config.ape_wallet.pk));
    let rpc_client = Arc::new(RpcClient::new(config.rpc_config.url));
    // let sub_client = Arc::new(PubsubClient::new(&config.ws_config.url).await.unwrap());

    log::info!("Signer Address: {:?}", signer.pubkey());

    let buy_amount = LAMPORTS_PER_SOL as f64 * config.snipe_setting.buy_amount;
    let tip = LAMPORTS_PER_SOL as f64 * config.snipe_setting.tip;
    let sniper_config = Arc::new(SniperConfig{ buy_amount: buy_amount as u64, tip: tip as u64, ape_address: signer.pubkey()});
    let auth_key = Arc::new(auth_keypair());

    log::info!("Creating Geysers Requests");
    // subscribe request 
    let request_filter = RequestWithFilters::new()
        .set_filter_name(String::from("Progam_Stream"))        
        .add_account_owner(PUMPFUN_PROGRAM.to_string()) 
        .add_account_owner(AMM_PROGRAM.to_string())
        .add_account_owner(MARKET_PROGRAM.to_string())
        .add_account_owner(LAUNCHLAB_PROGRAM_ID.to_string())
        .add_account_owner(spl_token::id().to_string()).clone();

    let block_request = request_filter.subscribe_request().unwrap();
    let account_request = request_filter.account_subscribe_request().unwrap();
    let tx_request = request_filter.transaction_subscribe_request().unwrap();   

    log::info!("creating Jito clients");
    // Jito Clients 
    let mut jito_clients = HashMap::new();
    for (region, endpoint) in config.jito_endpoints {
        match get_searcher_client(endpoint.as_str(), &auth_key).await {
            Ok(client) => {
          
                jito_clients.insert(region, Arc::new(Mutex::new(client)));
            }
            Err(e) => {
                panic!("Error Connecting Jito Client: {:?}", e);
            }
        }
    }

    log::info!("creating Temporal clients");
    // Temporal Clients 
    let mut temporal_clients = HashMap::new();
    for (region, endpoint) in config.temporal_endpoints {
        temporal_clients.insert(region, Arc::new(RpcClient::new(endpoint)));
    }

     log::info!("creating 0slot clients");
    // Temporal Clients 
    let mut oslot_clients = HashMap::new();
    for (region, endpoint) in config.oslot_endpoints {
        oslot_clients.insert(region, Arc::new(RpcClient::new(endpoint)));
    }
    
    info!("Starting Sniper Executor");
   
   let mut executor = Executor::new(signer.clone(), rpc_client.clone(), sniper_config.clone());
   let mut worker_handles = Vec::new();

   executor.connect_geyser_block_stream(config.geyser_config.url.clone(), config.geyser_config.x_token.clone(), Some(block_request), &mut worker_handles)
        .start_geyser_tx_stream(config.geyser_config.url.clone(), config.geyser_config.x_token.clone(), Some(tx_request), &mut worker_handles)
        .start_geyser_account_stream(config.geyser_config.url.clone(), config.geyser_config.x_token.clone(), Some(account_request), &mut worker_handles)
        .start_new_mint_worker(&mut worker_handles)
        .start_buy_sell_workers(&mut worker_handles)
        .start_update_worker(&mut worker_handles)
        .start_token_balance_worker(&mut worker_handles)
        .start_jito_broadcast_worker(jito_clients, &mut worker_handles)
        .start_temporal_broadcast_worker(temporal_clients, &mut worker_handles) 
        .start_oslot_broadcast_worker(oslot_clients, &mut worker_handles);
        

      
    // Checking workers, logging if some close
    let _ = tokio::task::spawn(async move {
        while !worker_handles.is_empty() {
            let (result, _index, remaining_futures) = futures::future::select_all(worker_handles).await;
            match result {
                Ok(work_result) => match work_result {
                    Ok(s) => {
                        info!("ActorWorker {_index} finished : {:?}", s)
                    }
                    Err(e) => {
                        error!("ActorWorker {_index} error : {e}")
                    }
                },
                Err(e) => {
                    error!("ActorWorker join error {_index} : {e}")
                }
            }
            worker_handles = remaining_futures;
        }
    }).await; 



    Ok(())
}