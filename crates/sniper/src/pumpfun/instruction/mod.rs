mod buy;
mod complete_event;
mod create;
mod initialize;

use solana_sdk::instruction::Instruction;
use carbon_core::instruction::DecodedInstruction;

pub use create::{Create, CreateInstructionAccounts};
pub use buy::get_buy_ix;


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
    Initialize(initialize::Initialize)
}

pub fn decode_pumpfun_instruction(
    instruction: &Instruction,
    ) -> Option<DecodedInstruction<PumpfunInstruction>> {
                
        carbon_core::try_decode_instructions!(instruction,
            PumpfunInstruction::Create => create::Create,
            PumpfunInstruction::Buy => buy::Buy,
            PumpfunInstruction::Initialize => initialize::Initialize
        )
}

