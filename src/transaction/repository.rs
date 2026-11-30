use crate::{common::errors::ErrorBase, transaction::transaction::Transaction};

pub trait Repository {
    fn save(&self, transaction: Transaction) -> Result<Transaction, ErrorBase>;
    fn save_transactions(&self, transactions: &[Transaction]) -> Result<Vec<Transaction>, ErrorBase>;
    fn save_transaction_cancel(&self, transaction_cancel: &Transaction) -> Result<(), ErrorBase>;

    // Returns a transaction in which its respective statement have not yet been closed
    fn get_uncommited_by_id(&self, id: u64) -> Result<Transaction, ErrorBase>;
}