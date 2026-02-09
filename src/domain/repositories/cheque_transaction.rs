use anyhow::Result;
use axum::async_trait;
use mockall::automock;

use crate::domain::entities::cheque_transaction::{ChequeTransactionEntity, GetChequeTransactionEntity};

#[async_trait]
#[automock]
pub trait ChequeTransactionRepository {
    async fn recive_cheque_transaction(&self, cheque: ChequeTransactionEntity) -> Result<i64>;
    async fn update_cleared_settleed(&self, cheque_id: i64) -> Result<i64>;
    async fn filter_other_issue_bank(&self) -> Result<Vec<GetChequeTransactionEntity>>;
}
