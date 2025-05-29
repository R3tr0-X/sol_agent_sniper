

#[derive(Debug, Clone, Default)]
pub struct BlockTransfer {
    pub from_address: String,
    pub to_address: String,
    pub token_address: String,
    pub amount: f64,
    pub signature: String,
    pub slot: i64,
    pub timestamp: i64,
}