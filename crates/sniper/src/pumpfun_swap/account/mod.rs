mod pool;


use carbon_core::deserialize::CarbonDeserialize;
use solana_sdk::account::Account;

use super::PUMPSWAP_PROGRAM_ID;

pub enum PumpSwapAccount {
    // GlobalConfig(global_config::GlobalConfig),
    Pool(pool::Pool),
}

pub fn decode_pumpswap_account(
    account: &Account,
) -> Option<PumpSwapAccount> {
    if !account.owner.eq(&PUMPSWAP_PROGRAM_ID) {
        return None;
    }

        // if let Some(decoded_account) =
        //     global_config::GlobalConfig::deserialize(account.data.as_slice())
        // {
        //     return Some(carbon_core::account::DecodedAccount {
        //         lamports: account.lamports,
        //         data: PumpSwapAccount::GlobalConfig(decoded_account),
        //         owner: account.owner,
        //         executable: account.executable,
        //         rent_epoch: account.rent_epoch,
        //     });
        // }

    if let Some(decoded_account) = pool::Pool::deserialize(account.data.as_slice()) {            
        return Some(PumpSwapAccount::Pool(decoded_account));
    }

    None
}
