use crate::transaction::model::Transaction;

pub(crate) trait Repository {
    fn save(&self) -> Result<Transaction, &'static str>;
}