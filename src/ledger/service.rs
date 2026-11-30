use std::ops::Neg;

use chrono::{Utc};
use uuid::Uuid;

use crate::common::errors::{ErrorBase};
use crate::entry::{self, Entry};
use crate::source::{self};
use crate::statement;
use crate::transaction::{self, Transaction};

pub struct Service<
    TransactionRepository: transaction::Repository,
    StatementRepository: statement::Repository,
    SourceRepository: source::Repository,
    EntryRepository: entry::Repository,
> {
    repo_transaction: TransactionRepository,
    repo_statement: StatementRepository,
    repo_source: SourceRepository,
    repo_entry: EntryRepository,
}

impl<
    TransactionRepository: transaction::Repository,
    StatementRepository: statement::Repository,
    SourceRepository: source::Repository,
    EntryRepository: entry::Repository,
> Service<
    TransactionRepository, 
    StatementRepository, 
    SourceRepository, 
    EntryRepository
>
{
    pub fn new(
        repo_transaction: TransactionRepository,
        repo_statement: StatementRepository,
        repo_source: SourceRepository,
        repo_entry: EntryRepository,
    ) -> Self {
        Self {
            repo_transaction,
            repo_statement,
            repo_source,
            repo_entry,
        }
    }

    // Transactions are allowed to be cancelled only when it's not been commited yet, aka,
    // its respective statement's still open.
    pub fn cancel_transaction(&self, transaction_id: u64) -> Result<(), ErrorBase> {
        let mut original_transaction = self.repo_transaction.get_uncommited_by_id(transaction_id)?;

        original_transaction.from_to.reverse();
        original_transaction.entries = original_transaction.entries
            .into_iter()
            .map(move |mut entry| {
            entry.amount = entry.amount.neg();

            entry
        }).collect();
        
        let transaction = Transaction{
            id: 0,
            reference_id: original_transaction.reference_id,
            balance_type: original_transaction.balance_type,
            transaction_type: transaction::TransactionType::Cancel,
            source: original_transaction.source,
            from_to: original_transaction.from_to,
            created_at: Utc::now(),
            statement_id: original_transaction.statement_id,
            original_transaction: Some(original_transaction.id),
            entries: original_transaction.entries,
        };

        self.save_transaction_and_entries(transaction)
    }

    pub fn new_transaction_installment(
        &self,
        transactions: &mut [Transaction],
    ) -> Result<(), ErrorBase> {
        self.are_transactions_allowed(&transactions)?;

        let statements = self
            .repo_statement
            .get_or_create_statements_open_asc(transactions.len())?;
        let reference_id = Uuid::new_v4().to_string();

        // Here, statements already come ordered by closes_at ASC, meaning that each transaction installment is
        // being assigned progressively upwards to their own respective statements starting from the closest
        // open statement.
        //
        // Thanks to `get_or_create_statements_open_asc`, transactions.len() == statements.len() is always true. This
        // method will create any missing statements if necessary.
        for i in 0..transactions.len() {
            let trx = transactions
                .get_mut(i)
                .ok_or_else(|| ErrorBase::TransactionsNotFound)?;
            let statement = statements
                .get(i)
                .ok_or_else(|| ErrorBase::NoStatementForTransaction(trx.id))?;

            trx.statement_id = statement.id;
            trx.reference_id = reference_id.to_string();
        }

        let transactions = self.repo_transaction.save_transactions(transactions)?;

        let entries: Vec<Entry> = transactions
            .into_iter()
            .flat_map(|trx| {
                trx.entries.into_iter().map(move |mut entry| {
                    entry.id = trx.id;
                    entry
                })
            })
            .collect();

        self.repo_entry.save_entries(&entries)
    }

    pub fn new_transaction(&self, mut transaction: Transaction) -> Result<(), ErrorBase> {
        let statement = self.repo_statement.get_latest_open_statement()?;

        self.is_transaction_allowed(&transaction)?;

        transaction.statement_id = statement.id;
        transaction.reference_id = Uuid::new_v4().to_string();

        self.save_transaction_and_entries(transaction)
    }

    fn save_transaction_and_entries(&self, transaction: Transaction) -> Result<(), ErrorBase> {
        let mut transaction = self.repo_transaction.save(transaction)?;

        for elem in &mut transaction.entries {
            elem.transaction_id = transaction.id
        }

        self.repo_entry.save_entries(&transaction.entries)
    }

    fn is_transaction_allowed(&self, transaction: &Transaction) -> Result<(), ErrorBase> {
        let entry_from = transaction
            .entries
            .get(0)
            .ok_or_else(|| ErrorBase::TransactionNoEntry(transaction.id))?;

        let ok = self
            .repo_source
            .has_balance(entry_from.amount, &transaction.balance_type)?;

        if !ok {
            return Err(ErrorBase::NotEnoughBalance);
        }

        Ok(())
    }

    fn are_transactions_allowed(&self, transactions: &[Transaction]) -> Result<(), ErrorBase> {
        let sample_trx = transactions
            .get(0)
            .ok_or_else(|| ErrorBase::TransactionsNotFound)?;
        let mut total_amount: i64 = 0;

        for trx in transactions {
            let entry = trx
                .entries
                .get(0)
                .ok_or_else(|| ErrorBase::TransactionNoEntry(trx.id))?;
            total_amount += entry.amount
        }

        let is_allowed = self
            .repo_source
            .has_balance(total_amount, &sample_trx.balance_type)?;

        if !is_allowed {
            return Err(ErrorBase::NotEnoughBalance);
        }

        Ok(())
    }
}
