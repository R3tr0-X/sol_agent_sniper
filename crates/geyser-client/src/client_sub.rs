use std::vec;
use std::collections::HashMap;

use geyser_protos::prelude::{
        subscribe_request_filter_accounts_filter::Filter as AccountsFilterOneof,
        subscribe_request_filter_accounts_filter_lamports::Cmp as AccountsFilterLamports,
        subscribe_request_filter_accounts_filter_memcmp::Data as AccountsFilterMemcmpOneof,
        SubscribeRequest, SubscribeRequestAccountsDataSlice, SubscribeRequestFilterAccounts,
        SubscribeRequestFilterAccountsFilter, SubscribeRequestFilterAccountsFilterLamports,
        SubscribeRequestFilterAccountsFilterMemcmp, SubscribeRequestFilterBlocks,
        SubscribeRequestFilterBlocksMeta, SubscribeRequestFilterEntry,
        SubscribeRequestFilterSlots, SubscribeRequestFilterTransactions, SubscribeRequestPing,
    };


pub type SlotsFilterMap = HashMap<String, SubscribeRequestFilterSlots>;
pub type AccountFilterMap = HashMap<String, SubscribeRequestFilterAccounts>;
pub type TransactionsFilterMap = HashMap<String, SubscribeRequestFilterTransactions>;
pub type TransactionsStatusFilterMap = HashMap<String, SubscribeRequestFilterTransactions>;
pub type EntryFilterMap = HashMap<String, SubscribeRequestFilterEntry>;
pub type BlocksFilterMap = HashMap<String, SubscribeRequestFilterBlocks>;
pub type BlocksMetaFilterMap = HashMap<String, SubscribeRequestFilterBlocksMeta>;




#[derive(Debug, Clone)]
pub struct ActionSubscribe {
    /// Subscribe on accounts updates
    pub accounts: bool,
    /// Filter by presence of field txn_signature
    pub accounts_nonempty_txn_signature: Option<bool>,
    /// Filter by Account Pubkey
    pub accounts_account: Vec<String>,
    /// Path to a JSON array of account addresses
    pub accounts_account_path: Option<String>,
    /// Filter by Owner Pubkey
    pub accounts_owner: Vec<String>,
    /// Filter by Offset and Data, format: `offset,data in base58`
    pub accounts_memcmp: Vec<String>,
    /// Filter by Data size
    pub accounts_datasize: Option<u64>,
    /// Filter valid token accounts
    pub accounts_token_account_state: bool,
    /// Filter by lamports, format: `eq:42` / `ne:42` / `lt:42` / `gt:42`
    pub accounts_lamports: Vec<String>,
    /// Receive only part of updated data account, format: `offset,size`
    pub accounts_data_slice: Vec<String>,
    /// Subscribe on slots updates
    pub slots: bool,
    /// Filter slots by commitment
    pub slots_filter_by_commitment: bool,
    /// Subscribe on transactions updates
    pub transactions: bool,
    /// Filter vote transactions
    pub transactions_vote: Option<bool>,
    /// Filter failed transactions
    pub transactions_failed: Option<bool>,
    /// Filter by transaction signature
    pub transactions_signature: Option<String>,
    /// Filter included account in transactions
    pub transactions_account_include: Vec<String>,
     /// Filter required account in transactions
    pub transactions_account_required: Vec<String>,
    /// Subscribe on transactions_status updates
    pub transactions_status: bool,
    /// Filter vote transactions for transactions_status
    pub transactions_status_vote: Option<bool>,
    /// Filter failed transactions for transactions_status
    pub transactions_status_failed: Option<bool>,
    /// Filter by transaction signature for transactions_status
    pub transactions_status_signature: Option<String>,
    /// Filter included account in transactions for transactions_status
    pub transactions_status_account_include: Vec<String>,
    /// Filter required account in transactions for transactions_status
    pub transactions_status_account_required: Vec<String>,
    pub entries: bool,
    /// Subscribe on block updates
    pub blocks: bool,
    /// Filter included account in transactions
    pub blocks_account_include: Vec<String>,
    /// Include transactions to block message
    pub blocks_include_transactions: Option<bool>,
    /// Include accounts to block message
    pub blocks_include_accounts: Option<bool>,
    /// Include entries to block message
    pub blocks_include_entries: Option<bool>,
    /// Subscribe on block meta updates (without transactions)
    pub blocks_meta: bool,
    /// Send ping in subscribe request
    pub ping: Option<i32>,
    /// Resubscribe (only to slots) after
    pub resub: Option<usize>,
    /// Verify manually implemented encoding against prost
    pub verify_encoding: bool,
}


pub fn get_subscribe_request(
    actions: ActionSubscribe
) -> anyhow::Result<Option<(SubscribeRequest, usize, bool)>> {

    
    let mut accounts: AccountFilterMap = HashMap::new();
    if actions.accounts {
        let accounts_account = actions.accounts_account.clone();
  
        //account filter
        let mut filters = vec![];
        for filter in actions.accounts_memcmp.iter() {
            match filter.split_once(',') {
                Some((offset, data)) => {
                    filters.push(SubscribeRequestFilterAccountsFilter {
                        filter: Some(AccountsFilterOneof::Memcmp(
                            SubscribeRequestFilterAccountsFilterMemcmp {
                            offset: offset
                                .parse()
                                .map_err(|_| anyhow::anyhow!("invalid offset"))?,
                                    data: Some(AccountsFilterMemcmpOneof::Base58(
                                    data.trim().to_string(),
                                    )),
                                },
                            )),
                        });
                    },
                _=> anyhow::bail!("invalid memcmp"),
            }
        }

        // account_datasize
        if let Some(datasize) = actions.accounts_datasize {
            filters.push(SubscribeRequestFilterAccountsFilter {
                filter: Some(AccountsFilterOneof::Datasize(datasize)),
            });
        }

        // token_state
        if actions.accounts_token_account_state {
            filters.push(SubscribeRequestFilterAccountsFilter {
                filter: Some(AccountsFilterOneof::TokenAccountState(true)),
            });
        }
        
        // account lamports
        for filter in actions.accounts_lamports.iter() {
            match filter.split_once(':') {
                Some((cmp, value)) => {
                    let Ok(value) = value.parse() else {
                        anyhow::bail!("invalid lamports value: {value}");
                    };
                    filters.push(SubscribeRequestFilterAccountsFilter {
                        filter: Some(AccountsFilterOneof::Lamports(
                            SubscribeRequestFilterAccountsFilterLamports {
                                cmp: Some(match cmp {
                                    "eq" => AccountsFilterLamports::Eq(value),
                                    "ne" => AccountsFilterLamports::Ne(value),
                                    "lt" => AccountsFilterLamports::Lt(value),
                                    "gt" => AccountsFilterLamports::Gt(value),
                                    _ => {
                                        anyhow::bail!("invalid lamports filter: {cmp}")
                                    }
                                }),
                            },
                        )),
                    });
                }
                _ => anyhow::bail!("invalid lamports"),
            }
        }

        accounts.insert(
            "client".to_owned(),
            SubscribeRequestFilterAccounts {
                nonempty_txn_signature: actions.accounts_nonempty_txn_signature,
                account: accounts_account,
                owner: actions.accounts_owner,
                filters,
            });                
    }

    // slot filter
    let mut slots: SlotsFilterMap = HashMap::new();
    if actions.slots {
        slots.insert(
            "client".to_owned(),
            SubscribeRequestFilterSlots {
                filter_by_commitment: Some(true),
            },
        );
    }


    // transanction filters
    let mut transactions: TransactionsFilterMap = HashMap::new();
        transactions.insert(
            "client".to_string(),
            SubscribeRequestFilterTransactions {
                vote: actions.transactions_vote,
                failed: actions.transactions_failed,
                signature: actions.transactions_signature.clone(),
                account_include: actions.transactions_account_include.clone(),
                account_exclude: vec![],
                account_required: actions.transactions_account_required.clone(),
            },
        );
            


        // transaction status meta
        let mut transactions_status: TransactionsStatusFilterMap = HashMap::new();
            transactions_status.insert(
                "client".to_string(),
                SubscribeRequestFilterTransactions {
                    vote: actions.transactions_vote,
                    failed: actions.transactions_failed,
                    signature: actions.transactions_signature.clone(),
                    account_include: actions.transactions_account_include.clone(),
                    account_exclude: vec![],
                    account_required: actions.transactions_account_required.clone(),
                },
            );
            
        // entries filter 
        let mut entries: EntryFilterMap = HashMap::new();
        entries.insert("client".to_owned(), SubscribeRequestFilterEntry {});
       
        // Block filter
        let mut blocks: BlocksFilterMap = HashMap::new();
        blocks.insert(
            "client".to_owned(),
            SubscribeRequestFilterBlocks {
                account_include: actions.blocks_account_include,
                include_transactions: actions.blocks_include_transactions,
                include_accounts: actions.blocks_include_accounts,
                include_entries: actions.blocks_include_entries,
            },
        );
            

        // BlockMeta Filter
        let mut blocks_meta: BlocksMetaFilterMap = HashMap::new();
        blocks_meta.insert("client".to_owned(), SubscribeRequestFilterBlocksMeta {});
            

            
        let mut accounts_data_slice = Vec::new();
        for data_slice in actions.accounts_data_slice.iter() {
            match data_slice.split_once(',') {
                Some((offset, length)) => match (offset.parse(), length.parse()) {
                    (Ok(offset), Ok(length)) => {
                        accounts_data_slice
                        .push(SubscribeRequestAccountsDataSlice { offset, length });
                    }
                _ => anyhow::bail!("invalid data_slice"),
                },
                _ => anyhow::bail!("invalid data_slice"),
            }
        }

        let ping = Some(SubscribeRequestPing { id: 2 });



        Ok(Some((
            SubscribeRequest {
                slots,
                accounts,
                transactions,
                transactions_status,
                entry: entries,
                blocks,
                blocks_meta,
                commitment: Some(1),
                accounts_data_slice,
                ping,
            },
            actions.resub.unwrap_or(0),
            actions.verify_encoding,
            )))
}


