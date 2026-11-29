use crate::{common::errors::ErrorBase, transaction::transaction::Transaction};

pub trait Repository {
    fn save(&self, transaction: Transaction) -> Result<Transaction, ErrorBase>;
}