use crate::statement;
use crate::transaction::{self, Transaction, TransactionType};
use crate::source::{self};
use crate::entry::{self};

struct Service<
    TransactionRepository: transaction::Repository,
    StatementRepository: statement::Repository,
    SourceRepository: source::Repository,
    EntryRepository: entry::Repository
> {
    repo_transaction: TransactionRepository,
    repo_statement: StatementRepository,
    repo_source: SourceRepository,
    repo_entry: EntryRepository
}

impl<
    TransactionRepository: transaction::Repository,
    StatementRepository: statement::Repository,
    SourceRepository: source::Repository,
    EntryRepository: entry::Repository
> Service<
    TransactionRepository, 
    StatementRepository, 
    SourceRepository,
    EntryRepository
> {
    fn new(
        repo_transaction: TransactionRepository,
        repo_statement: StatementRepository,
        repo_source: SourceRepository,
        repo_entry: EntryRepository
    ) -> Self {
        Self {
            repo_transaction,
            repo_statement,
            repo_source,
            repo_entry
        }
    }

    pub fn new_transaction(&self, mut transaction: Transaction) -> Result<Transaction, &'static str> {
        let statement = self.repo_statement.get_latest_open_statement()?;

        let is_allowed = self.is_transaction_allowed(&transaction)?;
        if !is_allowed {
            return Err("transaction not allowed")
        }
        
        transaction.statement_id = statement.id;
        let mut transaction = self.repo_transaction.save(transaction)?;

        for elem in &mut transaction.entries {
            elem.transaction_id = transaction.id
        }

        self.repo_entry.save_entries(&transaction.entries)?;

        Ok(transaction)
    }

    fn is_transaction_allowed(&self, transaction: &Transaction) -> Result<bool, &'static str> {
        let entry_from = transaction.entries.get(0).ok_or("transaction 'from' entry is mandatory")?;
        
        self.repo_source.has_balance(entry_from.amount, &transaction.transaction_type)
    }
}