mod common;
mod entry;
mod ledger;
mod account;
mod statement;
mod transaction;
mod user;

use std::env;

use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL env var is mandatory");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("failed at connection to database");

    let result: i32 = sqlx::query_scalar("SELECT 1").fetch_one(&pool).await.unwrap();

    println!("connected to database.");
}
