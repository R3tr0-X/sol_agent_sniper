-- Your SQL goes here
CREATE TABLE wallets (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    wallet_address TEXT NOT NULL,
    sol_amount DOUBLE,
    first_seen_at TIMESTAMP NOT NULL,
    last_active_at TIMESTAMP NOT NULL,
    total_transactions INTEGER NOT NULL,
    is_cex BOOLEAN NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL
);

-- Create Sol Transfer Table
CREATE TABLE sol_transfers (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    from_wallet_id INTEGER NOT NULL,
    to_wallet_id INTEGER NOT NULL,
    amount DOUBLE NOT NULL,
    slot INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL,
    FOREIGN KEY (from_wallet_id) REFERENCES wallets(id),
    FOREIGN KEY (to_wallet_id) REFERENCES wallets(id)
);

-- Create Token Transfer Table
CREATE TABLE token_transfers (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    from_wallet_id INTEGER NOT NULL,
    to_wallet_id INTEGER NOT NULL,
    amount DOUBLE NOT NULL,
    slot INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL,
    FOREIGN KEY (from_wallet_id) REFERENCES wallets(id),
    FOREIGN KEY (to_wallet_id) REFERENCES wallets(id)
);



-- Create cex_identifiers table
CREATE TABLE cex_identifiers (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    wallet_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    confidence_score DOUBLE NOT NULL,
    verified BOOLEAN NOT NULL,
    created_at TIMESTAMP NOT NULL,
    FOREIGN KEY (wallet_id) REFERENCES wallets(id)
);

-- Create wallet_relationships table
CREATE TABLE wallet_relationships (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    source_wallet_id INTEGER NOT NULL,
    target_wallet_id INTEGER NOT NULL,
    relationship_type TEXT NOT NULL,
    confidence_score DOUBLE NOT NULL,
    last_interaction INTEGER NOT NULL,
    updated_at TIMESTAMP NOT NULL,
    FOREIGN KEY (source_wallet_id) REFERENCES wallets(id),
    FOREIGN KEY (target_wallet_id) REFERENCES wallets(id)
);

-- Create indexes for better query performance
CREATE INDEX idx_wallets_address ON wallets(wallet_address);
CREATE INDEX idx_sol_transfers_from_wallet ON sol_transfers(from_wallet_id);
CREATE INDEX idx_sol_transfers_to_wallet ON sol_transfers(to_wallet_id);
CREATE INDEX idx_token_transfers_from_wallet ON token_transfers(from_wallet_id);
CREATE INDEX idx_token_transfers_to_wallet ON token_transfers(to_wallet_id);
CREATE INDEX idx_sol_transfers_slot ON sol_transfers(slot);
CREATE INDEX idx_token_transfers_slot ON token_transfers(slot);
CREATE INDEX idx_cex_identifiers_wallet ON cex_identifiers(wallet_id);
CREATE INDEX idx_wallet_relationships_source ON wallet_relationships(source_wallet_id);
CREATE INDEX idx_wallet_relationships_target ON wallet_relationships(target_wallet_id);