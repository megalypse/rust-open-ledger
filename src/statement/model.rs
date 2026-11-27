use chrono::{DateTime, Utc};

struct Statement {
    id: u64,
    closes_at: DateTime<Utc>,
    overdue_at: DateTime<Utc>,

    user_id: u64,
}