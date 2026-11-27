use chrono::{DateTime, Utc};
use crate::entry::model::Entry;
use crate::common::BalanceType;
use crate::source::Source;

pub struct Transaction {
    pub id: u64,
    pub reference_id: String,
    pub transaction_type: BalanceType,

    pub source: Source,
    pub a_b: Vec<u64>,
    pub created_at: DateTime<Utc>,

    pub statement_id: u64,
    pub entries: Vec<Entry>
}