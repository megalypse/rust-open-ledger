use crate::{common::errors::Error, statement::model::Statement};

pub trait Repository: Send + Sync {
    fn get_latest_open_statement(&self) -> Result<Statement, Error>;
    fn get_or_create_statements_open_asc(&self, amount: usize) -> Result<Vec<Statement>, Error>;
    fn get_installments_statements(&self, transaction_id: u64) -> Result<Vec<Statement>, Error>;
}