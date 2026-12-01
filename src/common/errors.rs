use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("no transactions found")]
    TransactionsNotFound,
    
    #[error("transaction {0} contains no entries")]
    TransactionNoEntry(u64),

    #[error("not enough balance")]
    NotEnoughBalance,

    #[error("no statement found for transaction {0}")]
    NoStatementForTransaction(u64),

    #[error("failed at assigning transaction statement date")]
    TransactionStatementAssignSubDays,

    #[error("transaction {0} is already closed, cannot cancel")]
    TransactionAlreadyClosed(u64),

    #[error("an installment is already closed, cannot cancel")]
    InstallmentAlreadyClosed,
}
