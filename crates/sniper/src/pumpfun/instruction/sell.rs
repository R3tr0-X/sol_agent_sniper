use carbon_core::{borsh::{self, BorshSerialize}, CarbonDeserialize};
use solana_sdk::{pubkey::Pubkey, signer::Signer};
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::signature::Keypair;
use super::super::constant::*;
use solana_sdk::{
    system_program::ID as SYSTEM_PROGRAM_ID, 
    sysvar::rent::ID as RENT_ID
}; 
use anyhow::Result;


#[derive(
    CarbonDeserialize, BorshSerialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
#[carbon(discriminator = "0x33e685a4017f83ad")]
pub struct Sell {
    pub amount: u64,
    pub min_sol_output: u64,
}

#[derive(Debug, PartialEq)]
pub struct SellInstructionAccounts {
    pub global: Pubkey,
    pub fee_recipient: Pubkey,
    pub mint: Pubkey,
    pub bonding_curve: Pubkey,
    pub associated_bonding_curve: Pubkey,
    pub associated_user: Pubkey,
    pub user: Pubkey,
    pub system_program: Pubkey,
    pub associated_token_program: Pubkey,
    pub token_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}

impl carbon_core::deserialize::ArrangeAccounts for Sell {
    type ArrangedAccounts = SellInstructionAccounts;

    fn arrange_accounts(
        accounts: &[AccountMeta],
    ) -> Option<Self::ArrangedAccounts> {
        let [global, fee_recipient, mint, bonding_curve, associated_bonding_curve, associated_user, user, system_program, associated_token_program, token_program, event_authority, program, _remaining @ ..] =
            accounts
        else {
            return None;
        };

        Some(SellInstructionAccounts {
            global: global.pubkey,
            fee_recipient: fee_recipient.pubkey,
            mint: mint.pubkey,
            bonding_curve: bonding_curve.pubkey,
            associated_bonding_curve: associated_bonding_curve.pubkey,
            associated_user: associated_user.pubkey,
            user: user.pubkey,
            system_program: system_program.pubkey,
            associated_token_program: associated_token_program.pubkey,
            token_program: token_program.pubkey,
            event_authority: event_authority.pubkey,
            program: program.pubkey,
        })
    }
}



pub fn pumpfun_sell_ix(
    tokens_2_sell: u64,
    expected_sol: u64,
    mint: Pubkey,
    bc_pk: Pubkey,
    bc_pk_ata: Pubkey,
    mint_ata: Pubkey,
    payer: &Keypair,
) -> Result<Instruction> {
    // data of ix
    let sell_layout: Sell = Sell {
        amount: tokens_2_sell as u64,
        min_sol_output: expected_sol as u64,
    };
       

    let mut concatenated_data = Vec::from(DEFAULT_SELL);
    
    let mut serialized_data = Vec::new();
    sell_layout.serialize(& mut serialized_data).unwrap();
    concatenated_data.extend_from_slice(&serialized_data);

    // println!("{:?}", concatenated_data);
    let instruction_accounts = vec![
        AccountMeta::new_readonly(PUMPFUN_GLOBAL, false),
        AccountMeta::new(PUMPFUN_FEE_RECIPENT, false),
        AccountMeta::new_readonly(mint, false),
        AccountMeta::new(bc_pk, false),
        AccountMeta::new(bc_pk_ata, false),
        AccountMeta::new(mint_ata, false),
        AccountMeta::new(payer.pubkey(), true),
        AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        AccountMeta::new_readonly(ASSOCIATED_TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(PUMPFUN_EVENT_AUTHORITY, false),
        AccountMeta::new_readonly(PUMPFUN_PROGRAM, false),
    ];
    let ix_final =
        Instruction::new_with_bytes(PUMPFUN_PROGRAM, &concatenated_data, instruction_accounts);

    Ok(ix_final)
}
