use crate::common::{BalanceType, errors::Error};

pub trait Repository: Send + Sync {
    fn has_balance(&self, transaction_amount: i64, balance_type: &BalanceType) -> Result<bool, Error>;
}