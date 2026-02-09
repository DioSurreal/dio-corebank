use anyhow::Result;
use axum::async_trait;
use mockall::automock;

use crate::domain::entities::{clearing_cheque_batches::ClearingChequeBatchEntity, clearing_jobs::{AddClearingJobEntity, ClearingJobEntity}, clearing_transactions_batches::ClearingTransactionBatchEntity};

#[async_trait]
#[automock]
pub trait ClearingJobRepository {
    async fn booking_clearing_job(&self,clearing_job: AddClearingJobEntity) -> Result<()> ; 
    // async fn cheque_clearing_job(&self,cheque_clearing_job: ClearingChequeBatchEntity) -> Result<()> ; 
    // async fn transaction_clearing_job(&self,transaction_clearing_job: ClearingTransactionBatchEntity) -> Result<()> ; 

}