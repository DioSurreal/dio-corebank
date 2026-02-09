use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use anyhow::Result;

use crate::{domain::value_objects::{money_type::Money, transaction_status::TransactionStatus, transaction_type::TransactionType}, infrastructure::postgres::schema::transactions, };

#[derive(Debug, Clone, Serialize, Deserialize,Selectable)]
#[diesel(table_name=transactions)]
pub struct TransactionEntity {
    pub transaction_id: i64,
    pub idempotency_key: String,
    pub transaction_type: TransactionType,
    pub channel: String,
    pub amount: Money,
    pub receiver_bank_code: String,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    pub status: TransactionStatus,
    pub requested_at : NaiveDateTime,
    pub completed_at :NaiveDateTime,
}
#[derive(Debug, Clone, Serialize, Deserialize,Selectable)]
#[diesel(table_name=transactions)]
pub struct AddTransactionEntity {
    pub idempotency_key: String,
    pub transaction_type: TransactionType,
    pub channel: String,
    pub amount: Money,
    pub receiver_bank_code: String,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    pub status: TransactionStatus,
    pub requested_at : NaiveDateTime,
}



