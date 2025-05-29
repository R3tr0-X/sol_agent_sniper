



fn update_addresses(
    conn: &mut SqliteConnection,
    transfers: &[BlockTransfer],
    config_batch_size: usize
) -> Result<(), BatchProcessError> {
    
    conn.transaction::<_, BatchProcessError, _>(|conn| {
        // Create temporary table for addresses
        diesel::sql_query("
            CREATE TEMPORARY TABLE IF NOT EXISTS temp_addresses (
                address TEXT NOT NULL UNIQUE
            )
        ").execute(conn)?;

        // Clear previous data
        diesel::sql_query("DELETE FROM temp_addresses").execute(conn)?;

        // Insert all unique addresses in batches
        let unique_addresses: HashSet<String> = transfers.iter()
            .flat_map(|t| vec![t.from_address.clone(), t.to_address.clone()])
            .collect();

        for addresses_chunk in &unique_addresses.into_iter().chunks(config_batch_size) {
            let values: Vec<String> = addresses_chunk
                .map(|addr| format!("('{}')", addr))
                .collect();

            let insert_query = format!(
                "INSERT OR IGNORE INTO temp_addresses (address) VALUES {}",
                values.join(",")
            );

            diesel::sql_query(insert_query).execute(conn)?;
        }

        // Insert new wallets in batches
        let now = Utc::now().naive_utc();
        diesel::sql_query(format!(
            "INSERT INTO wallets (
                address, first_seen_at, last_active_at, 
                total_transactions, is_cex, created_at, updated_at
            )
            SELECT 
                t.address, 
                '{}', '{}', 
                0, FALSE, '{}', '{}'
            FROM temp_addresses t
            LEFT JOIN wallets w ON t.address = w.address
            WHERE w.id IS NULL",
            now, now, now, now
        )).execute(conn)?;

        // Cleanup
        diesel::sql_query("DROP TABLE IF EXISTS temp_addresses").execute(conn)?;

        Ok(())
    })

}
