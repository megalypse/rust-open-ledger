use chrono::{DateTime, Utc};

struct Transaction {
    id: u64,
    created_at: DateTime<Utc>,
    
    statement_id: u64,
}