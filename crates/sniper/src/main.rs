use jito::get_searcher_client;
use jito_protos::searcher::GetTipAccountsRequest;
use sol_agent_sniper::{
  embed, Config,
  SniperConfig, Executor, 
  RequestWithFilters,
  auth_keypair,
  LAMPORTS_PER_SOL,
  PUMPFUN_PROGRAM
};
use tokio::sync::Mutex;
use raydium::{AMM_PROGRAM, MARKET_PROGRAM};
use log::{LevelFilter, info};
use fern::colors::{Color, ColoredLevelConfig};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{signature::Keypair, signer::Signer};
use std::{collections::HashMap, sync::Arc};
use spl_token;



#[tokio::main(flavor = "multi_thread", worker_threads = 16)]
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
    .level(log::LevelFilter::Debug)
    .level_for("sol-agent-sniper::execution::geyser_stream::block_stream", LevelFilter::Debug)
    .level_for("sol-agent-sniper::Executor", LevelFilter::Debug)
    .level_for("jito::get_searcher_client", LevelFilter::Debug)
    .apply()?;


    embed();

    let _ = rustls::crypto::ring::default_provider().install_default().expect("Failed to install rustls crypto provider");

    let config = Config::load_from_file("./config.toml".to_string())
        .expect("error parsing config file");

    
    let signer = Arc::new(Keypair::from_base58_string(&config.ape_wallet.pk));
    let rpc_client = Arc::new(RpcClient::new(config.rpc_config.url));

    log::info!("Signer Address: {:?}", signer.pubkey());

    let buy_amount = LAMPORTS_PER_SOL as f64 / config.snipe_setting.buy_amount;
    let tip = LAMPORTS_PER_SOL as f64 / config.snipe_setting.tip;
    let sniper_config = Arc::new(SniperConfig{ buy_amount: buy_amount as u64, tip: tip as u64, ape_address: signer.pubkey()});
    let auth_key = Arc::new(auth_keypair());

    log::info!("Creating Geysers Requests");
    // subscribe request 
    let subscribe_request = RequestWithFilters::new()
        .add_account_owner(PUMPFUN_PROGRAM.to_string()) 
        .add_account_owner(AMM_PROGRAM.to_string())
        .add_account_owner(MARKET_PROGRAM.to_string())
        .add_account_owner(spl_token::id().to_string())
        .subscribe_request().unwrap();

    log::info!("creating jito clients");
    // Jito Clients 
    let mut jito_clients = HashMap::new();
    for (region, endpoint) in config.jito_endpoints {
        match get_searcher_client(endpoint.as_str(), &auth_key).await {
            Ok(mut client) => {
                // let tip_accounts = client.get_tip_accounts(GetTipAccountsRequest{}).await.unwrap();

                // let account = tip_accounts.into_inner().accounts;
                // info!("tip accounts :{:?}", &account);
            
                jito_clients.insert(region, Arc::new(Mutex::new(client)));
            }
            Err(e) => {
                panic!("Error Connecting Jito Client: {:?}", e);
            }
        }
    }

    log::info!("creating temporal clients");
    // Temporal Clients 
    let mut temporal_clients = HashMap::new();
    for (region, endpoint) in config.temporal_endpoints {
        temporal_clients.insert(region, Arc::new(RpcClient::new(endpoint)));
    }
    
    

    info!("Starting Sniper Executor");
   
   let mut executor = Executor::new(signer.clone(), rpc_client.clone(), sniper_config.clone());


   executor.connect_geyser_stream(config.geyser_config.url, config.geyser_config.x_token, Some(subscribe_request))
        .start_new_mint_worker()
        .start_buy_sell_workers()
        .start_update_worker()
        .start_jito_broadcast_worker(jito_clients)
        .start_temporal_broadcast_worker(temporal_clients);    



    Ok(())
}