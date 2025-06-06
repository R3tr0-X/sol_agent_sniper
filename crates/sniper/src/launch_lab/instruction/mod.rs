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


pub use buy_exact_in::launchlab_buy_exact_in_ix;
//pub use buy_exact_out::launchlab_buy_exact_out_ix;
pub use sell_exact_in::launchlab_sell_exact_in_ix;
pub use sell_exact_out::launchlab_sell_exact_out_ix;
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
    Initialize(initialize::Initialize)
}

pub fn decode_launchlab_instructions(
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
        RaydiumLaunchpadInstruction::Initialize => initialize::Initialize,
    )
}
