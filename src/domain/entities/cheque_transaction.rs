use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::infrastructure::postgres::schema::cheque_transactions;
use crate::domain::value_objects::{money_type::Money, cheque_status::ChequeStatus};



#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable)]
#[diesel(table_name = cheque_transactions)]
pub struct GetChequeTransactionEntity {
    pub cheque_id :i64,
    pub cheque_number: String,
    pub issuing_bank_code: String,
    pub issuing_account_number: String,
    pub amount: Money,
    pub depositor_account_id: i64,
    pub status: ChequeStatus,
    pub received_at: NaiveDateTime,
    pub cleared_at: Option<NaiveDateTime>,
    pub settled_at: Option<NaiveDateTime>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable)]
#[diesel(table_name = cheque_transactions)]
pub struct ChequeTransactionEntity {
    pub cheque_number: String,
    pub issuing_bank_code: String,
    pub issuing_account_number: String,
    pub amount: Money,
    pub depositor_account_id: i64,
    pub status: ChequeStatus,
    pub received_at: NaiveDateTime,
    pub cleared_at: Option<NaiveDateTime>,
    pub settled_at: Option<NaiveDateTime>,
}