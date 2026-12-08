#[derive(Debug, sqlx::FromRow)]
pub struct Account {
    /// `id` for account is not an arbitrary value: it is meant to be the account number + digit, or any
    /// other unique combination that can be tied to that specific bank account.
    pub id: String,
    pub balance: i64,
    
    pub user_id: String,
}