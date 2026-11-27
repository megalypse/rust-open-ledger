use crate::transaction;

struct Service<
    TransactionRepository: transaction::Repository
> {
    service_transaction: TransactionRepository,
}

impl<TransactionRepository: transaction::Repository> Service<TransactionRepository> {
    fn new(transaction_repository: TransactionRepository) -> Self {
        Service {service_transaction: transaction_repository}
    }
}