use carbon_core::{borsh, CarbonDeserialize};
use super::ceil_div_bn;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
pub struct FixedCurve {
    pub supply: u64,
    pub total_quote_fund_raising: u64,
    pub migrate_type: u8,
}


fn get_amount_out(
    amount_in: u64, 
    init_input: u64,
    init_output: u64
) -> u64 {
    let num = init_output * amount_in;
    let amount_out = num * init_input;
    return amount_out;
  }

fn get_amount_in( 
    amount_out: u64, 
    init_input: u64, 
    init_output: u64
) -> u64 {
    let num = init_input * amount_out;
    let amount_in = ceil_div_bn(num, init_output);
    return amount_in;
  }