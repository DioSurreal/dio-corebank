use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::value_objects::{
    account_status::AccountStatus,
    money_type::{Money, MoneyError},
};
use crate::infrastructure::postgres::schema::accounts;

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable, PartialEq)]
#[diesel(table_name = accounts)]
pub struct AccountEntity {
    pub account_id: i64,
    pub customer_id: i64,
    pub account_number: String,
    pub balance: Money, // Note: In a real production system, use BigDecimal
    pub status: AccountStatus,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}
impl AccountEntity {
    pub fn deposit(&mut self, amount: BigDecimal) -> Result<(), AccountError> {
        if self.status != AccountStatus::Active {
            return Err(AccountError::AccountNotActive);
        }

        self.balance = self.balance.deposit(amount);
        Ok(())
    }

    pub fn withdraw(&mut self, amount: BigDecimal) -> Result<(), AccountError> {
        if self.status != AccountStatus::Active {
            return Err(AccountError::AccountNotActive);
        }

        self.balance = self.balance.withdraw(amount)?;
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, PartialEq)]
#[diesel(table_name = accounts)]
pub struct AddAccountEntity {
    pub customer_id: i64,
    pub account_number: String,
    pub balance: Money, // Note: In a real production system, use BigDecimal
    pub status: AccountStatus,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Error)]
pub enum AccountError {
    #[error("account is not active")]
    AccountNotActive,

    #[error("insufficient balance")]
    InsufficientBalance,
}

impl From<MoneyError> for AccountError {
    fn from(err: MoneyError) -> Self {
        match err {
            MoneyError::Insufficient => AccountError::InsufficientBalance,
            MoneyError::Negative => AccountError::InsufficientBalance,
        }
    }
}






