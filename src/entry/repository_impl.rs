use sqlx::{Pool, Postgres};

use crate::entry::{Entry, Repository};
use crate::common::errors::Error;

pub struct RepositoryImpl {
    pool: Pool<Postgres>
}

impl Repository for RepositoryImpl {
    async fn save_entries(&self, entries: &[Entry]) -> Result<(), Error> {
        if entries.is_empty() {
            return Ok(())
        }
        
        let mut query = sqlx::QueryBuilder::<Postgres>::new("
            INSERT INTO entries(id, amount, currency, user_id, transaction_id) 
            ");

        query.push_values(entries.into_iter(), |mut q, entry| {
            q.push_bind(entry.id);
            q.push_bind(entry.amount);
            q.push_bind(entry.currency.to_string());
            q.push_bind(entry.user_id.to_string());
            q.push_bind(entry.transaction_id.to_string());
        });

        let result = query.build()
            .execute(&self.pool)
            .await;

        if let Err(msg) = result {
            return Err(Error::PgError(msg.to_string()))
        }
        
        Ok(())
    }
}