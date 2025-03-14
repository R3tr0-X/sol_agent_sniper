use geyser_protos::{
    geyser::{
        CommitmentLevel, SubscribeRequest, SubscribeRequestFilterBlocksMeta, SubscribeRequestFilterTransactions, SubscribeRequestPing
    }, 
    prelude::{
        SubscribeRequestFilterAccounts, SubscribeRequestFilterBlocks, 
        SubscribeRequestFilterEntry, SubscribeRequestFilterSlots, 
}};
use std::collections::HashMap;


//pub type SlotsFilterMap = HashMap<String, SubscribeRequestFilterSlots>;
pub type AccountFilterMap = HashMap<String, SubscribeRequestFilterAccounts>;
pub type TransactionsFilterMap = HashMap<String, SubscribeRequestFilterTransactions>;
pub type TransactionsStatusFilterMap = HashMap<String, SubscribeRequestFilterTransactions>;
//pub type EntryFilterMap = HashMap<String, SubscribeRequestFilterEntry>;
pub type BlocksFilterMap = HashMap<String, SubscribeRequestFilterBlocks>;
pub type BlocksMetaFilterMap = HashMap<String, SubscribeRequestFilterBlocksMeta>;

#[derive(Debug, Clone)]
pub struct RequestWithFilters {
    pub filter_name: String,
    /// Filter by Owner Pubkey
    pub accounts_owner: Vec<String>,
    /// Subscribe on slots updates
    pub slots: bool,
    /// Filter slots by commitment
    pub slots_filter_by_commitment: bool,
}

impl RequestWithFilters {
    pub fn new() -> Self {
        Self {
            filter_name: String::new(),
            accounts_owner: vec![],
            slots: true,
            slots_filter_by_commitment: true,

        }
        
    }

    pub fn set_filter_name(&mut self, filter_name: String) -> &mut Self {
        self.filter_name = filter_name;

        self
    }

    pub fn add_account_owner(&mut self, account_owner: String ) -> &mut Self {
        self.accounts_owner.push(account_owner.clone());        
        self
    }

    pub fn add_account_owners(&mut self, account_owners: Vec<String>) -> &mut Self {
        for account in account_owners.into_iter() {
            self.add_account_owner(account);
        }         
        self
    }



    pub fn subscribe_request(
    &self,
    ) -> anyhow::Result<SubscribeRequest> {

        let commitment = Some(CommitmentLevel::Processed);

        let mut account_filters: AccountFilterMap = HashMap::new();
        account_filters.insert(
             self.filter_name.clone(),
            SubscribeRequestFilterAccounts {
                account: vec![],
                owner: self.accounts_owner.clone(),
                filters: vec![],
                nonempty_txn_signature: None,
            },
        );
    
        let transaction_filter = SubscribeRequestFilterTransactions {
            vote: None,
            failed: None,
            account_include: vec![],
            account_exclude: vec![],
            account_required: self.accounts_owner.clone(),
            signature: None,
        };
    
        let mut transaction_filters: TransactionsFilterMap = HashMap::new();
    
        transaction_filters.insert(self.filter_name.clone(), transaction_filter);
        
        let mut transaction_status: TransactionsStatusFilterMap = HashMap::new();
        transaction_status.insert(
            self.filter_name.clone(),
            SubscribeRequestFilterTransactions {
                vote: None,
                failed: None,
                signature: None,
                account_include: vec![],
                account_exclude: vec![],
                account_required: self.accounts_owner.clone(),
            });           
                
        // block filter 
        let mut blocks_meta: BlocksMetaFilterMap = HashMap::new();
        blocks_meta.insert(
        self.filter_name.clone(), 
        SubscribeRequestFilterBlocksMeta {}
        );
              

        let mut blocks: BlocksFilterMap = HashMap::new();
        blocks.insert(
            self.filter_name.clone(),
            SubscribeRequestFilterBlocks {
                account_include: self.accounts_owner.clone(),
                include_transactions: Some(true),
                include_accounts: Some(true),
                include_entries:  Some(false),
        });
            
        //let ping = Some(SubscribeRequestPing { id: 2 });

        let subscribe_request = SubscribeRequest {
            slots: HashMap::new(),
            accounts:  account_filters,
            transactions: transaction_filters,
            transactions_status: HashMap::new(),
            entry: HashMap::new(), //entries,
            blocks,
            blocks_meta: HashMap::new(),
            commitment: commitment.map(|x| x as i32),
            accounts_data_slice: vec![],
            ping: None,
            from_slot: None
        };

        Ok(subscribe_request)

    }

}

