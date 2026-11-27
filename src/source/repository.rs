use crate::common::BalanceType;

pub trait Repository {
    fn has_balance(&self, transaction_amount: i64, balance_type: &BalanceType) -> Result<bool, &'static str>;
}