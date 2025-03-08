use geyser_protos::{geyser::{SubscribeRequest, SubscribeRequestFilterTransactions}, prelude::{
    subscribe_request_filter_accounts_filter::Filter as AccountsFilterOneof,
    SubscribeRequestFilterAccounts, SubscribeRequestFilterAccountsFilter,
    SubscribeRequestFilterBlocks, SubscribeRequestFilterBlocksMeta, 
    SubscribeRequestFilterEntry, SubscribeRequestFilterSlots, 
}};
use std::collections::HashMap;

pub type SlotsFilterMap = HashMap<String, SubscribeRequestFilterSlots>;
//pub type AccountFilterMap = HashMap<String, SubscribeRequestFilterAccounts>;
pub type TransactionsFilterMap = HashMap<String, SubscribeRequestFilterTransactions>;
pub type TransactionsStatusFilterMap = HashMap<String, SubscribeRequestFilterTransactions>;
pub type EntryFilterMap = HashMap<String, SubscribeRequestFilterEntry>;
pub type BlocksFilterMap = HashMap<String, SubscribeRequestFilterBlocks>;
//pub type BlocksMetaFilterMap = HashMap<String, SubscribeRequestFilterBlocksMeta>;

#[derive(Debug, Clone)]
pub struct RequestWithFilters {
    pub filter_name: String,
    /// Subscribe on accounts updates
    pub accounts: bool,
    /// Filter by presence of field txn_signature
    pub accounts_nonempty_txn_signature: Option<bool>,
    /// Filter by Account Pubkey
    pub accounts_account: Vec<String>,
    /// Filter by Owner Pubkey
    pub accounts_owner: Vec<String>,
    /// Filter valid token accounts
    pub accounts_token_account_state: bool,
    /// Subscribe on slots updates
    pub slots: bool,
    /// Filter slots by commitment
    pub slots_filter_by_commitment: bool,
    /// Subscribe on transaction updates
    pub transaction: bool,
    /// Filter vote transaction
    pub transaction_vote: Option<bool>,
    /// Filter failed transaction
    pub transaction_failed: Option<bool>,
    /// Filter by transaction signature
    pub transaction_signature: Option<String>,
    /// Filter included account in transaction
    pub transaction_account_include: Vec<String>,
     /// Filter required account in transaction
    pub transaction_account_required: Vec<String>,
    /// Subscribe on transaction_status updates
    pub transaction_status: bool,
    /// Filter vote transaction for transaction_status
    pub transaction_status_vote: Option<bool>,
    /// Filter failed transaction for transaction_status
    pub transaction_status_failed: Option<bool>,
    /// Filter by transaction signature for transaction_status
    pub transaction_status_signature: Option<String>,
    /// Filter included account in transaction for transaction_status
    pub transaction_status_account_include: Vec<String>,
    /// Filter required account in transaction for transaction_status
    pub transaction_status_account_required: Vec<String>,
    pub entries: bool,
    /// Subscribe on block updates
    pub blocks: bool,
    /// Filter included account in transaction
    pub blocks_account_include: Vec<String>,
    /// Include transaction to block message
    pub blocks_include_transaction: Option<bool>,
    /// Include accounts to block message
    pub blocks_include_accounts: Option<bool>,
    /// Include entries to block message
    pub blocks_include_entries: Option<bool>,
    /// Subscribe on block meta updates (without transaction)
    pub blocks_meta: bool,
    /// Send ping in subscribe request
    pub ping: Option<i32>,
    /// Resubscribe (only to slots) after
    pub resub: Option<usize>,
    /// Verify manually implemented encoding against prost
    pub verify_encoding: bool,
}

impl RequestWithFilters {
    pub fn new() -> Self {
        Self {
            filter_name: String::new(),
            accounts: true,
            accounts_nonempty_txn_signature: Some(true),
            accounts_account: vec![],
            accounts_owner: vec![],
            accounts_token_account_state: true,
            slots: true,
            slots_filter_by_commitment: true,
            transaction: true,
            transaction_vote: Some(true),
            transaction_failed: Some(false),
            transaction_signature: None,
            transaction_account_include: vec![],
            transaction_account_required: vec![],
            transaction_status: true,
            transaction_status_vote: Some(true),
            transaction_status_account_include: vec![],
            transaction_status_account_required: vec![],
            transaction_status_failed: Some(false),
            transaction_status_signature: None,
            entries: true,
            blocks: true,
            blocks_account_include: vec![],
            blocks_include_accounts: Some(true),
            blocks_include_transaction: Some(true),
            blocks_include_entries: Some(true),
            blocks_meta: true,
            ping: Some(1),
            resub: Some(5),
            verify_encoding: true

        }
        
    }

    pub fn set_filter_name(&mut self, filter_name: String) -> &mut Self {
        self.filter_name = filter_name;

        self
    }

    pub fn add_account(&mut self, account: String ) -> &mut Self {
        self.accounts_account.push(account.clone());
        self.transaction_account_include.push(account.clone());
        self.blocks_account_include.push(account);

        self
    }

    pub fn add_account_owner(&mut self, account_owner: String ) -> &mut Self {
        self.accounts_owner.push(account_owner.clone());
        self.transaction_account_include.push(account_owner.clone());
        self.blocks_account_include.push(account_owner);
        
        self
    }

    pub fn add_account_vec(&mut self, account_vec: Vec<String> ) -> &mut Self {
        for account in account_vec.into_iter() {
            self.add_account(account);
        }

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

        let mut subscribe_request = SubscribeRequest::default();

        self.merge_account_filter(&mut subscribe_request)?;

        // slot filter
        match subscribe_request.slots.contains_key(&self.filter_name) {
            true => {
            if let Some(slot_request) = subscribe_request.slots.get_mut(&self.filter_name) {
                slot_request.filter_by_commitment = Some(self.slots_filter_by_commitment);
            }

            },
            false => {
                let mut slots: SlotsFilterMap = HashMap::new();
                if self.slots {
                    slots.insert(
                    self.filter_name.clone(),
                    SubscribeRequestFilterSlots {
                        filter_by_commitment: Some(true),
                    });
                }
                
            },
        }
        


        // transanction filters
        match subscribe_request.transactions.contains_key(&self.filter_name) {
            true => {
            if let Some(tx_request) = subscribe_request.transactions.get_mut(&self.filter_name) {
                    self.transaction_account_include.clone().into_iter().for_each(|acc| {
                        tx_request.account_include.push(acc);
                    });

                    self.transaction_account_required.clone().into_iter().for_each(|acc| {
                        tx_request.account_required.push(acc);
                    });

                }
            },
            false => {
                let mut transaction: TransactionsFilterMap = HashMap::new();
                transaction.insert(
                    self.filter_name.clone(),
                    SubscribeRequestFilterTransactions {
                        vote: self.transaction_vote,
                        failed: self.transaction_failed,
                        signature: self.transaction_signature.clone(),
                        account_include: self.transaction_account_include.clone(),
                        account_exclude: vec![],
                        account_required: self.transaction_account_required.clone(),
                    },
                );
            },
        }
        
                


            // transaction status meta
            match subscribe_request.transactions_status.contains_key(&self.filter_name) {
                true => {
                    if let Some(tx_status_request) = subscribe_request.transactions_status.get_mut(&self.filter_name) {
                        self.transaction_account_include.clone().into_iter().for_each(|acc| {
                            tx_status_request.account_include.push(acc);
                        });
        
                        self.transaction_account_required.clone().into_iter().for_each(|acc| {
                            tx_status_request.account_required.push(acc);
                        });
        
                    }
                },
                false => {
                    let mut transaction_status: TransactionsStatusFilterMap = HashMap::new();
                        transaction_status.insert(
                        self.filter_name.clone(),
                        SubscribeRequestFilterTransactions {
                            vote: self.transaction_vote,
                            failed: self.transaction_failed,
                            signature: self.transaction_signature.clone(),
                            account_include: self.transaction_account_include.clone(),
                            account_exclude: vec![],
                            account_required: self.transaction_account_required.clone(),
                        },
                    );
                },
            }
            
                
            // entries filter 
            match subscribe_request.entry.contains_key(&self.filter_name) {
                true => {
                },
                false => {
                    let mut entries: EntryFilterMap = HashMap::new();
                    entries.insert(self.filter_name.clone(), SubscribeRequestFilterEntry {});
                },
            }

            
        
            // Block filter
            match subscribe_request.blocks.contains_key(&self.filter_name) {
                true => {
                    if let Some(block_request) = subscribe_request.blocks.get_mut(&self.filter_name) {
                        self.blocks_account_include.clone().into_iter().for_each(|acc| {
                            block_request.account_include.push(acc);
                        });
                    }
                },
                false => {                
                    let mut blocks: BlocksFilterMap = HashMap::new();
                    blocks.insert(
                        self.filter_name.clone(),
                        SubscribeRequestFilterBlocks {
                            account_include: self.blocks_account_include.clone(),
                            include_transactions: self.blocks_include_transaction,
                            include_accounts: self.blocks_include_accounts,
                            include_entries: self.blocks_include_entries,
                        },
                    );
                },
            }

                

            // BlockMeta Filter
            subscribe_request.blocks_meta.insert( self.filter_name.clone(), SubscribeRequestFilterBlocksMeta {});
        
            //let ping = Some(SubscribeRequestPing { id: 2 });

        Ok(subscribe_request)

    }


    pub fn merge_account_filter(
        &self,
        subscribe_request: &mut SubscribeRequest,
    ) -> anyhow::Result<()> {

        
        if self.accounts {
            let accounts_account = self.accounts_account.clone();
    
            match subscribe_request.accounts.contains_key(&self.filter_name) {
                true => {
                if let Some(request_filters_account) = subscribe_request.accounts.get_mut(&self.filter_name) {
                        self.accounts_account.iter().for_each(|account| 
                        {
                            request_filters_account.account.push(account.clone());
                        });
                        
                        self.accounts_owner.iter().for_each(|account| 
                        {
                            request_filters_account.owner.push(account.clone());
                        });

                }             

                },

                false => {
                //account filter
                let mut filters = vec![];
                
                // token_state
                if self.accounts_token_account_state {
                    filters.push(SubscribeRequestFilterAccountsFilter {
                        filter: Some(AccountsFilterOneof::TokenAccountState(true)),
                    });
                }

                subscribe_request.accounts.insert(
                    self.filter_name.clone(),
                    SubscribeRequestFilterAccounts {
                        nonempty_txn_signature: self.accounts_nonempty_txn_signature,
                        account: accounts_account,
                        owner: self.accounts_owner.clone(),
                        filters,
                    });

                },
            }
                            
        }


        Ok(())
    }
}

