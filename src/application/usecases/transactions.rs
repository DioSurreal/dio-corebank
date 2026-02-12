use anyhow::{Result, anyhow};
use std::sync::Arc;


use crate::domain::{entities::transaction::AddTransactionEntity, repositories::{accounts::AccountRepository, ledger_entries::LedgerEntryRepository, transactions::TransactionRepository}};


pub struct TransactionsUsecase<T1,T2,T3>
where 
    T1:TransactionRepository +Send +Sync,
    T2:AccountRepository + Send + Sync,
    T3:LedgerEntryRepository +Send+Sync,
{
    transaction_repository: Arc<T1>,
    account_repository:Arc<T2>,
    ledger_entry_repository: Arc<T3>,
} 

impl <T1,T2,T3> TransactionsUsecase<T1,T2,T3>
where 
    T1:TransactionRepository +Send +Sync,
    T2:AccountRepository + Send + Sync,
    T3:LedgerEntryRepository +Send+Sync,
{
    pub fn new(    
    transaction_repository: Arc<T1>,
    account_repository:Arc<T2>,
    ledger_entry_repository: Arc<T3>,) ->Self {
        Self{
            transaction_repository,
            account_repository,
            ledger_entry_repository,
        }
    }


    pub async fn withdraw(&self, transaction: AddTransactionEntity) -> Result<i64>{

    Ok((2))
    }
    pub async fn transfer(&self, transaction: AddTransactionEntity) -> Result<i64>{
    Ok((2))

    }
    // pub async fn filter_other_issue_bank(&self) -> Result<Vec<TransactionEntity>>{

    // }
}
