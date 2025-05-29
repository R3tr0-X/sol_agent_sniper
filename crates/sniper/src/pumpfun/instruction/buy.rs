use carbon_core::{borsh::{self, BorshSerialize}, CarbonDeserialize};
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::pubkey::Pubkey;
use anyhow::Result;
use super::super::constant::*;
use solana_sdk::{
    system_program::ID as SYSTEM_PROGRAM_ID, 
    sysvar::rent::ID as RENT_ID
}; 


#[derive(
    CarbonDeserialize, BorshSerialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
#[carbon(discriminator = "0x66063d1201daebea")]
pub struct Buy {
    pub amount: u64,
    pub max_sol_cost: u64,
}

pub struct BuyInstructionAccounts {
    pub global: solana_sdk::pubkey::Pubkey,
    pub fee_recipient: solana_sdk::pubkey::Pubkey,
    pub mint: solana_sdk::pubkey::Pubkey,
    pub bonding_curve: solana_sdk::pubkey::Pubkey,
    pub associated_bonding_curve: solana_sdk::pubkey::Pubkey,
    pub associated_user: solana_sdk::pubkey::Pubkey,
    pub user: solana_sdk::pubkey::Pubkey,
    pub system_program: solana_sdk::pubkey::Pubkey,
    pub token_program: solana_sdk::pubkey::Pubkey,
    pub rent: solana_sdk::pubkey::Pubkey,
    pub event_authority: solana_sdk::pubkey::Pubkey,
    pub program: solana_sdk::pubkey::Pubkey,
}

impl carbon_core::deserialize::ArrangeAccounts for Buy {
    type ArrangedAccounts = BuyInstructionAccounts;

fn arrange_accounts(
        accounts: &[AccountMeta],
    ) -> Option<Self::ArrangedAccounts> {
        let global = accounts.get(0)?;
        let fee_recipient = accounts.get(1)?;
        let mint = accounts.get(2)?;
        let bonding_curve = accounts.get(3)?;
        let associated_bonding_curve = accounts.get(4)?;
        let associated_user = accounts.get(5)?;
        let user = accounts.get(6)?;
        let system_program = accounts.get(7)?;
        let token_program = accounts.get(8)?;
        let rent = accounts.get(9)?;
        let event_authority = accounts.get(10)?;
        let program = accounts.get(11)?;

        Some(BuyInstructionAccounts {
            global: global.pubkey,
            fee_recipient: fee_recipient.pubkey,
            mint: mint.pubkey,
            bonding_curve: bonding_curve.pubkey,
            associated_bonding_curve: associated_bonding_curve.pubkey,
            associated_user: associated_user.pubkey,
            user: user.pubkey,
            system_program: system_program.pubkey,
            token_program: token_program.pubkey,
            rent: rent.pubkey,
            event_authority: event_authority.pubkey,
            program: program.pubkey,
        })
    }
}


pub fn pumpfun_buy_ix(
    final_with_slippage_int: u64,
    adjusted_investment_for_fees: u64,
    mint: Pubkey,
    bc_pk: Pubkey,
    bc_pk_ata: Pubkey,
    mint_ata: Pubkey,
    payer: Pubkey,
) -> Result<Instruction> {
    
    // data of ix
    let buy_layout = Buy {
        amount: final_with_slippage_int as u64,
        max_sol_cost: adjusted_investment_for_fees as u64,
    };

    let mut concatenated_data = Vec::from(DEFAULT_BUY);

    let mut serialized_data: Vec<u8> = Vec::new();
    buy_layout.serialize(&mut serialized_data).unwrap();
    concatenated_data.extend_from_slice(&serialized_data);

    // println!("{:?}", concatenated_data);
    let instruction_accounts = vec![
        AccountMeta::new_readonly(COMPUTE_BUDGET_PROGRAM_ID, false),
        AccountMeta::new_readonly(PUMPFUN_GLOBAL, false),
        AccountMeta::new(PUMPFUN_FEE_RECIPENT, false),
        AccountMeta::new_readonly(mint, false),
        AccountMeta::new(bc_pk, false),
        AccountMeta::new(bc_pk_ata, false),
        AccountMeta::new(mint_ata, false),
        AccountMeta::new(payer, true),
        AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(RENT_ID, false),
        AccountMeta::new_readonly(PUMPFUN_EVENT_AUTHORITY, false),
        AccountMeta::new_readonly(PUMPFUN_PROGRAM, false),
    ];
    let ix_final =
        Instruction::new_with_bytes(PUMPFUN_PROGRAM, &concatenated_data, instruction_accounts);

    Ok(ix_final)
}