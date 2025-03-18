mod instructions;
mod initialize2;
mod swap_base_in;
mod swap_base_out;

pub use instructions::{swap_base_in, swap_base_out};
pub use initialize2::{Initialize2, Initialize2InstructionAccounts};

use crate::AMM_PROGRAM;



#[derive(
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Debug,
    Clone,
    Hash,
)]
pub enum RaydiumAmmV4Instruction {
    // Initialize(initialize::Initialize),
    Initialize2(initialize2::Initialize2),
    //Deposit(deposit::Deposit),
    // Withdraw(withdraw::Withdraw),
    // WithdrawPnl(withdraw_pnl::WithdrawPnl),
   // WithdrawSrm(withdraw_srm::WithdrawSrm),
    SwapBaseIn(swap_base_in::SwapBaseIn),
    SwapBaseOut(swap_base_out::SwapBaseOut),
}



pub fn decode_raydiumv4_instruction(
    instruction: &solana_sdk::instruction::Instruction,
) -> Option<carbon_core::instruction::DecodedInstruction<RaydiumAmmV4Instruction>> {
    if !instruction.program_id.eq(&AMM_PROGRAM) {
        return None;
    }

    carbon_core::try_decode_instructions!(instruction,
        RaydiumAmmV4Instruction::Initialize2 => initialize2::Initialize2,
        RaydiumAmmV4Instruction::SwapBaseIn => swap_base_in::SwapBaseIn,
        RaydiumAmmV4Instruction::SwapBaseOut => swap_base_out::SwapBaseOut,
    )
}




