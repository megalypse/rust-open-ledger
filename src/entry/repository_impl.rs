use sqlx::Postgres;

use crate::entry::{Entry, Repository};
use crate::common::errors::Error;

pub struct RepositoryImpl {}

impl Repository for RepositoryImpl {
    async fn save_entries(&self, entries: &[Entry]) -> Result<(), Error> {
        let mut query = sqlx::QueryBuilder::<Postgres>::new("
            INSERT INTO entries(id, amount, currency, user_id, transaction_id) VALUES
            ");

        query.push_values(entries.into_iter(), |mut q, entry| {
            q.push_bind(entry.id);
            q.push_bind(entry.amount);
            q.push_bind(entry.currency.to_string());
            q.push_bind(entry.user_id.to_string());
            q.push_bind(entry.transaction_id.to_string());
        });
        
        Ok(())
    }
}