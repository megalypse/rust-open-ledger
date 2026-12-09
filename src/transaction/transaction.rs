use chrono::{DateTime, Utc};
use uuid::Uuid;
use crate::entry::Entry;
use crate::common::BalanceType;
use crate::account::Account;
use crate::transaction::{TransactionStatus, TransactionType};
use crate::statement::{Statement};

pub struct Transaction {
    pub id: Uuid,
    pub reference_id: String,
    pub balance_type: BalanceType,
    pub transaction_type: TransactionType,
    pub transaction_status: TransactionStatus,

    pub source: Account,
    pub from_to: Vec<u64>,
    pub from: String,
    pub to: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,

    pub statement_id: Uuid,
    pub statement: Option<Statement>,
    pub original_transaction: Option<String>,
    pub entries: Vec<Entry>
}