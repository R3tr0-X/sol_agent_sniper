mod buy;
mod complete_event;
mod create;
mod sell;
mod trade_event;
mod initialize;

use solana_sdk::instruction::Instruction;
use carbon_core::instruction::DecodedInstruction;

pub use create::{Create, CreateInstructionAccounts};
pub use buy::pumpfun_buy_ix;
pub use sell::pumpfun_sell_ix;


#[derive(
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Debug,
    Clone,
    Hash,
)]
pub enum PumpfunInstruction {
    Create(create::Create),
    Buy(buy::Buy),
    Initialize(initialize::Initialize),
    Sell(sell::Sell),
    TradeEvent(trade_event::TradeEvent)
}

pub fn decode_pumpfun_instruction(
    instruction: &Instruction,
    ) -> Option<DecodedInstruction<PumpfunInstruction>> {
                
        carbon_core::try_decode_instructions!(instruction,
            PumpfunInstruction::Create => create::Create,
            PumpfunInstruction::TradeEvent => trade_event::TradeEvent,
            PumpfunInstruction::Buy => buy::Buy,
            PumpfunInstruction::Sell => sell::Sell,
            PumpfunInstruction::Initialize => initialize::Initialize
        )
}

