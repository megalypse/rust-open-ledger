use chrono::{DateTime, Utc};
use crate::entry::Entry;
use crate::common::BalanceType;
use crate::source::Source;
use crate::transaction::TransactionType;

pub struct Transaction {
    pub id: u64,
    pub reference_id: String,
    pub balance_type: BalanceType,
    pub transaction_type: TransactionType,

    pub source: Source,
    pub from_to: Vec<u64>,
    pub created_at: DateTime<Utc>,

    pub statement_id: u64,
    pub original_transaction: Option<u64>,
    pub entries: Vec<Entry>
}