use chrono::{DateTime, Utc};

pub(crate) struct Statement {
    pub id: u64,
    pub end_balance: i64,
    pub closes_at: DateTime<Utc>,
    pub overdue_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,

    pub user_id: u64,
}
