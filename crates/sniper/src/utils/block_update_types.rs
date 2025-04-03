use std::time::Duration;

use solana_sdk::account::Account;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::Instruction;
use dashmap::DashMap;

#[allow(dead_code)]

#[derive(Clone, Debug)]
pub struct BlockAccountUpdate {
    pub latest_slot: u64,
    pub account: Account,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct BlockTxLogs {
    pub txns: Vec<Instruction>,
    pub logs: Vec<String>,
}

#[derive(Default)]
pub struct AccountMap {
    pub cache: DashMap<Pubkey, BlockAccountUpdate>,
    pub accounts: DashMap<Pubkey, BlockAccountUpdate>
}


impl AccountMap {

    pub fn insert_or_update(&self, addr: &Pubkey, account: Account, slot: u64)  {

        self.accounts.entry(*addr)
        .and_modify(|account_update| {
            account_update.account = account.clone();
        }).or_insert(BlockAccountUpdate{ latest_slot: slot, account });
    }

    pub fn contains(&self, addr: &Pubkey) -> bool {
        self.accounts.contains_key(addr)
    }

    pub fn get(&self, addr: &Pubkey, slot: u64) -> Option<Account> {
    
       let mut count = 0;
       loop {
            if let Some(account_ref) = self.accounts.get(&addr) {
                if account_ref.latest_slot >= slot {
                    return Some(account_ref.account.clone());
                } else {                   
                    if count <= 15 {
                        return Some(account_ref.account.clone());
                    }

                    count += 1;
                    std::thread::sleep(Duration::from_micros(50));
                    continue;
                   
                }
            }
       }

       #[allow(unreachable_code)]
       None
    }

    pub fn cache_insert(&self, addr: &Pubkey, account: Account, slot: u64) {
        self.cache.entry(*addr)
        .and_modify(|account_update| {
            account_update.account = account.clone();
        }).or_insert(BlockAccountUpdate{ latest_slot: slot, account });
    }

    pub fn cache_get(&self, addr: &Pubkey) -> Option<Account> {
        let mut count = 0;
        loop {
            if let Some(account_ref) = self.cache.get(&addr) {
                self.accounts.insert(*addr, account_ref.clone());

                return Some(account_ref.account.clone());
                   
            } else {
                count += 1;
                std::thread::sleep(Duration::from_micros(10));
                if count >= 10 {
                    break;
                }
                continue;
            }
        }

        None    
    }
    
}
