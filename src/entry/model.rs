use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct Entry {
    pub id: Uuid,
    pub amount: i64,
    pub created_at: DateTime<Utc>,

    pub user_id: Uuid,
    pub transaction_id: Uuid,
}

impl Entry {
    fn new(amount: i64, user_id: Uuid, transaction_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            amount,
            created_at: Utc::now(),
            user_id,
            transaction_id
        }
    }
}