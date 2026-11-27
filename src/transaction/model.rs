use chrono::{DateTime, Utc};
use crate::entry::model::Entry;

pub(crate) struct Transaction {
    id: u64,
    reference_id: String,
    users: Vec<u64>,
    created_at: DateTime<Utc>,

    statement_id: u64,
    entries: Vec<Entry>
}