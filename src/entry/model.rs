use chrono::{DateTime, Utc};

#[derive(Clone)]
pub struct Entry {
    pub id: u64,
    pub amount: i64,
    pub created_at: DateTime<Utc>,

    pub user_id: u64,
    pub transaction_id: u64,
}