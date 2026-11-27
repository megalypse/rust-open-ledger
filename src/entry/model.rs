use chrono::{DateTime, Utc};

pub(crate) struct Entry {
    id: u64,
    amount: i64,
    created_at: DateTime<Utc>,

    user_id: u64,
    transaction_id: u64,
}