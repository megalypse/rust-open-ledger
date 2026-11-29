use crate::{common::errors::ErrorBase, transaction::transaction::Transaction};

pub trait Repository {
    fn save(&self, transaction: Transaction) -> Result<Transaction, ErrorBase>;
    fn save_transactions(&self, transactions: &[Transaction]) -> Result<Vec<Transaction>, ErrorBase>;
}