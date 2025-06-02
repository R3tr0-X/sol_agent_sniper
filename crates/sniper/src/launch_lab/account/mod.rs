use carbon_core::deserialize::CarbonDeserialize;
pub use pool_state::PoolState;
use solana_sdk::account::Account;

use super::LAUNCHLAB_PROGRAM_ID;

mod pool_state;


pub enum RaydiumLaunchpadAccount {
    PoolState(PoolState),
}



fn decode_raydium_launchlab_account(
    account: &Account,
) -> Option<RaydiumLaunchpadAccount> {
        if !account.owner.eq(&LAUNCHLAB_PROGRAM_ID) {
            return None;
        }
 
    if let Some(decoded_account) = pool_state::PoolState::deserialize(account.data.as_slice()) {
        return Some(RaydiumLaunchpadAccount::PoolState(decoded_account));
    }

    None
}