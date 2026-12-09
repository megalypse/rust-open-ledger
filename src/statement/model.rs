use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct Statement {
    pub id: Uuid,
    pub end_balance: i64,
    pub closes_at: DateTime<Utc>,
    pub overdue_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,

    pub user_id: Uuid,
}

impl Statement {
    fn new(user_id: Uuid, closes_at: DateTime<Utc>, overdue_at: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            end_balance: 0,
            closes_at,
            overdue_at,
            created_at: DateTime::default(),
            user_id,
        }
    }
}
