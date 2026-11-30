use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErrorBase {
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

    #[error("transaction {0} is already commited, cannot cancel")]
    TransactionAlreadyCommited(u64)
}
