use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};


// models.rs
use diesel::prelude::*;
use diesel::sql_types::{Integer, Double, Text, BigInt};
use diesel::sqlite::SqliteConnection;
use serde::{Deserialize, Serialize};

use crate::batch_update::BatchProcessError;
use crate::BatchProcessor;


#[derive(Debug, Serialize, Deserialize, QueryableByName)]
pub struct WalletRelationshipResult {
    #[diesel(sql_type = Text)]
    pub source_address: String,
    #[diesel(sql_type = Text)]
    pub target_address: String,
    #[diesel(sql_type = Text)]
    pub relationship_type: String,
    #[diesel(sql_type = Double)]
    pub confidence_score: f64,
    #[diesel(sql_type =  BigInt)]
    pub last_interaction: i64,
}

#[derive(Debug, Serialize, Deserialize, QueryableByName)]
pub struct CexRelationshipResult {
    #[diesel(sql_type =  Text)]
    pub wallet_address: String,
    #[diesel(sql_type =  Text)]
    pub cex_name: String,
    #[diesel(sql_type =  Text)]
    pub cex_category: String,
    #[diesel(sql_type =  Double)]
    pub confidence_score: f64,
    #[diesel(sql_type =  Text)]
    pub relationship_type: String,
}


pub fn get_relationships_for_addresses(
    conn: &mut SqliteConnection,
    addresses: &[String],
    batch_size: usize
) -> QueryResult<(Vec<WalletRelationshipResult>, Vec<CexRelationshipResult>)> {
  
    // Create temporary table for input addresses
    diesel::sql_query("
        CREATE TEMPORARY TABLE IF NOT EXISTS temp_input_addresses (
            address TEXT NOT NULL
        )
    ").execute(conn)?;

    // Clear existing data
    diesel::sql_query("DELETE FROM temp_input_addresses").execute(conn)?;

    // Insert addresses in batches
    for address_chunk in addresses.chunks(batch_size) {
        let values: Vec<String> = address_chunk
            .iter()
            .map(|addr| format!("('{}')", addr))
            .collect();
        
        let insert_query = format!(
            "INSERT INTO temp_input_addresses (address) VALUES {}",
            values.join(",")
        );
        
        diesel::sql_query(insert_query).execute(conn)?;
    }

    // Get regular wallet relationships
    let wallet_relationships_result = diesel::sql_query("
        WITH related_wallets AS (
            SELECT DISTINCT wr.*, 
                w_source.address as source_address,
                w_target.address as target_address
            FROM wallet_relationships wr
            JOIN wallets w_source ON wr.source_wallet_id = w_source.id
            JOIN wallets w_target ON wr.target_wallet_id = w_target.id
            WHERE w_source.address IN (SELECT address FROM temp_input_addresses)
            OR w_target.address IN (SELECT address FROM temp_input_addresses)
            LIMIT ?
        )
        SELECT 
            source_address,
            target_address,
            relationship_type,
            confidence_score,
            strftime('%s', last_interaction) as last_interaction
        FROM related_wallets
    ")
    .bind::<Integer, _>(batch_size as i32)
    .load::<WalletRelationshipResult>(conn)?;
    

    // Get CEX relationships
    let cex_relationships_result = diesel::sql_query("
        WITH cex_relations AS (
            SELECT DISTINCT
                w.address as wallet_address,
                ci.name as cex_name,
                ci.category as cex_category,
                ci.confidence_score,
                wr.relationship_type
            FROM wallet_relationships wr
            JOIN wallets w ON wr.source_wallet_id = w.id
            JOIN cex_identifiers ci ON wr.target_wallet_id = ci.wallet_id
            JOIN wallets cex_w ON ci.wallet_id = cex_w.id
            WHERE w.address IN (SELECT address FROM temp_input_addresses)
            AND wr.relationship_type = 'sponsor'
            AND cex_w.is_cex = 1
            LIMIT ?
        )
        SELECT * FROM cex_relations
    ")
    .bind::<Integer, _>(batch_size as i32)
    .load::<CexRelationshipResult>(conn)?;
    
    // Cleanup
    diesel::sql_query("DROP TABLE IF EXISTS temp_input_addresses").execute(conn)?;

    Ok((wallet_relationships_result, cex_relationships_result))
}


impl BatchProcessor {
    // Helper function to process results in chunks
    pub async fn process_addresses_in_chunks(
        db_processor: Arc<RwLock<BatchProcessor>>,
        conn: Arc<Mutex<SqliteConnection>>,
        addresses: &[String],
    ) -> QueryResult<(Vec<WalletRelationshipResult>, Vec<CexRelationshipResult>)> {
        let mut all_wallet_relationships = Vec::new();
        let mut all_cex_relationships = Vec::new();

        let db_processor_read = db_processor.read().await;

      
                 
        let mut conn_lock = conn.lock().await; 

        for chunk in addresses.chunks(db_processor_read.config.batch_size) {
            let _tx_result = conn_lock.transaction::<_, BatchProcessError, _>(|conn| { 
    
            let (wallet_rels, cex_rels) = get_relationships_for_addresses(conn, chunk, db_processor_read.config.batch_size)?;
                all_wallet_relationships.extend(wallet_rels);
                all_cex_relationships.extend(cex_rels);
    
                Ok(chunk.len())
            });
                
        }

        drop(db_processor_read);
    
            // Remove duplicates
        all_wallet_relationships.sort_by(|a, b| a.source_address.cmp(&b.source_address));
        all_wallet_relationships.dedup_by(|a, b| {
            a.source_address == b.source_address && 
            a.target_address == b.target_address
        });
    
        all_cex_relationships.sort_by(|a, b| a.wallet_address.cmp(&b.wallet_address));
        all_cex_relationships.dedup_by(|a, b| {
        a.wallet_address == b.wallet_address && 
        a.cex_name == b.cex_name
        }); 

            
            
        Ok((all_wallet_relationships, all_cex_relationships))

    }

}
