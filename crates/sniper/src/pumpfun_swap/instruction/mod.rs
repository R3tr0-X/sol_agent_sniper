use super::PUMPSWAP_PROGRAM_ID;

use solana_sdk::instruction::Instruction;
use carbon_core::instruction::DecodedInstruction;

pub mod buy;
pub mod buy_event;
pub mod create_pool;
pub mod create_pool_event;
pub mod deposit;
pub mod deposit_event;
pub mod extend_account;
pub mod extend_account_event;
pub mod sell;
pub mod sell_event;
pub mod withdraw;
pub mod withdraw_event;

pub use buy::pumpswap_buy_ix;
pub use sell::pumpswap_sell_ix;

#[derive(
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Debug,
    Clone,
    Hash,
)]
pub enum PumpSwapInstruction {
    Buy(buy::Buy),
    CreatePool(create_pool::CreatePool),
    Deposit(deposit::Deposit),
    ExtendAccount(extend_account::ExtendAccount),
    Sell(sell::Sell),
    Withdraw(withdraw::Withdraw),
    BuyEvent(buy_event::BuyEvent),
    CreatePoolEvent(create_pool_event::CreatePoolEvent),
    DepositEvent(deposit_event::DepositEvent),
    SellEvent(sell_event::SellEvent),
    WithdrawEvent(withdraw_event::WithdrawEvent),
}

pub fn decode_pumpswap_instruction(
    instruction: &Instruction,
) -> Option<DecodedInstruction<PumpSwapInstruction>> {
    if !instruction.program_id.eq(&PUMPSWAP_PROGRAM_ID) {
        return None;
    }

    carbon_core::try_decode_instructions!(instruction,
        PumpSwapInstruction::Buy => buy::Buy,
        PumpSwapInstruction::CreatePool => create_pool::CreatePool,
        PumpSwapInstruction::Deposit => deposit::Deposit,
        // PumpSwapInstruction::ExtendAccount => extend_account::ExtendAccount,
        PumpSwapInstruction::Sell => sell::Sell,
        PumpSwapInstruction::Withdraw => withdraw::Withdraw,
        PumpSwapInstruction::BuyEvent => buy_event::BuyEvent,
        PumpSwapInstruction::CreatePoolEvent => create_pool_event::CreatePoolEvent,
        PumpSwapInstruction::DepositEvent => deposit_event::DepositEvent,
        PumpSwapInstruction::SellEvent => sell_event::SellEvent,
        PumpSwapInstruction::WithdrawEvent => withdraw_event::WithdrawEvent,
    )
}
