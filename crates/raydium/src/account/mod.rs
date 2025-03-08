mod amm_info;
mod layout;


pub use amm_info::{AMM_INFO_SIZE, AmmInfo, Fees, FEES_SIZE};
pub use layout::{LIQUIDITY_STATE_LAYOUT_V4, program_address};

use solana_sdk::account::Account;

use carbon_core::deserialize::CarbonDeserialize;

pub enum RaydiumAmmV4Account {
    Fees(Fees),
    AmmInfo(AmmInfo),
}

pub fn decode_raydiumv4_account(
    account: &Account,
) -> Option<RaydiumAmmV4Account> {
        let data_size = account.data.len();

    match data_size {
        AMM_INFO_SIZE => {
            let decoded_account = amm_info::AmmInfo::deserialize(account.data.as_slice())?;
            Some(RaydiumAmmV4Account::AmmInfo(decoded_account))
        }
        FEES_SIZE => {
            let decoded_account = Fees::deserialize(account.data.as_slice())?;
            Some(RaydiumAmmV4Account::Fees(decoded_account))
        }
        _ => None,
    }
 }

