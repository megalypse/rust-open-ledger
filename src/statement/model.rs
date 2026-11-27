use chrono::{DateTime, Utc};

pub(crate) struct Model {
    pub id: u64,
    pub closes_at: DateTime<Utc>,
    pub overdue_at: DateTime<Utc>,

    pub user_id: u64,
}