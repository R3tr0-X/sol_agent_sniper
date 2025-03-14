use solana_sdk::hash::Hash;
use solana_sdk::account::Account;
use solana_sdk::pubkey::Pubkey;
use std::collections::BTreeMap;

#[allow(dead_code)]

#[derive(Clone, Debug)]
pub struct BlockAccountUpdate {
    pub block_header: Hash,
    pub accounts_update: BTreeMap<Pubkey, Account>,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct BlockLogs {
    pub block_hash: Hash,
    pub logs: Vec<String>,
}
