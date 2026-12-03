use chrono::{DateTime, Utc};

pub struct Entry {
    pub id: String,
    pub amount: i64,
    pub created_at: DateTime<Utc>,

    pub user_id: String,
    pub transaction_id: String,
}