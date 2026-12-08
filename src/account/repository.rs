use crate::common::{BalanceType, errors::Error};

pub trait Repository: Send + Sync {
    async fn has_balance(&self, slug: String, transaction_amount: i64) -> Result<bool, Error>;
}