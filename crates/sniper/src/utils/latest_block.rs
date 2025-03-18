use solana_sdk::hash::Hash;

#[derive(Default)]
pub struct LatestBlock{
    pub block_number: u64,
    pub block_hash: Hash,
    pub blocktime: i64,
    pub slot: u64,
}

