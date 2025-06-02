use carbon_core::{borsh, CarbonDeserialize};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::AccountMeta;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash,
)]
#[carbon(discriminator = "0xcf52c091fecf91df")]
pub struct MigrateToAmm {
    pub base_lot_size: u64,
    pub quote_lot_size: u64,
    pub market_vault_signer_nonce: u8,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash, serde::Serialize, serde::Deserialize)]
pub struct MigrateToAmmInstructionAccounts {
    pub payer: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub openbook_program: Pubkey,
    pub market: Pubkey,
    pub request_queue: Pubkey,
    pub event_queue: Pubkey,
    pub bids: Pubkey,
    pub asks: Pubkey,
    pub market_vault_signer: Pubkey,
    pub market_base_vault: Pubkey,
    pub market_quote_vault: Pubkey,
    pub amm_program: Pubkey,
    pub amm_pool: Pubkey,
    pub amm_authority: Pubkey,
    pub amm_open_orders: Pubkey,
    pub amm_lp_mint: Pubkey,
    pub amm_base_vault: Pubkey,
    pub amm_quote_vault: Pubkey,
    pub amm_target_orders: Pubkey,
    pub amm_config: Pubkey,
    pub amm_create_fee_destination: Pubkey,
    pub authority: Pubkey,
    pub pool_state: Pubkey,
    pub global_config: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub pool_lp_token: Pubkey,
    pub spl_token_program: Pubkey,
    pub associated_token_program: Pubkey,
    pub system_program: Pubkey,
    pub rent_program: Pubkey,
}

impl carbon_core::deserialize::ArrangeAccounts for MigrateToAmm {
    type ArrangedAccounts = MigrateToAmmInstructionAccounts;

    fn arrange_accounts(
        accounts: &[AccountMeta],
    ) -> Option<Self::ArrangedAccounts> {
        let [payer, base_mint, quote_mint, openbook_program, market, request_queue, event_queue, bids, asks, market_vault_signer, market_base_vault, market_quote_vault, amm_program, amm_pool, amm_authority, amm_open_orders, amm_lp_mint, amm_base_vault, amm_quote_vault, amm_target_orders, amm_config, amm_create_fee_destination, authority, pool_state, global_config, base_vault, quote_vault, pool_lp_token, spl_token_program, associated_token_program, system_program, rent_program, _remaining @ ..] =
            accounts
        else {
            return None;
        };

        Some(MigrateToAmmInstructionAccounts {
            payer: payer.pubkey,
            base_mint: base_mint.pubkey,
            quote_mint: quote_mint.pubkey,
            openbook_program: openbook_program.pubkey,
            market: market.pubkey,
            request_queue: request_queue.pubkey,
            event_queue: event_queue.pubkey,
            bids: bids.pubkey,
            asks: asks.pubkey,
            market_vault_signer: market_vault_signer.pubkey,
            market_base_vault: market_base_vault.pubkey,
            market_quote_vault: market_quote_vault.pubkey,
            amm_program: amm_program.pubkey,
            amm_pool: amm_pool.pubkey,
            amm_authority: amm_authority.pubkey,
            amm_open_orders: amm_open_orders.pubkey,
            amm_lp_mint: amm_lp_mint.pubkey,
            amm_base_vault: amm_base_vault.pubkey,
            amm_quote_vault: amm_quote_vault.pubkey,
            amm_target_orders: amm_target_orders.pubkey,
            amm_config: amm_config.pubkey,
            amm_create_fee_destination: amm_create_fee_destination.pubkey,
            authority: authority.pubkey,
            pool_state: pool_state.pubkey,
            global_config: global_config.pubkey,
            base_vault: base_vault.pubkey,
            quote_vault: quote_vault.pubkey,
            pool_lp_token: pool_lp_token.pubkey,
            spl_token_program: spl_token_program.pubkey,
            associated_token_program: associated_token_program.pubkey,
            system_program: system_program.pubkey,
            rent_program: rent_program.pubkey,
        })
    }
}