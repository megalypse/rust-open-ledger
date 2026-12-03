use std::ops::Neg;

use chrono::Utc;
use uuid::Uuid;

use crate::common::errors::Error;
use crate::entry::{self, Entry};
use crate::account::{self};
use crate::statement;
use crate::transaction::{self, Transaction, TransactionStatus, TransactionType};

pub struct Service<
    TransactionRepository: transaction::Repository,
    StatementRepository: statement::Repository,
    SourceRepository: account::Repository,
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
    SourceRepository: account::Repository,
    EntryRepository: entry::Repository,
> Service<TransactionRepository, StatementRepository, SourceRepository, EntryRepository>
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

    // A transaction is allowed to be cancelled only when it's not been commited yet, aka,
    // its respective statement's still open.
    pub fn cancel_transaction(&self, transaction_id: u64) -> Result<(), Error> {
        self.repo_transaction.get_uncommited_by_id(transaction_id)?;
        self.repo_transaction
            .update_transaction_status(transaction_id, TransactionStatus::Canceled)
    }

    /// `cancel_all_installments` uses `transaction_id` to find all installments' respective statements
    /// and check if any is already closed. The transactions will only be cancelled if every transaction
    /// is still open.
    ///
    /// `transaction_id` can be the ID of any of the transactions belonging to the installments chain.
    pub fn cancel_all_installments(&self, transaction_id: u64) -> Result<(), Error> {
        let statements = self
            .repo_statement
            .get_installments_statements(transaction_id)?;

        let now = Utc::now();
        let is_any_closed = statements
            .into_iter()
            .fold(true, |acc, next| acc && next.closes_at > now);

        if !is_any_closed {
            return Err(Error::InstallmentAlreadyClosed);
        }

        self.repo_transaction
            .update_transactions_status_by_sample_id(transaction_id, TransactionStatus::Canceled)
    }

    /// `reverse_all_installments` uses `transaction_id` to find all installments' respective statements
    /// and check if any is already closed. Closed transactions will be `reversed`, and open transactions
    /// will be `cancelled`.
    ///
    /// Reversing a transaction means creating a new transaction in the current open statement with the opposite
    /// balance value of the original transaction.
    ///
    /// `transaction_id` can be the ID of any of the transactions belonging to the installments chain.
    pub fn reverse_all_installments(&self, transaction_id: u64) -> Result<(), Error> {
        let transactions = self
            .repo_transaction
            .get_transaction_chain_by_sample_id(transaction_id, true)?;

        let now = Utc::now();
        let mut all_trx: Vec<Transaction> = Vec::new();

        for mut trx in transactions {
            let statement = trx.statement.as_ref().ok_or(Error::NoStatementForTransaction(trx.id.to_string()))?;

            match statement.created_at > now {
                true => {
                    trx.transaction_status = TransactionStatus::Canceled;
                    all_trx.push(trx);
                },
                false => {
                    trx.transaction_status = TransactionStatus::Reversed;
                    all_trx.push(trx);
                }
            }
        }

        self.repo_transaction.update_transactions_status(&all_trx)?;

        let reversed: Vec<Transaction> = all_trx.into_iter()
            .filter(|trx| matches!(trx.transaction_status, TransactionStatus::Reversed))
            .collect();

        self.save_reversal_transactions(reversed)
    }

    /// `save_reverse_transactions` does not perform any operations on the original transactions.
    /// It uses the original transactions data to create their counter balance transactions and
    /// respective entries.
    pub fn save_reversal_transactions(&self, transactions: Vec<Transaction>) -> Result<(), Error> {
        let statement = self.repo_statement.get_latest_open_statement()?;
        let counter_balance_transactions: Vec<Transaction> = transactions.into_iter()
            .map(|mut trx| {
                trx.original_transaction = Some(trx.id.to_string());
                trx.from_to.reverse();
                trx.reference_id = Uuid::new_v4().to_string();
                trx.transaction_type = TransactionType::Reverse;
                trx.transaction_status = TransactionStatus::Ok;
                trx.statement_id = statement.id.to_string();

                trx
            }).collect();

        let counter_balance_transactions = self.repo_transaction.save_transactions(&counter_balance_transactions)?;
        
        let entries: Vec<Entry> = counter_balance_transactions.into_iter()
            .flat_map(|trx| {
                trx.entries.into_iter()
                    .map(move |mut entry| {
                        entry.transaction_id = trx.id.to_string();
                        entry.amount = entry.amount.neg();
                        
                        entry
                    })
                    .collect::<Vec<Entry>>()
            })
            .collect();

        self.repo_entry.save_entries(&entries)
    }

    pub fn new_transaction_installment(
        &self,
        transactions: &mut [Transaction],
    ) -> Result<(), Error> {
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
                .ok_or_else(|| Error::TransactionsNotFound)?;
            let statement = statements
                .get(i)
                .ok_or_else(|| Error::NoStatementForTransaction(trx.id.to_string()))?;

            trx.statement_id = statement.id.to_string();
            trx.reference_id = reference_id.to_string();
        }

        self.save_transactions_and_installments(transactions)
    }

    fn save_transactions_and_installments(
        &self,
        transactions: &[Transaction],
    ) -> Result<(), Error> {
        let transactions = self.repo_transaction.save_transactions(transactions)?;

        let entries: Vec<Entry> = transactions
            .into_iter()
            .flat_map(|trx| {
                trx.entries.into_iter().map(move |mut entry| {
                    entry.transaction_id = trx.id.to_string();
                    entry
                })
            })
            .collect();

        self.repo_entry.save_entries(&entries)
    }

    pub fn new_transaction(&self, mut transaction: Transaction) -> Result<(), Error> {
        let statement = self.repo_statement.get_latest_open_statement()?;

        self.is_transaction_allowed(&transaction)?;

        transaction.statement_id = statement.id;
        transaction.reference_id = Uuid::new_v4().to_string();

        self.save_transaction_and_entries(transaction)
    }

    fn save_transaction_and_entries(&self, transaction: Transaction) -> Result<(), Error> {
        let mut transaction = self.repo_transaction.save(transaction)?;

        for elem in &mut transaction.entries {
            elem.transaction_id = transaction.id.to_string();
        }

        self.repo_entry.save_entries(&transaction.entries)
    }

    fn is_transaction_allowed(&self, transaction: &Transaction) -> Result<(), Error> {
        let entry_from = transaction
            .entries
            .get(0)
            .ok_or_else(|| Error::TransactionNoEntry(transaction.id.to_string()))?;

        let ok = self
            .repo_source
            .has_balance(entry_from.amount, &transaction.balance_type)?;

        if !ok {
            return Err(Error::NotEnoughBalance);
        }

        Ok(())
    }

    fn are_transactions_allowed(&self, transactions: &[Transaction]) -> Result<(), Error> {
        let sample_trx = transactions
            .get(0)
            .ok_or_else(|| Error::TransactionsNotFound)?;
        let mut total_amount: i64 = 0;

        for trx in transactions {
            let entry = trx
                .entries
                .get(0)
                .ok_or_else(|| Error::TransactionNoEntry(trx.id.to_string()))?;
            total_amount += entry.amount
        }

        let is_allowed = self
            .repo_source
            .has_balance(total_amount, &sample_trx.balance_type)?;

        if !is_allowed {
            return Err(Error::NotEnoughBalance);
        }

        Ok(())
    }
}
