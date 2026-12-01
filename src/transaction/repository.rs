use crate::{common::errors::Error};
use crate::transaction::{Transaction, TransactionStatus};

pub trait Repository: Send + Sync {
    fn save(&self, transaction: Transaction) -> Result<Transaction, Error>;
    fn save_transactions(&self, transactions: &[Transaction]) -> Result<Vec<Transaction>, Error>;
    fn update_transaction_status(&self, id: u64, status: TransactionStatus) -> Result<(), Error>;

    /// `update_transactions_status_by_sample_id` gets the reference id by the provided sample transaction_id
    /// and updates every transaction with the same `reference_id` to the given `crate:transaction::TransactionStatus`
    fn update_transactions_status_by_sample_id(&self, transaction_id: u64, status: TransactionStatus) -> Result<(), Error>;
    
    /// `update_transactions_status` automatically sets `updated_at`.
    fn update_transactions_status(&self, transactions: &[Transaction]) -> Result<(), Error>;

    /// Returns the desired transaction if its respective statement have not yet been closed.
    fn get_uncommited_by_id(&self, id: u64) -> Result<Transaction, Error>;
    fn get_all_installments(&self, id: u64) -> Result<Vec<Transaction>, Error>;
    fn get_transaction_chain_by_sample_id(&self, transaction_id: u64, with_statement: bool) -> Result<Vec<Transaction>, Error>;
}