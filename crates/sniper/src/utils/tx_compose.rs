use std::sync::Arc;

use solana_sdk::signer::keypair::Keypair;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::hash::Hash;
use solana_sdk::instruction::Instruction;


#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct TxComposeData {
    /// The EOA address that will be used to sign the transaction.
    /// If this is None, the transaction will be signed by a random signer.
    pub eoa: Pubkey,
    pub signer: Arc<Keypair>,
    pub recent_blockhash: Hash,
    pub token: Pubkey,
    pub tx_bundle: Option<Vec<Instruction>>,
    pub origin: Option<String>,
    pub tips: Option<u64>,
}

impl TxComposeData {
   
}

impl Default for TxComposeData {
    fn default() -> Self {
        Self {
            eoa: Pubkey::new_unique(),
            recent_blockhash: Hash::default(),
            signer: Arc::new(Keypair::new()),
            token: Pubkey::new_unique(),
            tx_bundle: None,
            origin: None,
            tips: None,
        }
    }
}

