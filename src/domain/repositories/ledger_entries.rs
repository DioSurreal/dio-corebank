use anyhow::Result;
use axum::async_trait;
use mockall::automock;

use crate::domain::entities::ledger_entries::{GetLedgerEntryEntity, LedgerEntryEntity};

#[async_trait]
#[automock]
pub trait LedgerEntryRepository {
    async fn booking_ledger(&self,ledger:LedgerEntryEntity) -> Result<i64> ; 
    async fn history_ledger(&self,customer_id:i64) -> Result<GetLedgerEntryEntity> ; 

}