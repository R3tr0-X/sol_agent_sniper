use geyser_protos::{
    geyser::{
        CommitmentLevel, SubscribeRequest, SubscribeRequestFilterBlocksMeta, 
        SubscribeRequestFilterTransactions, SubscribeRequestFilterEntry,
    }, 
    prelude::SubscribeRequestFilterAccounts
};


use std::collections::HashMap;


pub type AccountFilterMap = HashMap<String, SubscribeRequestFilterAccounts>;
pub type TransactionsFilterMap = HashMap<String, SubscribeRequestFilterTransactions>;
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

        // block filter 
        let mut blocks_meta: BlocksMetaFilterMap = HashMap::new();
        blocks_meta.insert(
        self.filter_name.clone(), 
        SubscribeRequestFilterBlocksMeta {}
        );
        
        let subscribe_request = SubscribeRequest {
            slots: HashMap::new(),
            accounts:  HashMap::new(),
            transactions: HashMap::new(),
            transactions_status: HashMap::new(),
            entry: HashMap::new(), //entries,
            blocks: HashMap::new(),
            blocks_meta,
            commitment: commitment.map(|x| x as i32),
            accounts_data_slice: vec![],
            ping: None,
            from_slot: None
        };

        Ok(subscribe_request)

    }



    pub fn account_subscribe_request(
        &self
    ) -> anyhow::Result<SubscribeRequest> 
    {

        let commitment = Some(CommitmentLevel::Processed);
        let mut filter_name = self.filter_name.clone();
        filter_name.push_str("accounts");

        let mut account_filters: AccountFilterMap = HashMap::new();
        account_filters.insert(
            filter_name,
            SubscribeRequestFilterAccounts {
                account: vec![],
                owner: self.accounts_owner.clone(),
                filters: vec![],
                nonempty_txn_signature: None,
            },
        );

        let subscribe_request = SubscribeRequest {
            slots: HashMap::new(),
            accounts: account_filters,
            transactions: HashMap::new(), //transaction_filters,
            transactions_status: HashMap::new(),
            entry: HashMap::new(), //entries,
            blocks: HashMap::new(),
            blocks_meta: HashMap::new(),
            commitment: commitment.map(|x| x as i32),
            accounts_data_slice: vec![],
            ping: None,
            from_slot: None
        };

        Ok(subscribe_request)

    }


    pub fn transaction_subscribe_request(
        &self
    ) -> anyhow::Result<SubscribeRequest> 
    {

        let commitment = Some(CommitmentLevel::Processed);
        let mut filter_name = self.filter_name.clone();
        filter_name.push_str("txns");


        let transaction_filter = SubscribeRequestFilterTransactions {
            vote: Some(false),
            failed: Some(false),
            account_include: self.accounts_owner.clone(),
            account_exclude: vec![],
            account_required: vec![],
            signature: None,
        };
    
        let mut transaction_filters: TransactionsFilterMap = HashMap::new();    
        transaction_filters.insert(self.filter_name.clone(), transaction_filter);

        // let mut entries = HashMap::new();
        // entries.insert(self.filter_name.clone(), SubscribeRequestFilterEntry {});

        // let mut slots = HashMap::new();
        // slots.insert(
        //     self.filter_name.clone(),
        //     SubscribeRequestFilterSlots {
        //         filter_by_commitment: Some(false),
        //         interslot_updates: Some(true),
        //     },
        // );

    

        let subscribe_request = SubscribeRequest {
            slots: HashMap::new(),
            accounts: HashMap::new(),
            transactions: transaction_filters.clone(),
            transactions_status: HashMap::new(),
            entry: HashMap::new(),
            blocks: HashMap::new(),
            blocks_meta: HashMap::new(),
            commitment: commitment.map(|x| x as i32),
            accounts_data_slice: vec![],
            ping: None,
            from_slot: None
        };

        Ok(subscribe_request)

    }


}



