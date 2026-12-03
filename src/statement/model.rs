use chrono::{DateTime, Utc};

pub struct Statement {
    pub id: String,
    pub end_balance: i64,
    pub closes_at: DateTime<Utc>,
    pub overdue_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,

    pub user_id: String,
}
