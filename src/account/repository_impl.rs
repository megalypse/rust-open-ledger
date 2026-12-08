use crate::account::Repository;
use crate::common::{errors::Error};

pub struct ImplRepository {
    pool: sqlx::PgPool
}

impl Repository for ImplRepository {
    async fn has_balance(&self, id: String, transaction_amount: i64) -> Result<bool, Error> {
        let result = sqlx::query_scalar::<_, bool>("
            SELECT EXISTS(
                SELECT * FROM accounts acc 
                WHERE acc.id = $1
                AND acc.balance >= $2
            )
            ")
        .bind(id)
        .bind(transaction_amount)
        .fetch_one(&self.pool).await;

        match result {
            Ok(true) => Ok(true),
            Ok(false) => Err(Error::NotEnoughBalance),
            Err(msg) => Err(Error::PgError(msg.to_string()))
        }
    }
}