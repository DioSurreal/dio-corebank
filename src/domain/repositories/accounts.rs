use anyhow::Result;
use axum::async_trait;
use bigdecimal::BigDecimal;
use mockall::automock;

use crate::domain::entities::{account::{AccountEntity, AddAccountEntity}, cheque_transaction::ChequeTransactionEntity};

#[async_trait]
#[automock]
pub trait AccountRepository {
    async fn check_account_exists(&self,account_number:String) -> Result<AccountEntity> ; 
    async fn update_account(&self,id:i64,balance: BigDecimal) -> Result<i64> ; 
    async fn add_account(&self,account : AddAccountEntity) -> Result<i64> ; 
}