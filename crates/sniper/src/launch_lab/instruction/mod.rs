use super::LAUNCHLAB_PROGRAM_ID;
use solana_sdk::instruction::Instruction;


pub mod buy_exact_in;
pub mod buy_exact_out;
pub mod sell_exact_in;
pub mod sell_exact_out;
pub mod trade_event;
pub mod pool_creation_event;
pub mod migrate_amm;
pub mod initialize;


pub use buy_exact_in::BuyExactInInstructionAccounts;
pub use buy_exact_out::BuyExactOutInstructionAccounts;
pub use sell_exact_in::SellExactInInstructionAccounts;
pub use sell_exact_out::SellExactOutInstructionAccounts;
pub use migrate_amm::MigrateToAmmInstructionAccounts;
pub use initialize::InitializeInstructionAccounts;


#[derive(
    carbon_core::InstructionType,
    serde::Serialize,
    serde::Deserialize,
    PartialEq,
    Eq,
    Debug,
    Clone,
    Hash,
)]
pub enum RaydiumLaunchpadInstruction {
    BuyExactIn(buy_exact_in::BuyExactIn),
    BuyExactOut(buy_exact_out::BuyExactOut),
    MigrateToAmm(migrate_amm::MigrateToAmm),
    SellExactIn(sell_exact_in::SellExactIn),
    SellExactOut(sell_exact_out::SellExactOut),
    PoolCreateEvent(pool_creation_event::PoolCreateEvent),
    TradeEvent(trade_event::TradeEvent),
}

fn decode_launchlab_instruction(
    instruction: &Instruction,
) -> Option<carbon_core::instruction::DecodedInstruction<RaydiumLaunchpadInstruction>> {
    if !instruction.program_id.eq(&LAUNCHLAB_PROGRAM_ID) {
        return None;
    }

    carbon_core::try_decode_instructions!(instruction,
        RaydiumLaunchpadInstruction::BuyExactIn => buy_exact_in::BuyExactIn,
        RaydiumLaunchpadInstruction::BuyExactOut => buy_exact_out::BuyExactOut,
        RaydiumLaunchpadInstruction::MigrateToAmm => migrate_amm::MigrateToAmm,
        RaydiumLaunchpadInstruction::SellExactIn => sell_exact_in::SellExactIn,
        RaydiumLaunchpadInstruction::SellExactOut => sell_exact_out::SellExactOut,
        RaydiumLaunchpadInstruction::PoolCreateEvent => pool_creation_event::PoolCreateEvent,
        RaydiumLaunchpadInstruction::TradeEvent => trade_event::TradeEvent,
    )
}
