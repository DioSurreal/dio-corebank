use anyhow::Result;
use axum::async_trait;
use mockall::automock;

use crate::domain::{entities::transaction::{AddTransactionEntity, TransactionEntity}, value_objects::transaction_status::TransactionStatus};

#[async_trait]
#[automock]
pub trait TransactionRepository {
    async fn deposit(&self, transaction: AddTransactionEntity) -> Result<i64>;
    async fn withdraw(&self, transaction: AddTransactionEntity) -> Result<i64>;
    async fn transfer(&self, transaction: AddTransactionEntity) -> Result<i64>;
    async fn check_idempotency_key(&self, idempotency_key: String) -> Result<()>;
    async fn filter_other_issue_bank(&self) -> Result<Vec<TransactionEntity>>;
    async fn update_status_transaction(&self,status:TransactionStatus,transaction_id:i64)-> Result<()>;
  
}
