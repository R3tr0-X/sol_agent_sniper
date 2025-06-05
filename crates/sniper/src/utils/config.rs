use std::collections::HashMap;
use eyre::Result;
use serde::{Deserialize, Serialize};
use std::fs;




#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct RpcConfig {
    pub url: String
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct GeyserConfig {
    pub url: String,
    pub x_token: Option<String>,

}


#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct SnipeSetting {
    pub tip: f64,
    pub buy_amount: f64,
}


#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ApeWallet {
    pub pk: String
}



#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    //pub influxdb: Option<InfluxDbConfig>,
    pub rpc_config: RpcConfig,
    pub ws_config: RpcConfig,
    pub geyser_config: GeyserConfig,
    pub ape_wallet: ApeWallet,
    pub jito_endpoints: HashMap<String, String>,
    pub temporal_endpoints: HashMap<String, String>,
    pub oslot_endpoints: HashMap<String, String>,
    pub snipe_setting: SnipeSetting
    
}

impl Config {
    pub fn load_from_file(file_name: String) -> Result<Config> {
        let contents = fs::read_to_string(file_name)?;
        let config: Config = toml::from_str(&contents)?;
        Ok(config)
    }
}


