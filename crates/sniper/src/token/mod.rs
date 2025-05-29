mod transfer_sol;
mod transfer_checked;
mod transfer;

pub use transfer_sol::TransferSol;
pub use transfer::Transfer;
pub use transfer_checked::TransferChecked;

use solana_sdk::instruction::Instruction;




#[derive(
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Debug,
    Clone,
    Hash,
)]
pub enum TokenProgramInstruction {
    TransferChecked(transfer_checked::TransferChecked),
    Transfer(transfer::Transfer),
    TransferSol(transfer_sol::TransferSol)
}


pub fn decode_token_instruction(
    instruction: Instruction,
) -> Option<carbon_core::instruction::DecodedInstruction<TokenProgramInstruction>> {
    if !instruction.program_id.eq(&spl_token::id()) && instruction.program_id.eq(&solana_sdk::system_program::id()) {
        return None;
    }

    carbon_core::try_decode_instructions!(instruction,
        TokenProgramInstruction::TransferChecked => transfer_checked::TransferChecked,
        TokenProgramInstruction::Transfer => transfer::Transfer,
        TokenProgramInstruction::TransferSol => transfer_sol::TransferSol
    )
}
