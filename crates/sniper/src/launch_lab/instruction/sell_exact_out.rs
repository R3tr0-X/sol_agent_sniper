use carbon_core::{borsh, CarbonDeserialize};
use carbon_core::borsh::BorshSerialize;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::{AccountMeta, Instruction};
use anyhow::Result;
use super::super::{LAUNCHLAB_EVENT_AUTHORITY, LAUNCHLAB_GLOBAL_CONFIG, LAUNCHLAB_PROGRAM_ID};

const DISCRIMINATOR: &str = "0x5fc8472208090ba6";

#[derive(
    CarbonDeserialize, BorshSerialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
#[carbon(discriminator = "0x5fc8472208090ba6")]
pub struct SellExactOut {
    pub amount_out: u64,
    pub maximum_amount_in: u64,
    pub share_fee_rate: u64,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash, serde::Serialize, serde::Deserialize)]
pub struct SellExactOutInstructionAccounts {
    pub payer: Pubkey,
    pub authority: Pubkey,
    pub global_config: Pubkey,
    pub platform_config: Pubkey,
    pub pool_state: Pubkey,
    pub user_base_token: Pubkey,
    pub user_quote_token: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub base_token_mint: Pubkey,
    pub quote_token_mint: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}

impl carbon_core::deserialize::ArrangeAccounts for SellExactOut {
    type ArrangedAccounts = SellExactOutInstructionAccounts;

    fn arrange_accounts(
        accounts: &[AccountMeta],
    ) -> Option<Self::ArrangedAccounts> {
        let [payer, authority, global_config, platform_config, pool_state, user_base_token, user_quote_token, base_vault, quote_vault, base_token_mint, quote_token_mint, base_token_program, quote_token_program, event_authority, program, _remaining @ ..] =
            accounts
        else {
            return None;
        };

        Some(SellExactOutInstructionAccounts {
            payer: payer.pubkey,
            authority: authority.pubkey,
            global_config: global_config.pubkey,
            platform_config: platform_config.pubkey,
            pool_state: pool_state.pubkey,
            user_base_token: user_base_token.pubkey,
            user_quote_token: user_quote_token.pubkey,
            base_vault: base_vault.pubkey,
            quote_vault: quote_vault.pubkey,
            base_token_mint: base_token_mint.pubkey,
            quote_token_mint: quote_token_mint.pubkey,
            base_token_program: base_token_program.pubkey,
            quote_token_program: quote_token_program.pubkey,
            event_authority: event_authority.pubkey,
            program: program.pubkey,
        })
    }
}





pub fn launchlab_sell_exact_out_ix(
    amount_out: u64,
    maximum_amount_in: u64,
    share_fee_rate: u64,
    payer: Pubkey, 
    authority: Pubkey, 
    platform_conifg: Pubkey,
    pool_state: Pubkey,
    user_base_token: Pubkey,
    user_quote_token: Pubkey,
    base_vault: Pubkey,
    quote_vault: Pubkey, 
    base_token_mint: Pubkey,
    quote_token_mint: Pubkey,
    base_token_program: Pubkey,
    quote_token_program: Pubkey, 
) -> Result<Instruction> {

    let mut data = hex::decode(DISCRIMINATOR.trim_start_matches("0x"))?;
    let mut serialized_data: Vec<u8> = Vec::new();
    
    // data of ix
    let sell_layout = SellExactOut {
        amount_out,
        maximum_amount_in,
        share_fee_rate,
    };

    sell_layout.serialize(&mut serialized_data).unwrap();
    data.extend_from_slice(&serialized_data);

    // println!("{:?}", concatenated_data);
    let instruction_accounts = vec![
        AccountMeta::new(payer, true),
        AccountMeta::new_readonly(authority, false),
        AccountMeta::new_readonly(LAUNCHLAB_GLOBAL_CONFIG, false),
        AccountMeta::new_readonly(platform_conifg, false),
        AccountMeta::new(pool_state, false),
        AccountMeta::new(user_base_token, false),
        AccountMeta::new(user_quote_token, false),
        AccountMeta::new(base_vault, false),
        AccountMeta::new(quote_vault, false),
        AccountMeta::new_readonly(base_token_mint, false),
        AccountMeta::new_readonly(quote_token_mint, false),
        AccountMeta::new_readonly(base_token_program, false),
        AccountMeta::new_readonly(quote_token_program, false),
        AccountMeta::new_readonly(LAUNCHLAB_EVENT_AUTHORITY, false),
        AccountMeta::new_readonly(LAUNCHLAB_PROGRAM_ID, false),
       
    ];
    let ix_final =
        Instruction::new_with_bytes(LAUNCHLAB_PROGRAM_ID, &data, instruction_accounts);

    Ok(ix_final)
}