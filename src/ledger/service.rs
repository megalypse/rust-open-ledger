use crate::statement;
use crate::transaction::{self, Transaction};
use crate::source::{self};
use crate::entry::{self};
use crate::common::errors::{self, ErrorBase};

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

    pub fn  new_transaction_installment(&self, transactions: Vec<Transaction>) -> Result<(), ErrorBase> {
        self.are_transactions_allowed(&transactions)?;
        
        Ok(())
    }

    pub fn new_transaction(&self, mut transaction: Transaction) -> Result<Transaction, ErrorBase> {
        let statement = self.repo_statement.get_latest_open_statement()?;

        self.is_transaction_allowed(&transaction)?;
        
        transaction.statement_id = statement.id;
        let mut transaction = self.repo_transaction.save(transaction)?;

        for elem in &mut transaction.entries {
            elem.transaction_id = transaction.id
        }

        self.repo_entry.save_entries(&transaction.entries)?;

        Ok(transaction)
    }

    fn is_transaction_allowed(&self, transaction: &Transaction) -> Result<(), ErrorBase> {
        let entry_from = transaction.entries.get(0).ok_or_else(|| ErrorBase::TransactionNoEntry(transaction.id))?;
        
        let ok = self.repo_source.has_balance(entry_from.amount, &transaction.transaction_type)?;
        if !ok {
            return Err(ErrorBase::NotEnoughBalance);
        }

        Ok(())
    }

    pub fn  are_transactions_allowed(&self, transactions: &[Transaction]) -> Result<(), ErrorBase> {
        let sample_trx = transactions.get(0).ok_or_else(|| ErrorBase::TransactionsNotFound)?;
        let mut total_amount: i64 = 0;

        for trx in transactions {
            let entry = trx.entries.get(0).ok_or_else(|| ErrorBase::TransactionNoEntry(trx.id))?;
            total_amount += entry.amount
        }

        let is_allowed = self.repo_source.has_balance(total_amount, &sample_trx.transaction_type)?;
        if !is_allowed {
            return Err(ErrorBase::NotEnoughBalance)
        }
        
        Ok(())
    }
}