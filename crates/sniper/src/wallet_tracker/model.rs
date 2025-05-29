
use diesel::prelude::*;
use diesel::sql_types::{Integer, Double, Text, BigInt};
use diesel::sqlite::SqliteConnection;
use serde::{Deserialize, Serialize};

use chrono::NaiveDateTime;
use crate::db::schema::{tokens, wallets, token_holders};
use serde::{Serialize, Deserialize};

use super::schema::{
    wallet_relationships, 
    wallets, 
    token_transfers, 
    sol_transfers,
    cex_identifiers
};


#[derive(Queryable, Serialize, Deserialize, Clone)]
pub struct WalletQueryResult {
    pub wallet_address: String,
    pub sol_amount: Option<f64>,
    pub first_seen_at: NaiveDateTime,
    pub last_active_at: NaiveDateTime,
    pub total_transactions: i32, 
    pub is_cex: bool,
}

// New Wallet 
#[derive(Insertable, Serialize, Deserialize)]
#[diesel(table_name = wallets)]
pub struct NewWallet {
    pub wallet_address: String,
    pub sol_amount: Option<f64>,
    pub first_seen_at: NaiveDateTime,
    pub last_active_at: NaiveDateTime,
    pub total_transactions: i32, 
    pub is_cex: bool,
}


#[derive(Queryable, Serialize, Deserialize, Clone)]
pub struct WalletRelationshipQueryResult {
    pub source_address: String,
    pub target_address: String,
    pub relationship_type: String,
    pub confidence_score: f64,
    pub last_interaction: i64,
}

#[derive(Queryable, Serialize, Deserialize, Clone)]
pub struct CexIdentifierQueryResult {
    pub wallet_address: String,
    pub name: String,
    pub relationship_type: String,
    pub confidence_score: f64,
    pub last_interaction: i64,
}



