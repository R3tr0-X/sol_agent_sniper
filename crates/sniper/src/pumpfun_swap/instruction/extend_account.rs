use carbon_core::{borsh, CarbonDeserialize};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::AccountMeta;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
#[carbon(discriminator = "0xea66c2cb96483ee5")]
pub struct ExtendAccount {}

pub struct ExtendAccountInstructionAccounts {
    pub account: Pubkey,
    pub user: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}

impl carbon_core::deserialize::ArrangeAccounts for ExtendAccount {
    type ArrangedAccounts = ExtendAccountInstructionAccounts;

    fn arrange_accounts(
        accounts: &[AccountMeta],
    ) -> Option<Self::ArrangedAccounts> {
        let [account, user, system_program, event_authority, program, _remaining @ ..] = accounts
        else {
            return None;
        };

        Some(ExtendAccountInstructionAccounts {
            account: account.pubkey,
            user: user.pubkey,
            system_program: system_program.pubkey,
            event_authority: event_authority.pubkey,
            program: program.pubkey,
        })
    }
}
