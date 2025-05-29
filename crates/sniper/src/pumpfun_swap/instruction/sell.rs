use carbon_core::borsh::BorshSerialize;
use carbon_core::{borsh, CarbonDeserialize};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::{AccountMeta, Instruction};
use anyhow::Result;
use super::PUMPSWAP_PROGRAM_ID;
use super::super::{PUMPSWAP_EVENT_AUTHORITY, PUMPSWAP_GLOBAL_CONFIG,
    PROTOCOL_FEE_ATA, PROTOCOL_FEE_RECIPIENT
};

use solana_sdk::system_program::ID as SYSTEM_PROGRAM_ID;
use crate::pumpfun::ASSOCIATED_TOKEN_PROGRAM_ID;




const DISCRIMINATOR: &str = "0x33e685a4017f83ad";

#[derive(
    CarbonDeserialize, BorshSerialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
#[carbon(discriminator = "0x33e685a4017f83ad")]
pub struct Sell {
    pub base_amount_in: u64,
    pub min_quote_amount_out: u64,
}

pub struct SellInstructionAccounts {
    pub pool: Pubkey,
    pub user: Pubkey,
    pub global_config: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub user_base_token_account: Pubkey,
    pub user_quote_token_account: Pubkey,
    pub pool_base_token_account: Pubkey,
    pub pool_quote_token_account: Pubkey,
    pub protocol_fee_recipient: Pubkey,
    pub protocol_fee_recipient_token_account: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub system_program: Pubkey,
    pub associated_token_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}

impl carbon_core::deserialize::ArrangeAccounts for Sell {
    type ArrangedAccounts = SellInstructionAccounts;

    fn arrange_accounts(
        accounts: &[AccountMeta],
    ) -> Option<Self::ArrangedAccounts> {
        let [pool, user, global_config, base_mint, quote_mint, user_base_token_account, user_quote_token_account, pool_base_token_account, pool_quote_token_account, protocol_fee_recipient, protocol_fee_recipient_token_account, base_token_program, quote_token_program, system_program, associated_token_program, event_authority, program, _remaining @ ..] =
            accounts
        else {
            return None;
        };

        Some(SellInstructionAccounts {
            pool: pool.pubkey,
            user: user.pubkey,
            global_config: global_config.pubkey,
            base_mint: base_mint.pubkey,
            quote_mint: quote_mint.pubkey,
            user_base_token_account: user_base_token_account.pubkey,
            user_quote_token_account: user_quote_token_account.pubkey,
            pool_base_token_account: pool_base_token_account.pubkey,
            pool_quote_token_account: pool_quote_token_account.pubkey,
            protocol_fee_recipient: protocol_fee_recipient.pubkey,
            protocol_fee_recipient_token_account: protocol_fee_recipient_token_account.pubkey,
            base_token_program: base_token_program.pubkey,
            quote_token_program: quote_token_program.pubkey,
            system_program: system_program.pubkey,
            associated_token_program: associated_token_program.pubkey,
            event_authority: event_authority.pubkey,
            program: program.pubkey,
        })
    }
}



pub fn pumpswap_sell_ix(
    base_amount_in: u64,
    min_quote_amount_out: u64,
    pool: Pubkey,
    user: Pubkey,
    base_mint: Pubkey,
    quote_mint: Pubkey,
    user_base_token_account: Pubkey,
    user_quote_token_account: Pubkey,
    pool_base_token_account: Pubkey,
    pool_quote_token_account: Pubkey,
    base_token_program: Pubkey,
    quote_token_program: Pubkey,
) -> Result<Instruction> {

    let mut data = hex::decode(DISCRIMINATOR.trim_start_matches("0x"))?;
    let mut serialized_data: Vec<u8> = Vec::new();
    
    // data of ix
    let sell_layout = Sell {
       base_amount_in,
       min_quote_amount_out
    };    

    sell_layout.serialize(&mut serialized_data).unwrap();
    data.extend_from_slice(&serialized_data);

    // println!("{:?}", concatenated_data);
    let instruction_accounts = vec![
        AccountMeta::new(pool, false),
        AccountMeta::new(user, true),
        AccountMeta::new_readonly(PUMPSWAP_GLOBAL_CONFIG, false),
        AccountMeta::new_readonly(base_mint, false),
        AccountMeta::new_readonly(quote_mint, false),
        AccountMeta::new(user_base_token_account, false),
        AccountMeta::new(user_quote_token_account, false),
        AccountMeta::new(pool_base_token_account, true),
        AccountMeta::new(pool_quote_token_account, false),
        AccountMeta::new(PROTOCOL_FEE_RECIPIENT, false),
        AccountMeta::new(PROTOCOL_FEE_ATA, false),
        AccountMeta::new_readonly(base_token_program, false),
        AccountMeta::new_readonly(quote_token_program, false),
        AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        AccountMeta::new_readonly(ASSOCIATED_TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(PUMPSWAP_EVENT_AUTHORITY, false),
        AccountMeta::new_readonly(PUMPSWAP_PROGRAM_ID, false),
       
    ];
    let ix_final =
        Instruction::new_with_bytes(PUMPSWAP_PROGRAM_ID, &data, instruction_accounts);

    Ok(ix_final)
}