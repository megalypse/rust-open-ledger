use crate::{common::BalanceType, statement};
use crate::transaction::{self, Transaction, TransactionType};
use crate::source::{self, Source};

struct Service<
    TransactionRepository: transaction::Repository,
    StatementRepository: statement::Repository,
    SourceRepository: source::Repository
> {
    repo_transaction: TransactionRepository,
    repo_statement: StatementRepository,
    repo_source: SourceRepository
}

impl<
    TransactionRepository: transaction::Repository,
    StatementRepository: statement::Repository,
    SourceRepository: source::Repository
> Service<TransactionRepository, StatementRepository, SourceRepository> {
    fn new(
        repository_transaction: TransactionRepository,
        repository_statement: StatementRepository,
        repository_source: SourceRepository
    ) -> Self {
        Self {
            repo_transaction: repository_transaction,
            repo_statement: repository_statement,
            repo_source: repository_source
        }
    }

    pub fn new_transaction(&self, mut transaction: Transaction) -> Result<Transaction, &'static str> {
        let is_allowed = self.is_transaction_allowed(&transaction)?;
        if !is_allowed {
            return Err("transaction not allowed")
        }
        
        let statement = self.repo_statement.get_latest_open_statement()?;
        transaction.statement_id = statement.id;

        let transaction = self.repo_transaction.save(transaction)?;

        Ok(transaction)
    }

    fn is_transaction_allowed(&self, transaction: &Transaction) -> Result<bool, &'static str> {
        let entry_from = transaction.entries.get(0).ok_or("transaction 'from' entry is mandatory")?;
        
        self.repo_source.has_balance(entry_from.amount, &transaction.transaction_type)
    }
}