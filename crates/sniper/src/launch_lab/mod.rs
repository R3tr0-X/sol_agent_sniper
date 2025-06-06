#![no_std]
extern crate alloc;

use solana_sdk::pubkey::Pubkey;




mod pool;
mod account;
mod instruction;
mod types;

pub use account::*;
pub use instruction::*;
pub use pool::LaunchLabPool;
pub use types::*;



pub const LAUNCHLAB_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("LanMV9sAd7wArD4vJFi2qDdfnVhFxYSUg6eADduJ3uj");


pub const LAUNCHLAB_GLOBAL_CONFIG: Pubkey =
    Pubkey::from_str_const("6s1xP3hpbAfFoNtUNF8mfHsjr2Bd97JxFJRWLbL6aHuX");

pub const LAUNCHLAB_EVENT_AUTHORITY: Pubkey =
    Pubkey::from_str_const("2DPAtwB8L12vrMRExbLuyGnC7n2J5LNoZQSejeQGpwkr");