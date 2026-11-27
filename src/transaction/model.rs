use chrono::{DateTime, Utc};

struct Transaction {
    id: u64,
    reference_id: String,
    created_at: DateTime<Utc>,

    statement_id: u64,
}