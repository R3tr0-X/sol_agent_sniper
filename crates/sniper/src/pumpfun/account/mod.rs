pub mod bonding_curve;
use solana_sdk::account::Account;
use crate::pumpfun::constant::PUMPFUN_PROGRAM;



use carbon_core::deserialize::CarbonDeserialize;


pub enum PumpfunAccount {
    BondingCurve(bonding_curve::BondingCurve),
}


pub fn decode_pumpfun_account(
    account: &Account,
) -> Option<PumpfunAccount> {
    if !account.owner.eq(&PUMPFUN_PROGRAM) {
        return None;
    }

    if let Some(decoded_account) =
        bonding_curve::BondingCurve::deserialize(account.data.as_slice())
    {
        return Some(PumpfunAccount::BondingCurve(decoded_account))
            
    }

    None
}
