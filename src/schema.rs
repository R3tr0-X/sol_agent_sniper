// @generated automatically by Diesel CLI.

diesel::table! {
    cex_identifiers (id) {
        id -> Integer,
        wallet_id -> Integer,
        name -> Text,
        category -> Text,
        confidence_score -> Double,
        verified -> Bool,
        created_at -> Timestamp,
    }
}

diesel::table! {
    sol_transfers (id) {
        id -> Integer,
        from_wallet_id -> Integer,
        to_wallet_id -> Integer,
        amount -> Double,
        slot -> Integer,
        created_at -> Timestamp,
    }
}

diesel::table! {
    token_transfers (id) {
        id -> Integer,
        from_wallet_id -> Integer,
        to_wallet_id -> Integer,
        amount -> Double,
        slot -> Integer,
        created_at -> Timestamp,
    }
}

diesel::table! {
    wallet_relationships (id) {
        id -> Integer,
        source_wallet_id -> Integer,
        target_wallet_id -> Integer,
        relationship_type -> Text,
        confidence_score -> Double,
        last_interaction -> Integer,
        updated_at -> Timestamp,
    }
}

diesel::table! {
    wallets (id) {
        id -> Integer,
        wallet_address -> Text,
        sol_amount -> Nullable<Double>,
        first_seen_at -> Timestamp,
        last_active_at -> Timestamp,
        total_transactions -> Integer,
        is_cex -> Bool,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

diesel::joinable!(cex_identifiers -> wallets (wallet_id));

diesel::allow_tables_to_appear_in_same_query!(
    cex_identifiers,
    sol_transfers,
    token_transfers,
    wallet_relationships,
    wallets,
);
